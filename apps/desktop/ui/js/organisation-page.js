// @ts-check
// The page of the organisation (ADR 0086) on the desktop: the shared panel (organisation.js),
// one part of it at a time.

import { api } from "./api.js";
import { announce, asApiError, byId, confirmDialog } from "./dom.js";
import { t, tp } from "./i18n.js";
import { OrganisationPanel } from "./organisation.js";
import { Sections } from "./sections.js";

/** The part of the panel each section shows. */
const PARTS = /** @type {Record<string, import("./organisation.js").OrgPart>} */ ({
  regles: "rules",
  casier: "locker",
  comptes: "accounts",
  politique: "policy",
});

export class OrganisationPage {
  /**
   * @param {{ onError: (e: import("./api.js").ApiError) => boolean, onChanged: () => Promise<void>, onJoin: () => void }} hooks
   */
  constructor(hooks) {
    this.sections = new Sections(byId("vue-organisation"), {
      onShow: (id) => {
        if (PARTS[id]) this.panel.show(PARTS[id]);
      },
    });
    this.panel = new OrganisationPanel(byId("organisation"), {
      api: api.organisation,
      confirm: confirmDialog,
      announce: (text) => announce(text, 6000),
      refusal: (e) => {
        const err = asApiError(e);
        return hooks.onError(err) ? null : err.message;
      },
      // They have their own section of the server page, with the other actions that take approvals.
      approvals: null,
      onOverview: () => this.render(),
      onChanged: hooks.onChanged,
    });
    byId("organisation-rejoindre").addEventListener("click", hooks.onJoin);
    this.render();
  }

  load() {
    return this.panel.load();
  }

  wipe() {
    this.panel.wipe();
    this.render();
  }

  /** The sections that exist now, and what they hold. */
  render() {
    const o = this.panel.overview;
    // A refusal is drawn by the panel, in the place of the rules.
    const drawn = !!o || byId("organisation").hasChildNodes();
    this.sections.allow(!drawn ? ["aucune"] : o?.owner ? ["regles", "casier", "comptes", "politique"] : o ? ["regles", "casier"] : ["regles"]);
    const m = this.panel.managed;
    this.sections.mark("casier", "", o?.locker && !o.locker.verified ? t("org.toVerify") : "", true);
    const rest = m?.accounts.filter((a) => !a.published).length ?? 0;
    this.sections.mark("comptes", m ? String(rest || m.accounts.length) : "", rest ? tp("org.unpublished", rest) : m ? t("org.accounts") : "", rest > 0);
    const p = m?.proposals[0];
    this.sections.mark("politique", p ? `${p.counted}/${p.required}` : "", p ? t("org.pending", { counted: p.counted, required: p.required }) : "");
  }
}
