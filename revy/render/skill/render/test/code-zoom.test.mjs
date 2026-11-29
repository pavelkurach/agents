// Code blocks and diffs zoom like diagrams: −, the level, +, Fit; Fit shrinks the text to the longest line, down to
// a 10px floor.
import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { after, before, test } from 'node:test';
import { pathToFileURL } from 'node:url';
import puppeteer from 'puppeteer-core';
import { findChrome, onPathIn } from '../check.mjs';
import { render } from './helpers.mjs';

const chrome = findChrome(process.env, existsSync, onPathIn(process.env, existsSync));
const inChrome = { skip: !chrome && 'no Chrome' };
let browser;
before(async () => { browser = chrome && await puppeteer.launch({ executablePath: chrome, headless: true }); });
after(async () => browser && browser.close());

/** A rendered page open in Chrome at `width`, storage cleared; `script: false` opens it without its script. */
async function open(md, { width = 1280, script = true } = {}) {
  const { html } = await render(md);
  const file = path.join(mkdtempSync(path.join(tmpdir(), 'revy-zoom-')), 'page.html');
  writeFileSync(file, html);
  const page = await browser.newPage();
  await page.setJavaScriptEnabled(script);
  await page.setViewport({ width, height: 1600 });
  await page.goto(pathToFileURL(file).href, { waitUntil: 'load' });
  if (script) {
    await page.evaluate(() => localStorage.clear());
    await page.reload({ waitUntil: 'load' });
  }
  return page;
}

const fontOf = (page, sel = '.codeblock pre') => page.$eval(sel, (p) => getComputedStyle(p).fontSize);
const level = (page) => page.$eval('.zoom-tools output', (o) => o.textContent);
const fitsIn = (page, sel) => page.$eval(sel, (b) => b.scrollWidth <= b.clientWidth + 1);

const SHORT = '# T\n\n```rust\nfn main() {}\n```\n';
const longFence = (n) => `# T\n\n\`\`\`rust\nlet s = "${'x'.repeat(n)}";\n\`\`\`\n`;
const longDiff = (n) => `# T\n\n## Change\n\n\`\`\`diff src/a.rs\n@@ -1,1 +1,1 @@\n-let a = "${'a'.repeat(n)}";\n+let b = "${'b'.repeat(n)}";\n\`\`\`\n`;

test('a code block gets a zoom toolbar at 100%', inChrome, async () => {
  const page = await open(SHORT);
  assert.deepEqual(await page.$$eval('.zoom-tools :is(button, output)', (els) => els.map((e) => e.getAttribute('aria-label') + ' ' + e.textContent)),
    ['Zoom out −', 'Zoom level 100%', 'Zoom in +', 'Fit to width Fit']);
});

test('without the script a code block has no zoom toolbar', inChrome, async () => {
  const page = await open(SHORT, { script: false });
  assert.equal(await page.$$eval('.zoom-tools', (t) => t.length), 0);
});

test('zooming in enlarges the code text by one step', inChrome, async () => {
  const page = await open(SHORT);
  await page.click('.zoom-tools [data-z="in"]');
  assert.deepEqual([await fontOf(page), await level(page)], ['17.5px', '125%']);
});

test('zooming out stops at the 10px floor', inChrome, async () => {
  const page = await open(SHORT);
  await page.click('.zoom-tools [data-z="out"]');
  await page.click('.zoom-tools [data-z="out"]');
  assert.deepEqual([await fontOf(page), await level(page)], ['10px', '71%']);
});

test('Fit shrinks a long line until the block no longer scrolls', inChrome, async () => {
  const page = await open(longFence(90));
  await page.click('.zoom-tools [data-z="fit"]');
  assert.deepEqual([await fitsIn(page, '.codeblock'), parseFloat(await fontOf(page)) < 14], [true, true]);
});

test('Fit stops at the 10px floor and the block scrolls', inChrome, async () => {
  const page = await open(longFence(600));
  await page.click('.zoom-tools [data-z="fit"]');
  assert.deepEqual([await fontOf(page), await fitsIn(page, '.codeblock')], ['10px', false]);
});

test('Fit leaves a block that already fits at 100%', inChrome, async () => {
  const page = await open(SHORT);
  await page.click('.zoom-tools [data-z="fit"]');
  assert.equal(await level(page), '100%');
});

test('an overflowing code block opens at 100%', inChrome, async () => {
  const page = await open(longFence(90));
  assert.equal(await fontOf(page), '14px');
});

test('an overflowing side-by-side diff opens at Fit', inChrome, async () => {
  const page = await open(longDiff(50));
  assert.deepEqual([await fitsIn(page, '.split-head'), parseFloat(await fontOf(page, '.split-head pre')) < 14], [true, true]);
});

test('a diff toolbar holds the view switch and the zoom tools', inChrome, async () => {
  const page = await open(longDiff(50));
  assert.deepEqual(await page.$$eval('figure.diff .code-controls > *', (els) => els.map((e) => e.className)), ['diff-views', 'fig-group zoom-tools']);
});

test('switching an overflowing diff to unified opens it at 100%', inChrome, async () => {
  const page = await open(longDiff(50));
  await page.click('.diff-views button:first-child');
  assert.equal(await fontOf(page, 'figure.diff > .codeblock:not(.diff-split) pre'), '14px');
});

test('the page-wide Fit choice opens every overflowing block at Fit, after a reload too', inChrome, async () => {
  const page = await open(longFence(90));
  await page.click('.toc-title .code-fit-toggle, .eyebrow .code-fit-toggle');
  await page.reload({ waitUntil: 'load' });
  assert.deepEqual([await fitsIn(page, '.codeblock'), await page.$eval('.code-fit-toggle', (b) => b.getAttribute('aria-pressed'))], [true, 'true']);
});

test('the page-wide 100% choice opens an overflowing side-by-side diff at 100%', inChrome, async () => {
  const page = await open(longDiff(50));
  await page.click('.code-fit-toggle');
  await page.click('.code-fit-toggle');
  assert.equal(await fontOf(page, '.split-head pre'), '14px');
});

test('a block zoomed by hand keeps its zoom when the page-wide choice changes', inChrome, async () => {
  const page = await open(longFence(90));
  await page.click('.zoom-tools [data-z="in"]');
  await page.click('.code-fit-toggle');
  assert.equal(await level(page), '125%');
});

test('a chunk note still pops up at Fit', inChrome, async () => {
  const page = await open(`# T\n\n\`\`\`rust src/a.rs:1-3 walk\nlet s = "${'x'.repeat(90)}";\nlet t = 1;\nlet u = 2;\n\`\`\`\n\n- L1-L2 — sets s and t\n`);
  await page.click('.zoom-tools [data-z="fit"]');
  await page.hover('#snip-3-L2');
  assert.equal(await page.$eval('#revy-tip', (t) => (t.hidden ? null : t.textContent)), 'L1-L2 sets s and t');
});

test('the two sides of a diff at the floor still scroll together', inChrome, async () => {
  const page = await open(longDiff(400));
  await page.$eval('.split-head', (s) => { s.scrollLeft = 120; });
  await page.waitForFunction(() => document.querySelector('.split-base').scrollLeft === 120);
  assert.equal(await page.$eval('.split-base', (s) => s.scrollLeft), 120);
});
