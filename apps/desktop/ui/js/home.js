// @ts-check
// The steps that make a new vault safe and useful: the recovery kit, in the sidebar until it is
// made, then « Bien démarrer », until it is done or hidden. Built from the states the core already gives; nothing secret
// is read here.

import { api } from "./api.js";
import { t } from "./i18n.js";

/** Hardware methods that open the vault without the master password (ADR 0075). */
const QUICK_METHODS = ["hello", "touchid", "fido2"];

/**
 * @typedef {object} StepHooks
 * @property {() => void} openKit  Shows the recovery kit page.
 * @property {(section: string) => void} openSettings  Shows a section of the settings (heading id).
 * @property {() => void} openServer  Shows the server view.
 */

/**
 * @typedef {object} Step
 * @property {string} id
 * @property {string} icon
 * @property {string} title
 * @property {string} text
 * @property {string} action  What the step does, in a few words.
 * @property {() => void} go
 */

/**
 * The steps left, from what the core says.
 * @param {import("./api.js").Entry[]} live  Secrets of the vault, the trash left out.
 * @param {StepHooks} hooks
 * @returns {Promise<Step[]>}
 */
export async function stepsLeft(live, hooks) {
  const [kit, methods, server] = await Promise.all([api.recoveryStatus(), api.unlockMethods(), api.serverStatus()]);
  /** @type {Step[]} */
  const steps = [];
  if (!kit) {
    steps.push({
      id: "kit",
      icon: "secret",
      title: t("common.recoveryKit"),
      text: t("home.stepKitText"),
      action: t("home.stepKitAction"),
      go: () => hooks.openKit(),
    });
  }
  const quick = methods.methods.some((m) => QUICK_METHODS.includes(m.kind));
  if (!quick && methods.enrollable.some((k) => QUICK_METHODS.includes(k))) {
    steps.push({
      id: "rapide",
      icon: "verrou",
      title: t("home.stepQuick"),
      text: t("home.stepQuickText"),
      action: t("home.stepQuickAction"),
      go: () => hooks.openSettings("reglages-methodes"),
    });
  }
  if (live.length === 0) {
    steps.push({
      id: "secrets",
      icon: "fichier",
      title: t("home.stepSecrets"),
      text: t("home.stepSecretsText"),
      action: t("common.import"),
      go: () => hooks.openSettings("reglages-import"),
    });
  }
  if (!server.joined) {
    steps.push({
      id: "serveur",
      icon: "membres",
      title: t("home.stepServer"),
      text: t("home.stepServerText"),
      action: t("home.stepServerAction"),
      go: () => hooks.openServer(),
    });
  }
  return steps;
}
