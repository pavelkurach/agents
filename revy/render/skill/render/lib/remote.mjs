// Pure: git remote URL -> forge, and forge + ref + path -> blob URL.

/** @returns {{kind:'github'|'gitlab'|'bitbucket', host:string, project:string} | undefined} */
export function parseRemote(url) {
  const m =
    /^(?:[a-z+]+:\/\/)?(?:[^@/]+@)?([^/:]+)(?::(?:\d+\/|\/)?|\/)(.+?)(?:\.git)?\/?$/i.exec(url.trim());
  if (!m) return undefined;
  const [, host, project] = m;
  const kind = forgeKind(host.toLowerCase());
  return kind && project.includes('/') ? { kind, host, project } : undefined;
}

/** Whether a git remote URL reaches another machine; local paths and file:// URLs do not. */
export function isNetworkRemote(url) {
  const u = url.trim();
  const scheme = /^([a-z][a-z0-9+.-]*):\/\//i.exec(u)?.[1];
  if (scheme) return scheme.toLowerCase() !== 'file';
  // git reads `host:path` as scp-style only when the colon comes before any slash; `C:\repo` is a Windows path.
  return /^[^/]+:/.test(u) && !/^[a-z]:[\\/]/i.test(u);
}

function forgeKind(host) {
  if (host.includes('github')) return 'github';
  if (host === 'gitlab.com' || host.startsWith('gitlab.')) return 'gitlab';
  if (host.includes('bitbucket')) return 'bitbucket';
  return undefined;
}

const encodePath = (p) => p.split('/').map(encodeURIComponent).join('/');

/** @param {{start:number,end?:number}|undefined} lines */
export function blobUrl(remote, ref, filePath, lines) {
  const base = `https://${remote.host}/${remote.project}`;
  const file = `${encodeURIComponent(ref)}/${encodePath(filePath)}`;
  switch (remote.kind) {
    case 'github':
      return `${base}/blob/${file}${lines ? `#L${lines.start}${lines.end ? `-L${lines.end}` : ''}` : ''}`;
    case 'gitlab':
      return `${base}/-/blob/${file}${lines ? `#L${lines.start}${lines.end ? `-${lines.end}` : ''}` : ''}`;
    case 'bitbucket':
      return `${base}/src/${file}${lines ? `#lines-${lines.start}${lines.end ? `:${lines.end}` : ''}` : ''}`;
  }
}

export class LinkBaseError extends Error {}

/**
 * A `--link` value, `<web-url>@<sha>`: the forge project and commit a repo's code links point at; `label` is the
 * argument as given, for messages.
 * @returns {{ remote: {kind:'github'|'gitlab'|'bitbucket', host:string, project:string}, ref: string }}
 */
export function parseLinkBase(arg, label = arg) {
  const at = arg.lastIndexOf('@');
  const [url, ref] = at > 0 ? [arg.slice(0, at), arg.slice(at + 1)] : [arg, ''];
  if (!/^[\w./-]+$/.test(ref) || !/^https?:\/\//.test(url)) {
    throw new LinkBaseError(`--link ${label}: expected <web-url>@<sha>, e.g. https://github.com/org/repo@1a2b3c4`);
  }
  const remote = parseRemote(url);
  if (!remote) throw new LinkBaseError(`--link ${label}: not a GitHub, GitLab or Bitbucket project URL`);
  return { remote, ref };
}
