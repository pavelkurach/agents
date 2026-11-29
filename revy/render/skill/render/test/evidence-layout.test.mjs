// An evidence entry reads as a card: its markers as badges, its citation on a line of its own, its finding a clause
// per line. Its popup is narrow, cut at a height, with the rest behind "more".
import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { after, before, test } from 'node:test';
import { pathToFileURL } from 'node:url';
import puppeteer from 'puppeteer-core';
import { findChrome, onPathIn } from '../check.mjs';
import { clausesOf, parseEvidence } from '../lib/evidence.mjs';
import { render } from './helpers.mjs';

const ledger = (text) => ({ name: 'log.md', ...parseEvidence(`## Evidence\n${text}\n`, 'log.md') });

test('a finding breaks into clauses after each "; " and before each " — "', () => {
  assert.deepEqual(clausesOf('rounds the timeout up; clears events — then waits'), ['rounds the timeout up;', 'clears events', '— then waits']);
});

test('a "; " inside code, parentheses, brackets or quotes does not break a clause', () => {
  assert.deepEqual(clausesOf('calls `a(); b()` (L1; L2) [x; y] "p; q"; done'), ['calls `a(); b()` (L1; L2) [x; y] "p; q";', 'done']);
});

test('a finding without separators is one clause', () => {
  assert.deepEqual(clausesOf('52 call sites'), ['52 call sites']);
});

test('an appendix entry shows each marker as a badge', async () => {
  const { html } = await render('# T\n', { evidence: ledger('E2 via:read+via:grep 52 call sites') });
  assert.ok(html.includes('<span class="ev-via"><span class="ev-badge">via:read</span><span class="ev-badge">via:grep</span></span>'));
});

test('an appendix entry shows its finding a clause per line', async () => {
  const { html } = await render('# T\n', { evidence: ledger('E1 via:read docs/a.md — no design; one table — and a list') });
  assert.ok(html.includes('<span class="ev-what"><span class="ev-clause">no design;</span><span class="ev-clause">one table</span><span class="ev-clause">— and a list</span></span>'));
});

const chrome = findChrome(process.env, existsSync, onPathIn(process.env, existsSync));
const inChrome = { skip: !chrome && 'no Chrome' };
let browser;
before(async () => { browser = chrome && await puppeteer.launch({ executablePath: chrome, headless: true }); });
after(async () => browser && browser.close());

async function open(md, evidence) {
  const { html } = await render(md, { evidence });
  const file = path.join(mkdtempSync(path.join(tmpdir(), 'revy-ev-')), 'page.html');
  writeFileSync(file, html);
  const page = await browser.newPage();
  await page.setViewport({ width: 1280, height: 1000 });
  await page.goto(pathToFileURL(file).href, { waitUntil: 'load' });
  return page;
}

const LONG = `E1 via:lsp docs/a.md — ${Array.from({ length: 30 }, (_, i) => `clause ${i} names a thing the reader may want`).join('; ')}`;
const SHORT = 'E1 via:read docs/a.md — no design';

test('an evidence popup is at most 44ch wide', inChrome, async () => {
  const page = await open('# T\n\nSee E1.\n', ledger(LONG));
  await page.hover('a.ev');
  assert.equal(await page.$eval('#revy-tip', (t) => {
    const probe = document.createElement('span');
    probe.style.cssText = 'display:inline-block;width:44ch';
    t.append(probe);
    const cs = getComputedStyle(t);
    const room = probe.offsetWidth + parseFloat(cs.paddingLeft) + parseFloat(cs.paddingRight) + parseFloat(cs.borderLeftWidth) * 2;
    probe.remove();
    return t.offsetWidth <= room + 1;
  }), true);
});

test('a long evidence popup is cut at its height behind a more toggle', inChrome, async () => {
  const page = await open('# T\n\nSee E1.\n', ledger(LONG));
  await page.hover('a.ev');
  assert.deepEqual(await page.$eval('#revy-tip', (t) => {
    const body = t.querySelector('.tip-body');
    return [body.scrollHeight > body.clientHeight, t.querySelector('button.tip-more')?.textContent, t.querySelector('button.tip-more')?.getAttribute('aria-expanded')];
  }), [true, 'more', 'false']);
});

test('more expands the popup in place', inChrome, async () => {
  const page = await open('# T\n\nSee E1.\n', ledger(LONG));
  await page.hover('a.ev');
  await page.click('#revy-tip button.tip-more');
  assert.deepEqual(await page.$eval('#revy-tip', (t) => {
    const body = t.querySelector('.tip-body');
    return [t.hidden, body.scrollHeight <= body.clientHeight + 1, t.querySelector('button.tip-more').getAttribute('aria-expanded')];
  }), [false, true, 'true']);
});

test('a short evidence popup has no more toggle', inChrome, async () => {
  const page = await open('# T\n\nSee E1.\n', ledger(SHORT));
  await page.hover('a.ev');
  assert.equal(await page.$eval('#revy-tip', (t) => t.querySelector('button.tip-more')), null);
});

test('an evidence popup puts its badge, citation and each clause on lines of their own', inChrome, async () => {
  const page = await open('# T\n\nSee E1.\n', ledger('E1 via:read docs/a.md — no design; one table'));
  await page.hover('a.ev');
  assert.deepEqual(await page.$eval('#revy-tip', (t) => [...t.querySelectorAll('.ev-via, .ev-cite, .ev-clause')].map((e) => Math.round(e.getBoundingClientRect().top))
    .every((top, i, all) => i === 0 || top > all[i - 1])), true);
});

test('a web address cited by an entry is a link', async () => {
  const { html } = await render('# T\n', { evidence: ledger('E1 via:doc https://example.com/runs/42 — CI failed') });
  assert.ok(html.includes('<span class="ev-cite"><a href="https://example.com/runs/42">https://example.com/runs/42</a></span>'));
});
