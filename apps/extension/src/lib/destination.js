// The « Casier » and « Dossier » lists of the save form and of the passkey consent window
// (`docs/api-locale.md` § 28). Options are set with textContent only.

import { folderPaths } from './decide.js';

/**
 * Fills `lockerSelect` with `targets` (the personal locker chosen) and keeps `folderSelect`
 * in step with the chosen locker (« Racine du casier » first). Returns a function that gives
 * the destination chosen: `{locker, folder?}`, or null without targets.
 * @param {HTMLSelectElement} lockerSelect
 * @param {HTMLSelectElement} folderSelect
 * @param {ReturnType<typeof import('./decide.js').sanitizeTargets>} targets
 */
export function bindDestination(lockerSelect, folderSelect, targets) {
  const option = (value, text) => {
    const o = document.createElement('option');
    o.value = value;
    o.textContent = text;
    return o;
  };
  lockerSelect.replaceChildren(...targets.map((t) => option(t.locker, t.name)));
  const personal = targets.find((t) => t.personal) ?? targets[0];
  if (personal) lockerSelect.value = personal.locker;
  const folders = () => {
    const t = targets.find((x) => x.locker === lockerSelect.value);
    folderSelect.replaceChildren(
      option('', 'Racine du casier'),
      ...folderPaths(t?.folders ?? []).map((f) => option(f.folder, f.label)),
    );
    folderSelect.value = '';
  };
  lockerSelect.onchange = folders;
  folders();
  return () => {
    if (targets.length === 0 || !lockerSelect.value) return null;
    return folderSelect.value ? { locker: lockerSelect.value, folder: folderSelect.value } : { locker: lockerSelect.value };
  };
}
