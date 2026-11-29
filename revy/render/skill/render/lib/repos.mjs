// Imperative shell: repositories on disk and their git state.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, statSync } from 'node:fs';
import path from 'node:path';
import { RESERVED_ALIASES } from './paths.mjs';
import { isNetworkRemote, parseLinkBase, parseRemote } from './remote.mjs';

export class FatalError extends Error {}

function git(cwd, args) {
  try {
    return execFileSync('git', ['-C', cwd, ...args], {
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'ignore'],
    }).trim();
  } catch {
    return undefined;
  }
}

/** `--repo <path>` or `--repo <alias>=<path>`; the first unaliased repo is primary. */
export function parseRepoArgs(args) {
  const parsed = args.map((arg) => {
    const m = /^([A-Za-z0-9_-]+)=(.+)$/.exec(arg);
    return m ? { alias: m[1], root: m[2] } : { alias: undefined, root: arg };
  });
  const firstUnaliased = parsed.findIndex((r) => r.alias === undefined);
  const repos = parsed.map((r, i) => ({
    alias: r.alias ?? path.basename(path.resolve(r.root)),
    root: path.resolve(r.root),
    primary: i === firstUnaliased,
  }));
  const reserved = repos.find((r) => RESERVED_ALIASES.includes(r.alias));
  if (reserved) throw new FatalError(`--repo alias "${reserved.alias}" is reserved for citations outside every repo; pick another alias`);
  const dup = repos.find((r, i) => repos.findIndex((o) => o.alias === r.alias) !== i);
  if (dup) throw new FatalError(`duplicate --repo alias "${dup.alias}"; give one an explicit alias=path`);
  return repos;
}

/**
 * `--local-root <path>` or `--local-root <alias>=<path>`: where each repo's local file links point (the reader's own
 * checkout), the unaliased one for the primary repo; a repo without one keeps its root.
 * @param {{ alias: string, root: string, primary: boolean }[]} repos @param {string[]} args
 */
export function withLocalRoots(repos, args) {
  const local = new Map();
  args.forEach((arg) => {
    const m = /^([A-Za-z0-9_-]+)=(.+)$/.exec(arg);
    const repo = m ? repos.find((r) => r.alias === m[1]) : repos.find((r) => r.primary);
    if (!repo) {
      throw new FatalError(m
        ? `--local-root ${arg} names no --repo alias; aliases: ${repos.map((r) => r.alias).join(', ')}`
        : `--local-root ${arg} has no alias and there is no unaliased --repo; write <alias>=<path>`);
    }
    if (local.has(repo.alias)) throw new FatalError(`--local-root given twice for --repo ${repo.alias}`);
    local.set(repo.alias, path.resolve(m ? m[2] : arg));
  });
  return repos.map((r) => ({ ...r, local: local.get(r.alias) ?? r.root }));
}

/**
 * `--link <web-url>@<sha>` or `--link <alias>=<web-url>@<sha>`: the forge commit a repo's code links point at, the
 * unaliased one for the primary repo (and, with no --repo, for every path).
 * @param {ReturnType<typeof openRepo>[]} repos @param {string[]} args
 * @returns {{ link: import('./paths.mjs').LinkBase | undefined, links: Map<string, import('./paths.mjs').LinkBase> }}
 */
export function linkBasesOf(repos, args) {
  let link;
  const links = new Map();
  args.forEach((arg) => {
    const m = /^([A-Za-z0-9_-]+)=(.+)$/.exec(arg);
    const base = parseLinkBase(m ? m[2] : arg, arg);
    const repo = m ? repos.find((r) => r.alias === m[1]) : repos.find((r) => r.primary);
    if (m && !repo) throw new FatalError(`--link ${arg} names no --repo alias; aliases: ${repos.map((r) => r.alias).join(', ')}`);
    if (repo?.git && !repo.git.hasCommit(base.ref)) {
      throw new FatalError(`--link sha ${base.ref} is not a commit in --repo ${repo.root}; fetch it or pick a sha the repo has`);
    }
    if (repo && !repo.primary) {
      if (links.has(repo.alias)) throw new FatalError(`--link given twice for --repo ${repo.alias}`);
      links.set(repo.alias, base);
      return;
    }
    if (link) throw new FatalError(repo ? `--link given twice for --repo ${repo.alias}` : '--link given twice');
    link = base;
  });
  return { link, links };
}

/** The file `rel` under `dir`, as an absolute path, when it is a file there; else undefined. */
const fileUnder = (dir, rel) => {
  const abs = path.join(dir, rel);
  return abs.startsWith(dir + path.sep) && existsSync(abs) && statSync(abs).isFile() ? abs : undefined;
};

export function openRepo({ alias, root, primary, local = root }) {
  if (!existsSync(root) || !statSync(root).isDirectory()) {
    throw new FatalError(`--repo ${root} is not a directory`);
  }
  const top = git(root, ['rev-parse', '--show-toplevel']);
  let files;
  return {
    alias,
    root,
    primary,
    git: top ? gitInfo(top) : undefined,
    exists: (rel) => fileUnder(root, rel) !== undefined,
    // A missing local file is normal: the local root is the reader's checkout, which may lack it.
    localFile: (rel) => fileUnder(path.resolve(local), rel),
    read: (rel) => readFileSync(path.join(root, rel), 'utf8'),
    listFiles: () => (files ??= (git(root, ['ls-files']) ?? '').split('\n').filter(Boolean)),
  };
}

export function gitInfo(top) {
  const rawRemote = git(top, ['remote', 'get-url', 'origin']);
  const remote = rawRemote ? parseRemote(rawRemote) : undefined;
  const { ref, guessed } = pickRef(top);
  return {
    top,
    unknownForge: !remote && rawRemote && isNetworkRemote(rawRemote) ? rawRemote : undefined,
    remote,
    ref,
    guessedRef: guessed,
    inHead: (relToTop) => git(top, ['cat-file', '-e', `HEAD:${relToTop}`]) !== undefined,
    hasCommit: (sha) => git(top, ['cat-file', '-e', `${sha}^{commit}`]) !== undefined,
    hasAt: (sha, relToTop) => git(top, ['cat-file', '-e', `${sha}:${relToTop}`]) !== undefined,
    // `git diff --quiet` exits 1 when the working tree differs, which `git` reports as undefined.
    differsAt: (sha, relToTop) => git(top, ['diff', '--quiet', sha, '--', relToTop]) === undefined,
    readAt: (sha, relToTop) => git(top, ['show', `${sha}:${relToTop}`]),
  };
}

// A sha is only linkable once some remote branch contains it; otherwise the
// default branch is the best address the forge knows, and `main` is a guess the caller reports.
/** @returns {{ ref: string, guessed: boolean }} */
function pickRef(top) {
  const sha = git(top, ['rev-parse', 'HEAD']);
  const pushed = sha && (git(top, ['branch', '-r', '--contains', 'HEAD']) ?? '') !== '';
  if (pushed) return { ref: sha, guessed: false };
  const head = git(top, ['symbolic-ref', 'refs/remotes/origin/HEAD'])?.replace(/^refs\/remotes\/origin\//, '');
  return head ? { ref: head, guessed: false } : { ref: 'main', guessed: true };
}
