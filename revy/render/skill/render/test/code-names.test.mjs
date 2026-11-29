import assert from 'node:assert/strict';
import { test } from 'node:test';
import { render } from './helpers.mjs';

const preOf = (html, from) => /<pre[^>]*>/.exec(html.slice(html.indexOf(from)))[0];
const NEW_FILE = '```diff src/new.rs\n@@ -0,0 +1,2 @@\n+fn a() {}\n+fn b() {}\n```\n';

test('a captioned code block is a keyboard-reachable region named by its caption', async () => {
  const { html } = await render('# T\n\n```rust src/lib.rs — entry point\nfn main() {}\n```\n');
  assert.match(preOf(html, 'codeblock'), /tabindex="0" role="region" aria-label="src\/lib.rs — entry point">$/);
});

test('an uncaptioned code block is a region named by its language', async () => {
  const { html } = await render('# T\n\n```rust\nfn main() {}\n```\n');
  assert.match(preOf(html, 'codeblock'), /tabindex="0" role="region" aria-label="rust code">$/);
});

test('a plain code block is a keyboard-reachable region too', async () => {
  const { html } = await render('# T\n\n```text\nout\n```\n');
  assert.equal(preOf(html, 'codeblock'), '<pre class="plain" tabindex="0" role="region" aria-label="text code">');
});

test('a snippet is a region named by its location', async () => {
  const { html } = await render('# T\n\n```rust src/a.rs:240-242 the early return\nfn a() {\n    return;\n}\n```\n');
  assert.match(preOf(html, 'codeblock'), /role="region" aria-label="src\/a.rs:240-242">$/);
});

test('a unified diff is a region named after its file', async () => {
  const { html } = await render(`# T\n\n${NEW_FILE}`);
  assert.match(preOf(html, 'codeblock'), /role="region" aria-label="diff of src\/new.rs">$/);
});

test('the empty base side of a new file is still a named region', async () => {
  const { html } = await render(`# T\n\n${NEW_FILE}`);
  assert.match(preOf(html, 'split-base'), /role="region" aria-label="base of src\/new.rs">$/);
});

test('the head side of a split diff is a region named after its file', async () => {
  const { html } = await render(`# T\n\n${NEW_FILE}`);
  assert.match(preOf(html, 'split-head'), /role="region" aria-label="head of src\/new.rs">$/);
});
