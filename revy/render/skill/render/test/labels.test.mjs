// Conventional Comments labels (https://conventionalcomments.org/) as coloured chips.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { labelOf } from '../lib/markers.mjs';
import { render } from './helpers.mjs';

const body = (html) => html.split('</head>')[1];

test('a blocking issue reads as a failure', () => {
  assert.deepEqual(labelOf('issue (blocking): total drops the last item'), { text: 'issue (blocking)', kind: 'failure', rest: ': total drops the last item' });
});

test('a non-blocking issue reads as a risk', () => {
  assert.equal(labelOf('issue (non-blocking): the name hides the unit').kind, 'risk');
});

test('an issue that blocks only if minor reads as a risk', () => {
  assert.equal(labelOf('issue (if-minor): the name hides the unit').kind, 'risk');
});

test('an undecorated issue reads as a failure', () => {
  assert.equal(labelOf('issue: total drops the last item').kind, 'failure');
});

test('a suggestion reads as a change', () => {
  assert.equal(labelOf('suggestion: name it `limit`').kind, 'changed');
});

test('a question reads as the violet kind', () => {
  assert.equal(labelOf('question (non-blocking): why two passes?').kind, 'oneway');
});

test('a nitpick, a note and a thought read as context', () => {
  assert.deepEqual(['nitpick: a', 'note: b', 'thought: c'].map((t) => labelOf(t).kind), ['context', 'context', 'context']);
});

test('a todo and a chore read as amber', () => {
  assert.deepEqual(['todo: a', 'chore: b'].map((t) => labelOf(t).kind), ['accepted', 'accepted']);
});

test('praise is not a styled label', () => {
  assert.equal(labelOf('praise: clear names'), undefined);
});

test('a label with a decoration outside the three is not a styled label', () => {
  assert.equal(labelOf('issue (security): the token leaks'), undefined);
});

test('a label word without its colon is not a styled label', () => {
  assert.equal(labelOf('note that the cache is cold'), undefined);
});

test('a label in another case is not a styled label', () => {
  assert.equal(labelOf('Issue (blocking): total drops the last item'), undefined);
});

test('a paragraph opening with a label shows the label as a chip and keeps its words', async () => {
  const { html } = await render('# T\n\nissue (blocking): total drops the last item\n');
  assert.ok(body(html).includes('<p><span class="cc-label k-failure">issue (blocking)</span>: total drops the last item</p>'));
});

test('a list item opening with a label shows the label as a chip', async () => {
  const { html } = await render('# T\n\n- suggestion: name it `limit`\n');
  assert.match(body(html), /<li><span class="cc-label k-changed">suggestion<\/span>: name it <code class="code">limit<\/code><\/li>/);
});

test('a table cell opening with a label shows the label as a chip', async () => {
  const { html } = await render('# T\n\n| Finding | Where |\n| --- | --- |\n| question: why two passes? | here |\n');
  assert.ok(body(html).includes('<td><span class="cc-label k-oneway">question</span>: why two passes?</td>'));
});

test('a label in the middle of a sentence stays text', async () => {
  const { html } = await render('# T\n\nThis is an issue (blocking): total drops.\n');
  assert.ok(body(html).includes('<p>This is an issue (blocking): total drops.</p>'));
});

test('a glossary term that is a label word stays a term', async () => {
  const { html } = await render('# T\n\n## Glossary\n\n- note: a remark on a line\n');
  assert.ok(body(html).includes('<div id="g-note"><dt>note</dt><dd>a remark on a line</dd></div>'));
});
