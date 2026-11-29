// Every path that resolves in a --repo also opens the reader's own checkout (`--local-root`, default the repo root).
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { parseLinkBase } from '../lib/remote.mjs';
import { parseRepoArgs, withLocalRoots } from '../lib/repos.mjs';
import { commit, headSha, render, tempRepo } from './helpers.mjs';

const RS = 'pub struct Format {}\n\npub fn check() {}\n';
const REMOTE = 'git@github.com:acme/w.git';
const fileUrl = (root, rel) => `file://${encodeURI(path.join(root, rel))}`;
const opener = (root, rel, title = path.join(root, rel)) => `<a class="path-open" href="${fileUrl(root, rel)}" aria-label="open local file" title="${title}">`;

/** A directory holding `files` (path -> content), standing in for the reader's own checkout. */
function checkout(files) {
  const root = mkdtempSync(path.join(tmpdir(), 'revy-local-'));
  Object.entries(files).forEach(([p, c]) => {
    mkdirSync(path.dirname(path.join(root, p)), { recursive: true });
    writeFileSync(path.join(root, p), c);
  });
  return root;
}

test('a path linked to the forge also opens the local file next to the link', async () => {
  const root = tempRepo({ files: { 'src/a.rs': RS }, remote: REMOTE });
  const { html } = await render('# T\n\nSee `src/a.rs`.\n', { roots: [root] });
  assert.match(html, new RegExp(`<a class="path" href="https://github\\.com/acme/w/blob/main/src/a\\.rs">[^]*?</a>${opener(root, 'src/a.rs').replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}`));
});

test('the local link of a line range opens the file and names the lines in its tooltip', async () => {
  const root = tempRepo({ files: { 'src/a.rs': RS }, remote: REMOTE });
  const { html } = await render('# T\n\nSee `src/a.rs:L2-L3`.\n', { roots: [root] });
  assert.ok(html.includes(opener(root, 'src/a.rs', `${path.join(root, 'src/a.rs')}:L2-L3`)));
});

test('the local link of a symbol names its line in its tooltip', async () => {
  const root = tempRepo({ files: { 'src/a.rs': RS }, remote: REMOTE });
  const { html } = await render('# T\n\nSee `src/a.rs::check`.\n', { roots: [root] });
  assert.ok(html.includes(opener(root, 'src/a.rs', `${path.join(root, 'src/a.rs')}:L3`)));
});

test('a path in a repo without a remote is one local link with the absolute path as its tooltip', async () => {
  const root = tempRepo({ files: { 'src/a.rs': RS } });
  const { html } = await render('# T\n\nSee `src/a.rs`.\n', { roots: [root] });
  assert.deepEqual([html.includes(`<a class="path" href="${fileUrl(root, 'src/a.rs')}" title="${path.join(root, 'src/a.rs')}">`), html.includes('class="path-open"')], [true, false]);
});

test('a tree entry found in the repo also opens the local file', async () => {
  const root = tempRepo({ files: { 'src/a.rs': RS }, remote: REMOTE });
  const { html } = await render('# T\n\n```tree\nfiles:\n  - { path: src/a.rs, status: modified }\n```\n', { roots: [root] });
  assert.ok(html.includes(opener(root, 'src/a.rs')));
});

test('a snippet location also opens the local file, its lines in the tooltip', async () => {
  const root = tempRepo({ files: { 'src/a.rs': RS }, remote: REMOTE });
  const { html } = await render('# T\n\n```rust src/a.rs:1-1\npub struct Format {}\n```\n', { roots: [root] });
  assert.ok(html.includes(opener(root, 'src/a.rs', `${path.join(root, 'src/a.rs')}:L1`)));
});

test('a located diff also opens the local file', async () => {
  const root = tempRepo({ files: { 'src/a.rs': RS }, remote: REMOTE });
  const { html } = await render('# T\n\n```diff src/a.rs\n@@ -1,1 +1,1 @@\n-pub struct Old {}\n+pub struct Format {}\n```\n', { roots: [root] });
  assert.ok(html.includes(opener(root, 'src/a.rs')));
});

test('the local link opens the file under the local root instead of the repo root', async () => {
  const root = tempRepo({ files: { 'src/a.rs': RS }, remote: REMOTE });
  const mine = checkout({ 'src/a.rs': RS });
  const { html } = await render('# T\n\nSee `src/a.rs`.\n', { roots: [root], locals: [mine] });
  assert.ok(html.includes(opener(mine, 'src/a.rs')));
});

test('a file missing under the local root gets no local link and no warning', async () => {
  const root = tempRepo({ files: { 'src/a.rs': RS }, remote: REMOTE });
  const mine = checkout({});
  const { html, warnings } = await render('# T\n\nSee `src/a.rs`.\n', { roots: [root], locals: [mine] });
  assert.deepEqual({ opens: html.includes('class="path-open"'), warnings: warnings.filter((w) => !w.startsWith('HEAD is on no remote branch')) }, { opens: false, warnings: [] });
});

test('an unaliased --local-root belongs to the primary repo and an aliased one to its repo', () => {
  const repos = withLocalRoots(parseRepoArgs(['/work/a', 'lib=/work/b']), ['/mine/a', 'lib=/mine/b']);
  assert.deepEqual(repos.map((r) => [r.alias, r.local]), [['a', '/mine/a'], ['lib', '/mine/b']]);
});

test('a --local-root naming no --repo alias is rejected', () => {
  assert.throws(() => withLocalRoots(parseRepoArgs(['/work/a']), ['nope=/mine/x']), { message: '--local-root nope=/mine/x names no --repo alias; aliases: a' });
});

const atSha = (sha) => parseLinkBase(`https://github.com/acme/w@${sha}`);

test('a path absent at the link sha but present locally links the local file, marked local only', async () => {
  const root = tempRepo({ files: { 'src/a.rs': RS } });
  const sha = headSha(root);
  commit(root, { 'src/b.rs': RS });
  const { html } = await render('# T\n\nSee `src/b.rs`.\n', { roots: [root], link: atSha(sha) });
  assert.match(html, new RegExp(`<a class="path path-local" href="${fileUrl(root, 'src/b.rs').replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}" title="${path.join(root, 'src/b.rs')}"><svg[^]*?<code>src/<wbr>b\\.rs</code></a><span class="chip chip-local">local only</span>`));
});

test('a path absent at the link sha and missing under the local root stays unlinked, marked local only', async () => {
  const root = tempRepo({ files: { 'src/a.rs': RS } });
  const sha = headSha(root);
  commit(root, { 'src/b.rs': RS });
  const { html } = await render('# T\n\nSee `src/b.rs`.\n', { roots: [root], locals: [checkout({})], link: atSha(sha) });
  assert.match(html, /<span class="path path-local"><svg[^]*?<code>src\/<wbr>b\.rs<\/code><span class="chip chip-local">local only<\/span><\/span>/);
});

test('a tree entry absent at the link sha but present locally links the local file', async () => {
  const root = tempRepo({ files: { 'src/a.rs': RS } });
  const sha = headSha(root);
  commit(root, { 'src/b.rs': RS });
  const { html } = await render('# T\n\n```tree\nfiles:\n  - { path: src/b.rs, status: modified }\n```\n', { roots: [root], link: atSha(sha) });
  assert.ok(html.includes(`<a class="path path-local" href="${fileUrl(root, 'src/b.rs')}" title="src/b.rs">`));
});

test('a snippet located in a file absent at the link sha but present locally links the local file', async () => {
  const root = tempRepo({ files: { 'src/a.rs': RS } });
  const sha = headSha(root);
  commit(root, { 'src/b.rs': RS });
  const { html } = await render('# T\n\n```rust src/b.rs:1-1\npub struct Format {}\n```\n', { roots: [root], link: atSha(sha) });
  assert.ok(html.includes(`<a class="path cite path-local" href="${fileUrl(root, 'src/b.rs')}" title="${path.join(root, 'src/b.rs')}:L1">`));
});

test('a new file of the plan present in the local root links the local file, marked new', async () => {
  const root = tempRepo({ files: { 'src/a.rs': RS }, remote: REMOTE });
  const mine = checkout({ 'src/new.rs': RS });
  const { html } = await render('# T\n\nChanges:\n- added `src/new.rs`\n\nThe file `src/new.rs` is new.\n', { roots: [root], locals: [mine] });
  assert.ok(html.includes(`<a class="path path-new" href="${fileUrl(mine, 'src/new.rs')}" title="${path.join(mine, 'src/new.rs')}">`));
});
