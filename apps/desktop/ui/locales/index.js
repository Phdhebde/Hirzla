// The catalogs of the desktop interface, by language, for js/i18n.js (ADR 0096). Two groups,
// so that the screens of the server mode keep their own files (keys under `server.`);
// together they form one catalog per language.
import fr from "./app/fr.js";
import en from "./app/en.js";
import es from "./app/es.js";
import it from "./app/it.js";
import de from "./app/de.js";
import srvFr from "./serveur/fr.js";
import srvEn from "./serveur/en.js";
import srvEs from "./serveur/es.js";
import srvIt from "./serveur/it.js";
import srvDe from "./serveur/de.js";

export default {
  fr: { ...fr, ...srvFr },
  en: { ...en, ...srvEn },
  es: { ...es, ...srvEs },
  it: { ...it, ...srvIt },
  de: { ...de, ...srvDe },
};
