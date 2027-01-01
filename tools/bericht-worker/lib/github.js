// SPDX-License-Identifier: GPL-3.0-only
//
// GitHub as two apps: each signs a short lived token of its own, and trades it for access to exactly one
// repository with exactly the rights it needs.

const API = 'https://api.github.com';

/** An answer of GitHub that was not the expected one. The text never leaves the relay. */
export class GitHubError extends Error {
  constructor(status, step) {
    super(`github ${step} ${status}`);
    this.status = status;
    this.step = step;
  }
}

const base64url = (bytes) => toBase64(bytes).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');

export function toBase64(bytes) {
  if (typeof bytes.toBase64 === 'function') return bytes.toBase64();
  let text = '';
  for (let i = 0; i < bytes.length; i += 0x8000) text += String.fromCharCode.apply(null, bytes.subarray(i, i + 0x8000));
  return btoa(text);
}

/** DER of `tag` around `body`. */
function der(tag, body) {
  const length = body.length;
  const head = length < 128 ? [length] : length < 256 ? [0x81, length] : [0x82, length >> 8, length & 0xff];
  return Uint8Array.from([tag, ...head, ...body]);
}

/** The bytes of a PEM key as PKCS#8. GitHub hands out PKCS#1 ("RSA PRIVATE KEY"), WebCrypto takes PKCS#8 only. */
export function pkcs8(pem) {
  const body = pem.replace(/-----[^-]+-----/g, '').replace(/\s+/g, '');
  const bytes = Uint8Array.from(atob(body), (c) => c.charCodeAt(0));
  if (!pem.includes('BEGIN RSA PRIVATE KEY')) return bytes;
  const version = [0x02, 0x01, 0x00];
  // rsaEncryption 1.2.840.113549.1.1.1, NULL
  const algorithm = [0x30, 0x0d, 0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01, 0x05, 0x00];
  return der(0x30, Uint8Array.from([...version, ...algorithm, ...der(0x04, bytes)]));
}

export async function appJwt(appId, pem, now = Date.now()) {
  const key = await crypto.subtle.importKey('pkcs8', pkcs8(pem), { name: 'RSASSA-PKCS1-v1_5', hash: 'SHA-256' }, false, ['sign']);
  const encode = (value) => base64url(new TextEncoder().encode(JSON.stringify(value)));
  const seconds = Math.floor(now / 1000);
  const unsigned = `${encode({ alg: 'RS256', typ: 'JWT' })}.${encode({ iat: seconds - 60, exp: seconds + 540, iss: String(appId) })}`;
  const signature = await crypto.subtle.sign('RSASSA-PKCS1-v1_5', key, new TextEncoder().encode(unsigned));
  return `${unsigned}.${base64url(new Uint8Array(signature))}`;
}

const headers = (token) => ({
  accept: 'application/vnd.github+json',
  authorization: `Bearer ${token}`,
  'user-agent': 'VerseKit-Bericht',
  'x-github-api-version': '2022-11-28',
});

export async function call(token, method, path, step, body, accept) {
  const sent = accept ? { ...headers(token), accept } : headers(token);
  let response;
  try {
    response = await fetch(`${API}${path}`, {
      method,
      headers: body === undefined ? sent : { ...sent, 'content-type': 'application/json' },
      body: body === undefined ? undefined : JSON.stringify(body),
      signal: AbortSignal.timeout(15000),
    });
  } catch (e) {
    throw new GitHubError(0, step);
  }
  if (!response.ok) throw new GitHubError(response.status, step);
  if (response.status === 204) return null;
  try {
    return await response.json();
  } catch (e) {
    throw new GitHubError(response.status, step);
  }
}

/** Whether the mark of the relay is the last line: a mark quoted further up is text of a sender. */
export const endsWithMark = (body, mark) => String(body ?? '').trimEnd().split('\n').at(-1).trim() === mark;

/** One app and its one repository. */
export class Repo {
  constructor({ appId, key, repo, permissions }) {
    this.appId = String(appId);
    this.key = key;
    this.repo = repo;
    this.permissions = permissions;
    this.token = null;
    this.expires = 0;
  }

  async access() {
    if (this.token && Date.now() < this.expires) return this.token;
    const jwt = await appJwt(this.appId, this.key);
    const installation = await call(jwt, 'GET', `/repos/${this.repo}/installation`, 'installation');
    const granted = await call(jwt, 'POST', `/app/installations/${Number(installation.id)}/access_tokens`, 'token', {
      repositories: [this.repo.split('/')[1]],
      permissions: this.permissions,
    });
    this.token = granted.token;
    this.expires = Date.now() + 50 * 60 * 1000;
    return this.token;
  }

  async api(method, path, step, body, accept) {
    return call(await this.access(), method, `/repos/${this.repo}${path}`, step, body, accept);
  }

  /** Throws unless the app reaches its repository right now. */
  async reachable() {
    await this.api('GET', '', 'repository');
  }

  /**
   * A new file. One that is there already counts as done: the same report was sent again. GitHub says 422 for that
   * and for other refusals, so it is looked up. 409 means another write moved the branch: once more.
   */
  async putFile(path, content, message) {
    const at = `/contents/${path.split('/').map(encodeURIComponent).join('/')}`;
    // A string is Base64 already.
    const body = { message, content: typeof content === 'string' ? content : toBase64(content) };
    for (let tries = 1; ; tries++) {
      try {
        await this.api('PUT', at, 'file', body);
        return;
      } catch (e) {
        if (e.status === 409 && tries === 1) continue;
        if (e.status !== 422) throw e;
        // Above 1 MB GitHub answers only this media type (and "raw"), up to 100 MB.
        await this.api('GET', at, 'read file', undefined, 'application/vnd.github.object+json').catch(() => { throw e; });
        return;
      }
    }
  }

  createIssue(title, body, labels) {
    return this.api('POST', '/issues', 'issue', { title, body, labels });
  }

  issue(number) {
    return this.api('GET', `/issues/${Number(number)}`, 'read issue');
  }

  editIssue(number, change) {
    return this.api('PATCH', `/issues/${Number(number)}`, 'edit issue', change);
  }

  comment(number, body) {
    return this.api('POST', `/issues/${Number(number)}/comments`, 'comment', { body });
  }

  async comments(number, since) {
    const out = [];
    for (let page = 1; page <= 3; page++) {
      const found = await this.api('GET', `/issues/${Number(number)}/comments?per_page=100&page=${page}${since ? `&since=${since}` : ''}`, 'comments');
      out.push(...found);
      if (found.length < 100) break;
    }
    return out;
  }

  /** Whether an issue or comment was written by this app: nobody else can imitate that. */
  wrote(entry) {
    return String(entry?.performed_via_github_app?.id ?? '') === this.appId;
  }

  /**
   * The issue of this app whose last line is `mark`. The newest first, page by page, back to the time `since`: an
   * issue of a report is never older than the report.
   */
  async findIssue(mark, since) {
    for (let page = 1; page <= 20; page++) {
      const found = await this.api('GET', `/issues?state=all&sort=created&direction=desc&per_page=100&page=${page}&since=${encodeURIComponent(since)}`, 'search');
      const hit = found.find((issue) => this.wrote(issue) && endsWithMark(issue.body, mark));
      if (hit) return hit;
      const oldest = found.at(-1)?.created_at;
      if (found.length < 100 || (oldest && oldest < since)) break;
    }
    return null;
  }
}
