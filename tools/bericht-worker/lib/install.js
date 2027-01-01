// SPDX-License-Identifier: GPL-3.0-only
//
// Whether an app belongs to the owner, has exactly its rights and is installed in exactly its one repository. The
// setup script asks with a key it holds, the test receiver with its own (`/v2/check`): one rule for both. The
// answers count repositories and never name them: `/v2/check` is open to anybody.

import { appJwt, call } from './github.js';

/** The rights of each app, no more. */
export const PERMISSIONS = { OPEN: { issues: 'write' }, INTERN: { issues: 'write', contents: 'write' } };

/** GitHub adds reading of the metadata to every app on its own. */
function sameRights(granted, wanted) {
  const found = Object.entries(granted ?? {}).filter(([name, level]) => !(name === 'metadata' && level === 'read'));
  return found.length === Object.keys(wanted).length && found.every(([name, level]) => wanted[name] === level);
}

/**
 * null if all is well, else what is wrong, in German for the owner. `name` is how the app is called there,
 * `wanted` its `repo`, `owner` and `permissions`.
 */
export async function installationProblem(name, appId, key, { repo, owner, permissions }) {
  if (!appId || !key) return `${name}: App-Nummer oder Schlüssel fehlen noch.`;
  const mine = (login) => String(login ?? '').toLowerCase() === String(owner).toLowerCase();
  try {
    const jwt = await appJwt(appId, key);
    const app = await call(jwt, 'GET', '/app', 'app');
    if (!mine(app.owner?.login)) return `${name} gehört einem anderen Konto als ${owner}.`;
    if (!sameRights(app.permissions, permissions)) return `${name} hat andere Rechte, als sie braucht.`;
    const found = await call(jwt, 'GET', '/app/installations', 'installations');
    if (found.length === 0) return `${name} ist noch nirgends installiert.`;
    if (found.length !== 1) return `${name}: ${found.length} Installationen statt einer.`;
    const [installation] = found;
    if (!mine(installation.account?.login)) return `${name} ist bei einem anderen Konto als ${owner} installiert.`;
    if (installation.repository_selection !== 'selected') {
      return `${name} ist für alle Repositories installiert. Dort „Only select repositories“ wählen und nur das vorgesehene ankreuzen.`;
    }
    const { token } = await call(jwt, 'POST', `/app/installations/${Number(installation.id)}/access_tokens`, 'token');
    const { repositories } = await call(token, 'GET', '/installation/repositories', 'repositories');
    if (repositories.length !== 1) {
      return `${name} ist in ${repositories.length} Repositories installiert, es darf nur das vorgesehene sein.`;
    }
    if (repositories[0].full_name !== repo) return `${name} ist im falschen Repository installiert.`;
    return null;
  } catch (e) {
    return `${name}: GitHub nimmt den Schlüssel noch nicht an (${e.status ?? e.name}).`;
  }
}
