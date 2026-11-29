// The fixed marker vocabulary from common/writing.md § Markup contract, and Conventional Comments labels. Colour
// carries meaning only here.

const STATUS_RE =
  /^(backward-compatible|feature-flag|scaffolding|breaking|one-way|reversible|unaffected|affected|existing|modified|changed|removed|added|new|pass|context|internal|n\/a)(?![\w-])/;

const slug = (word) => (word === 'n/a' ? 'na' : word);

/** Status word -> semantic kind (the colour family of its badge and of its table row's stripe). */
const STATUS_KIND = {
  new: 'new', added: 'new', pass: 'new', 'backward-compatible': 'new',
  changed: 'changed', modified: 'changed', affected: 'changed',
  removed: 'removed', breaking: 'failure', 'one-way': 'oneway',
  reversible: 'context', internal: 'context', existing: 'context', unaffected: 'context', 'n/a': 'context',
  context: 'context', 'feature-flag': 'context', scaffolding: 'context',
};

/** @returns {{word:string, cls:string, kind:string, rest:string} | undefined} */
export function statusOf(text) {
  const m = STATUS_RE.exec(text);
  return m ? { word: m[1], cls: `badge badge-${slug(m[1])}`, kind: STATUS_KIND[m[1]], rest: text.slice(m[1].length) } : undefined;
}

const MARKER_RE = /^(Risk|Accepted|Blind spot|Mitigation|Drift):(?=\s|$)/;
const MARKER_CLASS = { Risk: 'risk', Accepted: 'accepted', 'Blind spot': 'blindspot', Mitigation: 'mitigation', Drift: 'drift' };

/** @returns {{label:string, cls:string} | undefined} */
export function markerOf(text) {
  const m = MARKER_RE.exec(text);
  return m ? { label: `${m[1]}:`, cls: `callout callout-${MARKER_CLASS[m[1]]}` } : undefined;
}

const NEAR_RE = /^((?:risk|accepted|blind ?spot|mitigation|drift)s?\b[^:\n]{0,40}?):/i;

/** A warning for a line that looks like a marker but is not one exactly (it gets no colour); else undefined. */
export function nearMarkerOf(text) {
  const m = NEAR_RE.exec(text);
  if (!m || markerOf(text)) return undefined;
  return `"${m[1]}:" is not a marker, so it is not coloured; start the line with exactly one of ${Object.keys(MARKER_CLASS).map((k) => `"${k}:"`).join(', ')}`;
}

// Conventional Comments (https://conventionalcomments.org/): `<label> [(decorations)]: <subject>`. Praise is left out
// on purpose; a review page keeps colour for what needs acting on.
const LABEL_RE = /^(issue|suggestion|question|nitpick|todo|chore|note|thought)(?: \(([^()]*)\))?(?=:(?:\s|$))/;
const DECORATIONS = new Set(['blocking', 'non-blocking', 'if-minor']);
const LABEL_KIND = { suggestion: 'changed', question: 'oneway', nitpick: 'context', note: 'context', thought: 'context', todo: 'accepted', chore: 'accepted' };

/**
 * A Conventional Comments label opening `text`, and its colour kind: an issue fails unless it is non-blocking or
 * if-minor (then a risk). Undefined for any other opening, a label in another case, or a decoration outside the three.
 * @returns {{ text: string, kind: string, rest: string } | undefined} `text`: the label with its decorations
 */
export function labelOf(text) {
  const m = LABEL_RE.exec(text);
  if (!m) return undefined;
  const [whole, label, decorated] = m;
  const decorations = decorated === undefined ? [] : decorated.split(',').map((d) => d.trim());
  if (!decorations.every((d) => DECORATIONS.has(d))) return undefined;
  const soft = decorations.includes('non-blocking') || decorations.includes('if-minor');
  const kind = label === 'issue' ? (soft ? 'risk' : 'failure') : LABEL_KIND[label];
  return { text: whole, kind, rest: text.slice(whole.length) };
}
