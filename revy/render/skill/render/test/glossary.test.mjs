import assert from 'node:assert/strict';
import { test } from 'node:test';
import { render, tempRepo } from './helpers.mjs';

const GLOSSARY = '\n\n## Glossary\n\n- probe: the one call let through\n- rule: one rule file\n- rule floor: rules every reviewer answers\n- `state.json`: review state\n';
const term = (href, title, text) => `<a class="term" href="${href}" title="${title}">${text}</a>`;

test('a glossary term in prose links its entry with the definition as its tip', async () => {
  const { html } = await render(`# T\n\nOne probe goes out.${GLOSSARY}`);
  assert.ok(html.includes(`<p>One ${term('#g-probe', 'the one call let through', 'probe')} goes out.</p>`));
});

test('a term matches regardless of case and keeps its own case', async () => {
  const { html } = await render(`# T\n\nProbe first.${GLOSSARY}`);
  assert.ok(html.includes(`<p>${term('#g-probe', 'the one call let through', 'Probe')} first.</p>`));
});

test('a plural of a term links the term', async () => {
  const { html } = await render(`# T\n\nTwo probes.${GLOSSARY}`);
  assert.ok(html.includes(`<p>Two ${term('#g-probe', 'the one call let through', 'probes')}.</p>`));
});

test('a word that only starts with a term is not linked', async () => {
  const { html } = await render(`# T\n\nProbing never stops.${GLOSSARY}`);
  assert.ok(html.includes('<p>Probing never stops.</p>'));
});

test('the longest term wins over a shorter one inside it', async () => {
  const { html } = await render(`# T\n\nThe rule floor holds.${GLOSSARY}`);
  assert.ok(html.includes(`<p>The ${term('#g-rule-floor', 'rules every reviewer answers', 'rule floor')} holds.</p>`));
});

test('a term in a heading is not linked', async () => {
  const { html } = await render(`# T\n\n## The probe\n\nx${GLOSSARY}`);
  assert.ok(html.includes('<h2>The probe</h2>'));
});

test('a term inside a code span is not linked', async () => {
  const { html } = await render(`# T\n\nCall \`send_probe()\`.${GLOSSARY}`);
  assert.ok(html.includes('<p>Call <code class="code">send_probe()</code>.</p>'));
});

test('a code span that is exactly a term links it', async () => {
  const { html } = await render(`# T\n\nWrites \`state.json\`.${GLOSSARY}`);
  assert.ok(html.includes(`<p>Writes ${term('#g-state-json', 'review state', '<code class="code">state.json</code>')}.</p>`));
});

test('a term inside a link is not linked again', async () => {
  const { html } = await render(`# T\n\nSee [the probe](#glossary).${GLOSSARY}`);
  assert.ok(html.includes('<a href="#glossary">the probe</a>'));
});

test('a term in a table cell is linked', async () => {
  const { html } = await render(`# T\n\n| a |\n|---|\n| a probe |${GLOSSARY}`);
  assert.ok(html.includes(`<td>a ${term('#g-probe', 'the one call let through', 'probe')}</td>`));
});

test('a definition that links a section sends a click on the term there', async () => {
  const { html } = await render('# T\n\nThe owner waits.\n\n## Glossary\n\n- owner: who runs it, see [Journey](#journey)\n\n## Journey\n\nx\n');
  assert.ok(html.includes(term('#journey', 'who runs it, see Journey', 'owner')));
});

test('a linked glossary entry carries the id its terms point at', async () => {
  const { html } = await render(`# T\n\nOne probe.${GLOSSARY}`);
  assert.ok(html.includes('<div id="g-probe"><dt>probe</dt>'));
});

test('a glossary entry nothing links to still carries its id', async () => {
  const { html } = await render(`# T\n\nOne probe.${GLOSSARY}`);
  assert.ok(html.includes('<div id="g-rule-floor"><dt>rule floor</dt>'));
});

test('a code-span glossary term named only by a diagram node carries the id the node links to', async () => {
  const { html } = await render('# T\n\n```mermaid\nflowchart LR\n  A["Role::of"] --> B[x]\n```\n\n## Glossary\n\n- `Role::of`: labels each review\n');
  assert.deepEqual([html.includes('<a class="node-link node-term" href="#g-role-of">'), html.includes('<div id="g-role-of"><dt>')], [true, true]);
});

test('two glossary terms with the same slug get distinct ids', async () => {
  const { html } = await render('# T\n\n## Glossary\n\n- `Role::of`: the function\n- role of: the idea\n');
  assert.deepEqual([html.includes('<div id="g-role-of"><dt>'), html.includes('<div id="g-role-of-2"><dt>')], [true, true]);
});

test('a code span that is a code-shaped glossary term links the term and keeps its code pill', async () => {
  const { html } = await render('# T\n\nThen `Role::of` labels it.\n\n## Glossary\n\n- `Role::of`: labels each review\n');
  assert.ok(html.includes('<a class="term" href="#g-role-of" title="labels each review"><code class="code">Role::<wbr>of</code></a>'));
});

test('a glossary under a label inside another section links its terms', async () => {
  const { html } = await render('# T\n\n## Scope\n\nThe coordinator reads it.\n\n## Orientation\n\nGlossary:\n- coordinator: the agent running the skill\n');
  assert.ok(html.includes(term('#g-coordinator', 'the agent running the skill', 'coordinator')));
});

test('a term naming several variants links each of them', async () => {
  const { html } = await render('# T\n\nUndecided, then Skipped.\n\n## Glossary\n\n- Undecided, Skipped: a specialist state\n');
  assert.ok(html.includes(`<p>${term('#g-undecided-skipped', 'a specialist state', 'Undecided')}, then ${term('#g-undecided-skipped', 'a specialist state', 'Skipped')}.</p>`));
});

test('a term in a component field is linked', async () => {
  const { html } = await render(`# T\n\n\`\`\`steps\nsteps: [{ node: send a probe, verb: then }, done]\n\`\`\`${GLOSSARY}`);
  assert.ok(html.includes(term('#g-probe', 'the one call let through', 'probe')));
});

test('a code span that is a repository path stays a path link, not a term', async () => {
  const root = tempRepo({ files: { 'src/state.json': '{}' } });
  const { html } = await render('# T\n\nReads `src/state.json`.\n\n## Glossary\n\n- src/state.json: the state\n', { roots: [root] });
  assert.equal(html.split('</head>')[1].includes('class="term"'), false);
});

test('a term in its own definition is not linked', async () => {
  const { html } = await render(`# T\n\nx${GLOSSARY}`);
  assert.ok(html.includes('<dt>rule</dt><dd>one rule file</dd>'));
});

test('a term joined to another word by a hyphen is part of that word, not linked', async () => {
  const { html } = await render(`# T\n\nThe rule-index and probe-based checks.${GLOSSARY}`);
  assert.ok(html.includes('<p>The rule-index and probe-based checks.</p>'));
});

const CB = '\n\n## FAQ\n\n### What is a circuit breaker?\n\nA counter that stops calls.\n\n## Glossary\n\n- circuit breaker: rejects calls after failures [more](#what-is-a-circuit-breaker)\n';
const cbTerm = (text) => `<a class="term" href="#what-is-a-circuit-breaker" title="rejects calls after failures more">${text}</a>`;

test('a glossary definition keeps its markdown link as a working link in the entry', async () => {
  const { html } = await render(`# T\n\nA circuit breaker.${CB}`);
  assert.ok(html.includes('<dd>rejects calls after failures <a href="#what-is-a-circuit-breaker">more</a></dd>'));
});

test('a multi-word term is linked in prose', async () => {
  const { html } = await render(`# T\n\nThe circuit breaker opens.${CB}`);
  assert.ok(html.includes(`<p>The ${cbTerm('circuit breaker')} opens.</p>`));
});

test('the plural of a multi-word term is linked', async () => {
  const { html } = await render(`# T\n\nBoth circuit breakers open.${CB}`);
  assert.ok(html.includes(`<p>Both ${cbTerm('circuit breakers')} open.</p>`));
});

test('a multi-word term is linked in a table cell', async () => {
  const { html } = await render(`# T\n\n| what | why |\n| --- | --- |\n| guard | the circuit breaker |${CB}`);
  assert.ok(html.includes(`<td>the ${cbTerm('circuit breaker')}</td>`));
});

test('a multi-word term is linked in component text', async () => {
  const { html } = await render(`# T\n\n\`\`\`cards\ndecisions:\n  - question: Where does the circuit breaker live?\n    chosen: in memory\n    reversibility: internal\n\`\`\`\n${CB}`);
  assert.ok(html.includes(`Where does the ${cbTerm('circuit breaker')} live?`));
});

test('a diagram node naming a multi-word term links it', async () => {
  const { html } = await render(`# T\n\n## Flow\n\n\`\`\`mermaid Calls\nflowchart LR\n  a[circuit breaker] --> b[store]\n\`\`\`\n${CB}`);
  assert.match(html, /<a class="node-link node-term" href="#what-is-a-circuit-breaker">/);
});

test('a term is not linked inside its own FAQ heading', async () => {
  const { html } = await render(`# T\n\nx${CB}`);
  assert.match(html, /<h3[^>]*>What is a circuit breaker\?<\/h3>/);
});

test('a term inside a longer code span is not linked', async () => {
  const { html } = await render(`# T\n\nRun \`open the circuit breaker now\`.${CB}`);
  assert.ok(html.includes('<code class="code">open the circuit breaker now</code>'));
});
