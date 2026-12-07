// The passkey mode's switch (ADR 0079 § 6), shared by the popup and the background script.
// The mode is on while the host permission is granted and both content scripts are
// registered. Every function here is idempotent: the popup and the background script may
// both run them for the same click.

import { api } from './actions.js';
import { CONTENT_SCRIPTS, ORIGINS, SCRIPT_IDS } from './passkey.js';

/** Whether both content scripts of the mode are registered. */
export async function scriptsRegistered() {
  const registered = await api.scripting.getRegisteredContentScripts({ ids: SCRIPT_IDS }).catch(() => []);
  return registered.length === SCRIPT_IDS.length;
}

/** Whether the permission of the mode is granted. */
export async function permissionGranted() {
  try {
    return await api.permissions.contains({ origins: ORIGINS });
  } catch {
    return false;
  }
}

/** Whether the mode is on: permission granted and scripts registered. */
export async function passkeyModeOn() {
  return (await permissionGranted()) && (await scriptsRegistered());
}

/** Registers both content scripts, unless they already are. */
export async function registerScripts() {
  if (await scriptsRegistered()) return;
  await api.scripting.unregisterContentScripts({ ids: SCRIPT_IDS }).catch(() => {});
  // Another caller may have registered them meanwhile: a duplicate id is not a failure.
  await api.scripting.registerContentScripts(CONTENT_SCRIPTS).catch(() => {});
}

/** Removes both content scripts. */
export async function unregisterScripts() {
  await api.scripting.unregisterContentScripts({ ids: SCRIPT_IDS }).catch(() => {});
}

/**
 * Puts the scripts into the https tabs already open, top frame only: a registered script
 * only reaches the pages loaded after its registration. Both scripts refuse to run twice
 * in the same page.
 */
export async function injectOpenTabs() {
  const tabs = await api.tabs.query({ url: ORIGINS }).catch(() => []);
  await Promise.all(
    tabs.map(async (tab) => {
      if (typeof tab.id !== 'number') return;
      const target = { tabId: tab.id, frameIds: [0] };
      try {
        await api.scripting.executeScript({ target, files: ['passkey-page.js'], world: 'MAIN' });
        await api.scripting.executeScript({ target, files: ['passkey-relay.js'] });
      } catch {
        // A tab the browser does not let extensions touch (store, error page): skipped.
      }
    }),
  );
}
