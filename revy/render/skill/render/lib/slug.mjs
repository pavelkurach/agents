/** Pure: text as lower-case words joined by hyphens (`Retry and breaker` -> `retry-and-breaker`); '' without any. */
export const slug = (text) => text.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
