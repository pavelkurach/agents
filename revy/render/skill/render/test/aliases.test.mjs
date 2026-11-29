// Dependency sources (a crate in the cargo registry, the std library of a toolchain) are cited through a --repo alias;
// a source outside every repo is cited `external:` for reference only.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { parseEvidence } from '../lib/evidence.mjs';
import { FatalError } from '../lib/repos.mjs';
import { headSha, pushed, renderWith, tempRepo } from './helpers.mjs';

/** A plain directory, no git, standing in for `~/.cargo/registry/src/<index>/mio-1.2.5` or a toolchain's library. */
function sourceDir(files) {
  const root = mkdtempSync(path.join(tmpdir(), 'revy-dep-'));
  Object.entries(files).forEach(([p, c]) => {
    mkdirSync(path.dirname(path.join(root, p)), { recursive: true });
    writeFileSync(path.join(root, p), c);
  });
  return root;
}

const MIO = { 'src/sys/unix/mod.rs': '// backends\nmod selector;\n' };
const STD = { 'std/src/sys/io/error/unix.rs': 'use crate::io;\n\npub fn decode_error_kind(errno: i32) -> io::ErrorKind {\n    todo!()\n}\n' };
/** The primary repo, its HEAD on a remote branch so its links need no guessed ref. */
function tokio() {
  const root = tempRepo({ files: { 'tokio/src/lib.rs': '//! tokio\n' }, remote: 'git@github.com:tokio-rs/tokio.git' });
  pushed(root);
  return root;
}
const fileUrl = (root, rel) => `file://${encodeURI(path.join(root, rel))}`;

test('a citation through a dependency alias links the dependency file locally', async () => {
  const mio = sourceDir(MIO);
  const { html } = await renderWith('# T\n\nSee `mio:src/sys/unix/mod.rs:L2`.\n', { repo: [tokio(), `mio=${mio}`] });
  assert.ok(html.includes(`<a class="path" href="${fileUrl(mio, 'src/sys/unix/mod.rs')}" title="${path.join(mio, 'src/sys/unix/mod.rs')}:L2">`));
});

test('a dependency without a git remote gets no forge link and no warning, even with --link', async () => {
  const root = tokio();
  const mio = sourceDir(MIO);
  const { warnings } = await renderWith('# T\n\nSee `mio:src/sys/unix/mod.rs:L2`.\n', { repo: [root, `mio=${mio}`], link: [`https://github.com/tokio-rs/tokio@${headSha(root)}`] });
  assert.deepEqual(warnings, []);
});

test('a std citation through a toolchain alias resolves its symbol to a line', async () => {
  const std = sourceDir(STD);
  const { html } = await renderWith('# T\n\nSee `std:std/src/sys/io/error/unix.rs::decode_error_kind`.\n', { repo: [tokio(), `std=${std}`] });
  assert.ok(html.includes(`title="${path.join(std, 'std/src/sys/io/error/unix.rs')}:L3"`));
});

test('a std path expression stays code when a std alias exists', async () => {
  const { html } = await renderWith('# T\n\nIt calls `std::thread::sleep`.\n', { repo: [tokio(), `std=${sourceDir(STD)}`] });
  assert.ok(html.includes('<code class="code">std::<wbr>thread::<wbr>sleep</code>'));
});

test('an external citation renders as plain code without its marker', async () => {
  const { html } = await renderWith('# T\n\nSee `external:~/.cargo/registry/src/x/mio-1.2.5/src/poll.rs:L438-L440`.\n', { repo: [tokio()] });
  assert.ok(html.includes('<code class="code">~/<wbr>.cargo/<wbr>registry/<wbr>src/<wbr>x/<wbr>mio-1.2.5/<wbr>src/<wbr>poll.rs:L438-L440</code>'));
});

test('an external citation of a repo-shaped path does not warn', async () => {
  const { warnings } = await renderWith('# T\n\nSee `external:vendor/zlib/inflate.c:L10`.\n', { repo: [tokio()] });
  assert.deepEqual(warnings, []);
});

test('an external citation in the evidence ledger renders as plain code without a warning', async () => {
  const evidence = { name: 'log.md', ...parseEvidence('## Evidence\nE1 via:read external:/opt/src/zlib/inflate.c:L10 — reads ahead\n', 'log.md') };
  const { html, warnings } = await renderWith('# T\n\nSee E1.\n', { repo: [tokio()], evidence });
  assert.deepEqual([warnings, html.includes('<span class="ev-cite"><code class="code">/<wbr>opt/<wbr>src/<wbr>zlib/<wbr>inflate.c:L10</code></span>')], [[], true]);
});

test('a --repo aliased external is refused, since external marks sources outside every repo', () => {
  assert.throws(() => renderWith('# T\n', { repo: [`external=${sourceDir(MIO)}`] }), { constructor: FatalError, message: '--repo alias "external" is reserved for citations outside every repo; pick another alias' });
});
