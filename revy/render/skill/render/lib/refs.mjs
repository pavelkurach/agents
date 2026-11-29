// Pure: references in prose that point somewhere else — history refs (`commit <sha>`, `PR #n`, `issue #n`) on the
// project's forge, and ids the document defines itself (`### F3 — …`, `- **R2** — …`).
import { slug } from './slug.mjs';

/** A word character in any script, for whole-word patterns. */
export const WORD = '[\\p{L}\\p{N}_]';
export const HISTORY = new RegExp(`(?<!${WORD})(?:commit ([0-9a-f]{7,40})|PR #(\\d+)|issue #(\\d+))(?!${WORD})`, 'gu');

/** @typedef {{ kind: 'commit' | 'pr' | 'issue', id: string, text: string }} HistoryRef */

/** @returns {HistoryRef} the ref `text` (one `HISTORY` match) names */
export function historyRef(text) {
  const [, sha, pr, issue] = new RegExp(HISTORY.source, 'u').exec(text);
  if (sha) return { kind: 'commit', id: sha, text };
  return pr ? { kind: 'pr', id: pr, text } : { kind: 'issue', id: issue, text };
}

const FORGE_PATHS = {
  github: { commit: 'commit', pr: 'pull', issue: 'issues' },
  gitlab: { commit: '-/commit', pr: '-/merge_requests', issue: '-/issues' },
  bitbucket: { commit: 'commits', pr: 'pull-requests', issue: 'issues' },
};

/** @param {{ kind: 'github' | 'gitlab' | 'bitbucket', host: string, project: string }} remote @param {HistoryRef} ref */
export const historyUrl = (remote, ref) => `https://${remote.host}/${remote.project}/${FORGE_PATHS[remote.kind][ref.kind]}/${ref.id}`;

const PR_FILES = { github: 'pull/{n}/files', gitlab: '-/merge_requests/{n}/diffs', bitbucket: 'pull-requests/{n}/diff' };

/** The files view of PR `n` on the forge. */
export const prFilesUrl = (remote, n) => `https://${remote.host}/${remote.project}/${PR_FILES[remote.kind].replace('{n}', n)}`;

/**
 * The ledger entries that mention `ref`: a commit by its first seven digits, a PR or issue by `PR #n` / `issue #n` or
 * its forge path.
 * @param {Iterable<import('./evidence.mjs').EvidenceEntry>} entries
 */
export function ledgerMentions(entries, ref) {
  const said = {
    commit: new RegExp(`${ref.id.slice(0, 7)}`, 'i'),
    pr: new RegExp(`(?:PR\\s*#|pull/|merge_requests/|pull-requests/)${ref.id}(?!\\d)`, 'i'),
    issue: new RegExp(`(?:issue\\s*#|issues/)${ref.id}(?!\\d)`, 'i'),
  }[ref.kind];
  return [...entries].filter((e) => said.test([e.citation, e.what, e.backs ?? '', ...e.markers].join(' ')));
}

const DEFINED = /^([A-Z]{1,3}\d{1,3})(?=\s*(?:[—–:-]|$))/;
const BARE_ID = /^[A-Z]{1,3}\d{1,3}$/;

/**
 * Ids the document defines: a heading opening `F3 — ` or a paragraph, list item or table cell opening with a bold id
 * (`**R2**`). Each definition's block gets the id `def-<id>`, and its own id text is marked so it does not link to
 * itself. A second definition of an id is reported and the first kept.
 * @returns {{ defined: Map<string, string>, headings: Map<string, number>, warnings: { text: string, line: number }[] }}
 *   `defined`: id -> anchor id; `headings`: the ids a heading defines -> its line
 */
export function definedIds(tokens) {
  const defined = new Map();
  const headings = new Map();
  const warnings = [];
  tokens.forEach((t, i) => {
    if (t.type !== 'inline' || !t.children?.length) return;
    const open = tokens[i - 1];
    const [first, text, close] = t.children;
    const heading = open.type === 'heading_open' && open.tag !== 'h1' ? DEFINED.exec(first.type === 'text' ? first.content : '')?.[1] : undefined;
    const bold = !heading && first.type === 'strong_open' && text?.type === 'text' && close?.type === 'strong_close' && BARE_ID.test(text.content) ? text.content : undefined;
    const id = heading ?? bold;
    if (!id) return;
    const line = (open.map?.[0] ?? 0) + 1;
    if (defined.has(id)) {
      warnings.push({ text: `id ${id} is defined twice; links go to the first`, line });
      return;
    }
    const block = bold && open.type === 'paragraph_open' && tokens[i - 2]?.type === 'list_item_open' ? tokens[i - 2] : open;
    block.attrSet('id', `def-${id}`);
    if (bold) text.meta = { ...text.meta, defines: true };
    else headings.set(id, line);
    defined.set(id, `def-${id}`);
  });
  return { defined, headings, warnings };
}

/**
 * The page with each heading-defined id also answering to its short anchors, the id in lower case and as written
 * (`#f1`, `#F1` for `### F1 — …`): an empty anchor before the heading, and links to a short anchor pointed at the
 * heading itself, so they preview it. A short anchor that is already an id on the page stays that id, reported.
 * @param {string} page @param {Map<string, number>} headings id -> its heading's line
 * @returns {{ page: string, warnings: { text: string, line: number }[] }}
 */
export function aliasHeadingIds(page, headings) {
  const ids = new Set([...page.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]));
  const warnings = [];
  const target = new Map();
  let out = page;
  headings.forEach((line, id) => {
    const anchor = `def-${id}`;
    const free = [...new Set([id.toLowerCase(), id])].filter((alias) => {
      if (!ids.has(alias)) return true;
      warnings.push({ text: `id ${id} cannot also answer to #${alias}, which is already an id on the page; links to #${alias} go there`, line });
      return false;
    });
    if (!free.length) return;
    free.forEach((alias) => target.set(alias, anchor));
    out = out.replace(new RegExp(`<h[2-6] id="${anchor}"`), (open) => `${free.map((alias) => `<span id="${alias}" aria-hidden="true"></span>`).join('')}${open}`);
  });
  if (!target.size) return { page: out, warnings };
  return { page: out.replace(/(<a\s[^>]*?\bhref=")#([^"]+)"/g, (whole, open, id) => (target.has(id) ? `${open}#${target.get(id)}"` : whole)), warnings };
}

/** One whole-word pattern for the defined ids, or undefined without any. */
export const definedPattern = (defined) => (defined.size
  ? new RegExp(`(?<!${WORD}|${WORD}-)(${[...defined.keys()].sort((a, b) => b.length - a.length).join('|')})(?!${WORD}|-${WORD})`, 'gu')
  : undefined);

/** A rendered caption's words as a slug, its tags dropped and its entities read as spaces. */
const captionSlug = (html) => slug(html.replace(/<[^>]*>/g, '').replace(/&[a-zA-Z#0-9]+;/g, ' '));

/**
 * The page with each wanted `fig-<words>` id given to the first figure whose caption opens with those words (whole
 * words, any case, punctuation ignored). Figures nobody links to stay without an id.
 * @param {string} html @param {string[]} wanted ids, `fig-` ones are considered
 */
export function anchorFigures(html, wanted) {
  const asks = [...new Set(wanted.filter((id) => id.startsWith('fig-') && id.length > 4))];
  if (!asks.length) return html;
  const placed = new Set();
  return html.replace(/<figure (class="[^"]*"[^>]*>)<figcaption>([^]*?)<\/figcaption>/g, (whole, rest, caption) => {
    const words = `${captionSlug(caption)}-`;
    const id = asks.find((a) => !placed.has(a) && words.startsWith(`${a.slice(4)}-`));
    if (!id) return whole;
    placed.add(id);
    return `<figure id="${id}" ${rest}<figcaption>${caption}</figcaption>`;
  });
}
