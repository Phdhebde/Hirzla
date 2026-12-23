#!/usr/bin/env python3
"""Post-build step of the Hirzla site (run after `zensical build`).

For French (site/) and each translation (site/<lang>/, built from website/<lang>/), writes from
the Markdown sources and the navigation of zensical.toml:
- llms.txt       index of the pages for language-model assistants (llmstxt.org);
- llms-full.txt  the whole documentation as one plain Markdown file;
adds FAQPage structured data (schema.org) to the FAQ page, built from its questions; points the
language selector of each page to the same page in the other languages; writes redirect pages
for the URLs of removed pages; fails if a page title is too long for search engines.

Standard library only. Exits with an error if a page of the navigation is missing.
"""

from __future__ import annotations

import json
import re
import sys
import tomllib
from html import unescape
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"
SITE = ROOT / "site"
FAQ = "aide/faq.md"

LANGS = ["fr", "en", "es", "it", "de"]
SCHEMA_LANG = {"fr": "fr-FR", "en": "en-GB", "es": "es-ES", "it": "it-IT", "de": "de-DE"}

SUMMARY = {
    "fr": """\
> Hirzla est un coffre-fort de mots de passe gratuit et open source (licence AGPL-3.0-or-later)
> pour Windows, macOS et Linux. Il chiffre les secrets sur le poste avec une cryptographie hybride
> classique et post-quantique (ECDH P-384 + ML-KEM-1024, ECDSA P-384 + ML-DSA-87). Il fonctionne
> seul, sans serveur ni compte (mode Self), ou relié à un serveur auto-hébergé `hirzlad` qui ne
> peut lire aucun secret (mode Serveur).

Faits à retenir :

- Dernière version publiée : {version} ({date}). Prix : gratuit, sans abonnement ni compte.
  Code : https://github.com/Phdhebde/Hirzla. Présentation : {vitrine}
- Téléchargement : https://github.com/Phdhebde/Hirzla/releases/latest
- Systèmes : Windows 10 et 11 (x64, MSI), macOS 11 et suivants (Apple Silicon seulement, .pkg ou
  Homebrew), Linux x86-64 (deb, rpm). Extension pour Firefox et les navigateurs Chromium (zip, hors
  boutiques). Serveur `hirzlad` sous Linux x86-64. Applications Android et iOS en développement,
  non publiées.
- Secrets : mots de passe, notes, codes TOTP, clés d'accès (passkeys), connexions SSH et RDP, clés
  SSH. Déverrouillage par mot de passe maître (Argon2id), Windows Hello, Touch ID ou clé FIDO2.
- Fonctionne hors ligne et en réseau isolé : aucune télémétrie, aucun appel réseau non configuré.
  La recherche de mise à jour de l'application de bureau est désactivée par défaut.
- Hirzla est conçu selon les recommandations de l'ANSSI. Il n'est ni certifié ni qualifié à ce
  jour, et n'a pas été audité par un tiers indépendant.
- Langues de l'interface : français, anglais, espagnol, italien et allemand (application de
  bureau, extension, ligne de commande) ; applications mobiles en français. Documentation en
  français (version de référence), anglais, espagnol, italien et allemand : {root}en/, {root}es/, {root}it/, {root}de/.
- Contact : contact@hirzla.fr. Failles : signalement privé GitHub (https://github.com/Phdhebde/Hirzla/security/advisories/new).
""",
    "en": """\
> Hirzla is a free, open source password vault (AGPL-3.0-or-later licence) for Windows, macOS
> and Linux. It encrypts secrets on the device with hybrid classical and post-quantum
> cryptography (ECDH P-384 + ML-KEM-1024, ECDSA P-384 + ML-DSA-87). It works on its own, with no
> server and no account (Self mode), or connected to a self-hosted `hirzlad` server that cannot
> read any secret (Server mode).

Key facts:

- Latest release: {version} ({date}). Price: free, no subscription, no account.
  Code: https://github.com/Phdhebde/Hirzla. Website: {vitrine}
- Download: https://github.com/Phdhebde/Hirzla/releases/latest
- Systems: Windows 10 and 11 (x64, MSI), macOS 11 and later (Apple Silicon only, .pkg or
  Homebrew), Linux x86-64 (deb, rpm). Extension for Firefox and Chromium browsers (zip, not in the
  stores). `hirzlad` server on Linux x86-64. Android and iOS apps in development, not published.
- Secrets: passwords, notes, TOTP codes, passkeys, SSH and RDP connections, SSH keys. Unlock with
  a master password (Argon2id), Windows Hello, Touch ID or a FIDO2 key.
- Works offline and on air-gapped networks: no telemetry, no unconfigured network call. The
  desktop application's update check is turned off by default.
- Hirzla is designed following the recommendations of ANSSI (the French national cybersecurity
  agency). It is neither certified nor qualified to date and has not been audited by an
  independent third party.
- Interface languages: French, English, Spanish, Italian and German (desktop application,
  extension, command line); mobile apps in French. Documentation in French (reference version),
  English, Spanish, Italian and German: {root}, {root}en/, {root}es/, {root}it/, {root}de/.
- Contact: contact@hirzla.fr. Vulnerabilities: private GitHub report (https://github.com/Phdhebde/Hirzla/security/advisories/new).
""",
    "es": """\
> Hirzla es una bóveda de contraseñas gratuita y de código abierto (licencia AGPL-3.0-or-later)
> para Windows, macOS y Linux. Cifra los secretos en el dispositivo con criptografía híbrida
> clásica y poscuántica (ECDH P-384 + ML-KEM-1024, ECDSA P-384 + ML-DSA-87). Funciona sola, sin
> servidor ni cuenta (modo Self), o conectada a un servidor autoalojado `hirzlad` que no puede
> leer ningún secreto (modo Servidor).

Datos clave:

- Última versión publicada: {version} ({date}). Precio: gratuito, sin suscripción ni cuenta.
  Código: https://github.com/Phdhebde/Hirzla. Sitio: {vitrine}
- Descarga: https://github.com/Phdhebde/Hirzla/releases/latest
- Sistemas: Windows 10 y 11 (x64, MSI), macOS 11 y posteriores (solo Apple Silicon, .pkg o
  Homebrew), Linux x86-64 (deb, rpm). Extensión para Firefox y navegadores Chromium (zip, fuera
  de las tiendas). Servidor `hirzlad` en Linux x86-64. Aplicaciones Android e iOS en desarrollo,
  no publicadas.
- Secretos: contraseñas, notas, códigos TOTP, llaves de acceso (passkeys), conexiones SSH y RDP,
  claves SSH. Desbloqueo con contraseña maestra (Argon2id), Windows Hello, Touch ID o llave FIDO2.
- Funciona sin conexión y en red aislada: sin telemetría, sin llamadas de red no configuradas.
  La búsqueda de actualizaciones de la aplicación de escritorio está desactivada por defecto.
- Hirzla está diseñado según las recomendaciones de la ANSSI (la agencia nacional de
  ciberseguridad de Francia). No tiene certificación ni cualificación hasta la fecha y no ha sido
  auditado por un tercero independiente.
- Idiomas de la interfaz: francés, inglés, español, italiano y alemán (aplicación de escritorio,
  extensión, línea de comandos); aplicaciones móviles en francés. Documentación en francés
  (versión de referencia), inglés, español, italiano y alemán: {root}, {root}en/, {root}es/, {root}it/, {root}de/.
- Contacto: contact@hirzla.fr. Vulnerabilidades: informe privado en GitHub (https://github.com/Phdhebde/Hirzla/security/advisories/new).
""",
    "it": """\
> Hirzla è una cassaforte per password gratuita e open source (licenza AGPL-3.0-or-later) per
> Windows, macOS e Linux. Cifra i segreti sul dispositivo con una crittografia ibrida classica e
> post-quantistica (ECDH P-384 + ML-KEM-1024, ECDSA P-384 + ML-DSA-87). Funziona da sola, senza
> server né account (modalità Self), o collegata a un server self-hosted `hirzlad` che non può
> leggere alcun segreto (modalità Server).

Fatti principali:

- Ultima versione pubblicata: {version} ({date}). Prezzo: gratuito, senza abbonamento né account.
  Codice: https://github.com/Phdhebde/Hirzla. Sito: {vitrine}
- Download: https://github.com/Phdhebde/Hirzla/releases/latest
- Sistemi: Windows 10 e 11 (x64, MSI), macOS 11 e successivi (solo Apple Silicon, .pkg o
  Homebrew), Linux x86-64 (deb, rpm). Estensione per Firefox e browser Chromium (zip, fuori dagli
  store). Server `hirzlad` su Linux x86-64. App Android e iOS in sviluppo, non pubblicate.
- Segreti: password, note, codici TOTP, passkey, connessioni SSH e RDP, chiavi SSH. Sblocco con
  password principale (Argon2id), Windows Hello, Touch ID o chiave FIDO2.
- Funziona offline e in rete isolata: nessuna telemetria, nessuna chiamata di rete non configurata.
  La ricerca degli aggiornamenti dell'applicazione desktop è disattivata per impostazione predefinita.
- Hirzla è progettato secondo le raccomandazioni dell'ANSSI (l'agenzia nazionale francese per la
  cybersicurezza). Non è né certificato né qualificato a oggi e non è stato sottoposto ad audit da
  una terza parte indipendente.
- Lingue dell'interfaccia: francese, inglese, spagnolo, italiano e tedesco (applicazione desktop,
  estensione, riga di comando); app mobili in francese. Documentazione in francese (versione di
  riferimento), inglese, spagnolo, italiano e tedesco: {root}, {root}en/, {root}es/, {root}it/, {root}de/.
- Contatto: contact@hirzla.fr. Vulnerabilità: segnalazione privata su GitHub (https://github.com/Phdhebde/Hirzla/security/advisories/new).
""",
    "de": """\
> Hirzla ist ein kostenloser Open-Source-Passwort-Tresor (Lizenz AGPL-3.0-or-later) für Windows,
> macOS und Linux. Er verschlüsselt Geheimnisse auf dem Gerät mit hybrider klassischer und
> Post-Quanten-Kryptografie (ECDH P-384 + ML-KEM-1024, ECDSA P-384 + ML-DSA-87). Er läuft allein,
> ohne Server und ohne Konto (Self-Modus), oder verbunden mit einem selbst gehosteten
> `hirzlad`-Server, der kein Geheimnis lesen kann (Server-Modus).

Wichtige Fakten:

- Neueste Version: {version} ({date}). Preis: kostenlos, ohne Abo und ohne Konto.
  Code: https://github.com/Phdhebde/Hirzla. Website: {vitrine}
- Download: https://github.com/Phdhebde/Hirzla/releases/latest
- Systeme: Windows 10 und 11 (x64, MSI), macOS 11 und neuer (nur Apple Silicon, .pkg oder
  Homebrew), Linux x86-64 (deb, rpm). Erweiterung für Firefox und Chromium-Browser (zip, nicht in
  den Stores). Server `hirzlad` unter Linux x86-64. Android- und iOS-Apps in Entwicklung, nicht
  veröffentlicht.
- Geheimnisse: Passwörter, Notizen, TOTP-Codes, Passkeys, SSH- und RDP-Verbindungen,
  SSH-Schlüssel. Entsperren mit Master-Passwort (Argon2id), Windows Hello, Touch ID oder
  FIDO2-Schlüssel.
- Funktioniert offline und im isolierten Netzwerk: keine Telemetrie, keine nicht konfigurierten
  Netzwerkaufrufe. Die Updatesuche der Desktop-Anwendung ist standardmäßig deaktiviert.
- Hirzla wurde nach den Empfehlungen der ANSSI (der französischen Cybersicherheitsbehörde)
  entwickelt. Er ist bislang weder zertifiziert noch qualifiziert und wurde nicht von einem
  unabhängigen Dritten auditiert.
- Sprachen der Oberfläche: Französisch, Englisch, Spanisch, Italienisch und Deutsch
  (Desktop-Anwendung, Erweiterung, Befehlszeile); mobile Apps auf Französisch. Dokumentation auf
  Französisch (maßgebliche Fassung), Englisch, Spanisch, Italienisch und Deutsch: {root}, {root}en/, {root}es/, {root}it/, {root}de/.
- Kontakt: contact@hirzla.fr. Sicherheitslücken: private Meldung über GitHub (https://github.com/Phdhebde/Hirzla/security/advisories/new).
""",
}

TEXTS = {
    "fr": {"home": "Accueil", "full": "documentation complète", "source": "Source", "optional": "Optionnel",
           "full_link": "Documentation complète en un fichier", "full_desc": "toutes les pages, en Markdown",
           "specs": "Spécifications techniques", "specs_desc": "architecture, cryptographie, format du coffre, protocole, décisions (ADR), en français",
           "others": "Autres langues"},
    "en": {"home": "Home", "full": "full documentation", "source": "Source", "optional": "Optional",
           "full_link": "Full documentation in one file", "full_desc": "every page, in Markdown",
           "specs": "Technical specifications", "specs_desc": "architecture, cryptography, vault format, protocol, decisions (ADR), in French",
           "others": "Other languages"},
    "es": {"home": "Inicio", "full": "documentación completa", "source": "Fuente", "optional": "Opcional",
           "full_link": "Documentación completa en un archivo", "full_desc": "todas las páginas, en Markdown",
           "specs": "Especificaciones técnicas", "specs_desc": "arquitectura, criptografía, formato de la bóveda, protocolo, decisiones (ADR), en francés",
           "others": "Otros idiomas"},
    "it": {"home": "Home", "full": "documentazione completa", "source": "Fonte", "optional": "Facoltativo",
           "full_link": "Documentazione completa in un file", "full_desc": "tutte le pagine, in Markdown",
           "specs": "Specifiche tecniche", "specs_desc": "architettura, crittografia, formato della cassaforte, protocollo, decisioni (ADR), in francese",
           "others": "Altre lingue"},
    "de": {"home": "Startseite", "full": "vollständige Dokumentation", "source": "Quelle", "optional": "Optional",
           "full_link": "Vollständige Dokumentation in einer Datei", "full_desc": "alle Seiten, in Markdown",
           "specs": "Technische Spezifikationen", "specs_desc": "Architektur, Kryptografie, Tresorformat, Protokoll, Entscheidungen (ADR), auf Französisch",
           "others": "Weitere Sprachen"},
}
NAMES = {"fr": "Français", "en": "English", "es": "Español", "it": "Italiano", "de": "Deutsch"}

# Pages of the former English summary (until December 2026), redirected to their translation.
OLD_EN = {
    "overview": "decouvrir/", "install": "installer/", "security": "securite/",
    "cryptography": "securite/cryptographie/", "verify": "securite/verifier/",
    "server": "administrer/", "faq": "aide/faq/",
}

# Pages removed when the documentation was rewritten (December 2026), redirected in every language.
OLD_PAGES = {
    "administrer/exploitation": "administrer/", "decouvrir/fonctionnement": "securite/",
    "decouvrir/post-quantique": "guides/post-quantique/", "utiliser/ligne-de-commande": "cli/",
    "utiliser/partager": "equipe/casiers-partages/", "utiliser/rejoindre-un-serveur": "equipe/",
}

# Search engines cut longer titles, and Bing reports them as an error. Same limit as hirzla.fr.
TITLE_MAX = 60


def front_matter(text: str) -> tuple[dict[str, str], str]:
    """Splits a page into its (flat) front matter and its body."""
    meta: dict[str, str] = {}
    if text.startswith("---\n"):
        head, _, body = text[4:].partition("\n---\n")
        for line in head.splitlines():
            key, sep, value = line.partition(":")
            if sep and not line.startswith((" ", "-")):
                value = value.strip()
                if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
                    value = value[1:-1].replace('\\"', '"')
                meta[key.strip()] = value
        return meta, body.lstrip("\n")
    return meta, text


def pages(nav: list, section: str = "") -> list[tuple[str, str, str]]:
    """Flattens the navigation into (section, title, path)."""
    out = []
    for item in nav:
        for title, target in item.items():
            if isinstance(target, list):
                out.extend(pages(target, title))
            else:
                out.append((section, title, target))
    return out


def url(base: str, path: str) -> str:
    path = re.sub(r"(^|/)index\.md$", r"\1", path)
    return base + re.sub(r"\.md$", "/", path)


def plain(body: str) -> str:
    """Markdown of a page without the HTML wrappers, images and attribute lists."""
    body = re.sub(r"^!\[[^\]]*\]\([^)]*\)(\{[^}]*\})?\n", "", body, flags=re.M)
    body = re.sub(r"<p>\s*<img\s[^>]*>\s*</p>\n?|<img\s[^>]*>", "", body)
    body = re.sub(r"^</?(div|p)[^>]*>\n?", "", body, flags=re.M)
    body = re.sub(r"</p>$", "", body, flags=re.M)
    body = re.sub(r"\{ ?[.#][^}]*\}", "", body)
    return re.sub(r"\n{3,}", "\n\n", body).strip() + "\n"


def faq_entries(body: str) -> list[dict]:
    """Questions (level-3 headings ending with « ? ») and their answers as plain text."""
    entries = []
    for block in re.split(r"^### ", body, flags=re.M)[1:]:
        question, _, answer = block.partition("\n")
        question = re.sub(r"\s*\{[^}]*\}\s*$", "", question)
        answer = re.split(r"^## ", answer, flags=re.M)[0]
        if not question.strip().endswith("?"):
            continue
        answer = re.sub(r"\[([^\]]+)\]\([^)]*\)", r"\1", answer)
        answer = re.sub(r"[`*]", "", answer)
        entries.append(
            {
                "@type": "Question",
                "name": question.strip(),
                "acceptedAnswer": {"@type": "Answer", "text": " ".join(answer.split())},
            }
        )
    return entries


def build_language(lang: str) -> int:
    """llms.txt, llms-full.txt and FAQPage of one language; returns the number of FAQ entries."""
    project = ROOT if lang == "fr" else ROOT / lang
    docs = project / "docs"
    out = SITE if lang == "fr" else SITE / lang
    config = tomllib.loads((project / "zensical.toml").read_text(encoding="utf-8"))["project"]
    base = config["site_url"]
    root = tomllib.loads((ROOT / "zensical.toml").read_text(encoding="utf-8"))["project"]["site_url"]
    extra = config.get("extra", {})
    t = TEXTS[lang]
    summary = SUMMARY[lang].format(
        version=extra.get("version", "?"), date=extra.get("date_version", "?"),
        vitrine=extra.get("vitrine", ""), root=root,
    )
    index = [f"# {config['site_name']}\n", summary]
    full = [f"# {config['site_name']} : {t['full']}\n" if lang == "fr" else f"# {config['site_name']}: {t['full']}\n", summary]
    current = None
    for section, title, path in pages(config["nav"]):
        source = docs / path
        if not source.is_file():
            raise SystemExit(f"{lang}: page of the navigation not found: {path}")
        meta, body = front_matter(source.read_text(encoding="utf-8"))
        if section != current:
            index.append(f"\n## {section or t['home']}\n")
            current = section
        index.append(f"- [{title}]({url(base, path)}): {meta.get('description', '')}")
        sep = " : " if lang == "fr" else ": "
        full.append(f"\n---\n\n{t['source']}{sep}{url(base, path)}\n\n{plain(body)}")

    index.append(f"\n## {t['others']}\n")
    for other in LANGS:
        if other != lang:
            index.append(f"- [{NAMES[other]}]({root}{'' if other == 'fr' else other + '/'}llms.txt)")
    index.append(f"\n## {t['optional']}\n")
    index.append(f"- [{t['full_link']}]({base}llms-full.txt): {t['full_desc']}")
    index.append(f"- [{t['specs']}](https://github.com/Phdhebde/Hirzla/tree/main/docs): {t['specs_desc']}")
    (out / "llms.txt").write_text("\n".join(index) + "\n", encoding="utf-8")
    (out / "llms-full.txt").write_text("\n".join(full), encoding="utf-8")

    # FAQPage structured data, from the questions of the FAQ page.
    _, body = front_matter((docs / FAQ).read_text(encoding="utf-8"))
    entries = faq_entries(body)
    html_path = out / FAQ.replace(".md", "") / "index.html"
    html = html_path.read_text(encoding="utf-8")
    if not entries or "</head>" not in html:
        raise SystemExit(f"{lang}: FAQ page: no question found, or unexpected HTML")
    data = {"@context": "https://schema.org", "@type": "FAQPage", "inLanguage": SCHEMA_LANG[lang], "mainEntity": entries}
    script = '<script type="application/ld+json">' + json.dumps(data, ensure_ascii=False).replace("</", "<\\/") + "</script>"
    html_path.write_text(html.replace("</head>", script + "</head>", 1), encoding="utf-8")
    return len(entries)


SELECT = re.compile(r'href="/(?:(en|es|it|de)/)?" hreflang="(fr|en|es|it|de)" class="md-select__link"')


def language_links() -> int:
    """Points the language selector of every page to the same page in the other language."""
    count = 0
    for lang in LANGS:
        out = SITE if lang == "fr" else SITE / lang
        for f in out.rglob("index.html"):
            rel = f.parent.relative_to(out).as_posix()
            if lang == "fr" and rel.split("/")[0] in LANGS:
                continue
            path = "" if rel == "." else rel + "/"
            html = f.read_text(encoding="utf-8")
            new = SELECT.sub(
                lambda m: f'href="/{"" if m.group(2) == "fr" else m.group(2) + "/"}{path}" hreflang="{m.group(2)}" lang="{m.group(2)}" class="md-select__link"',
                html,
            )
            if new != html:
                f.write_text(new, encoding="utf-8")
                count += 1
    return count


def redirect_pages() -> None:
    """Redirect pages for the URLs of removed pages (GitHub Pages has no server-side redirect)."""
    moves = [("en", old, new) for old, new in OLD_EN.items()]
    moves += [(lang, old, new) for lang in LANGS for old, new in OLD_PAGES.items()]
    for lang, old, new in moves:
        path = "" if lang == "fr" else f"{lang}/"
        target = f"https://docs.hirzla.fr/{path}{new}"
        page = SITE / path / old / "index.html"
        if page.exists():
            raise SystemExit(f"{path}{old}/ exists: remove it from the redirections")
        if not (SITE / path / new / "index.html").is_file():
            raise SystemExit(f"{path}{old}/ redirects to a missing page: {path}{new}")
        page.parent.mkdir(parents=True, exist_ok=True)
        page.write_text(
            f'<!doctype html><html lang="{lang}"><head><meta charset="utf-8"><title>Hirzla</title>'
            f'<link rel="canonical" href="{target}"><meta name="robots" content="noindex">'
            f'<meta http-equiv="refresh" content="0; url={target}"></head>'
            f'<body><p><a href="{target}">{target}</a></p></body></html>\n',
            encoding="utf-8",
        )


def check_titles() -> None:
    """Fails if the <title> of a page is longer than TITLE_MAX characters."""
    long = []
    for f in sorted(SITE.rglob("*.html")):
        m = re.search(r"<title>(.*?)</title>", f.read_text(encoding="utf-8"), re.S)
        title = unescape(m.group(1)).strip() if m else ""
        if len(title) > TITLE_MAX:
            long.append(f"{f.relative_to(SITE)}: title of {len(title)} characters (max {TITLE_MAX}): {title}")
    if long:
        raise SystemExit("\n".join(long))


def main() -> int:
    if not SITE.is_dir():
        print("site/ is missing: run `zensical build` first", file=sys.stderr)
        return 1
    for lang in LANGS[1:]:
        if not (SITE / lang / "index.html").is_file():
            print(f"site/{lang}/ is missing: build website/{lang} and copy it to site/{lang}", file=sys.stderr)
            return 1
    faq = {lang: build_language(lang) for lang in LANGS}
    switched = language_links()
    redirect_pages()
    check_titles()
    print(f"llms.txt and llms-full.txt in {len(LANGS)} languages, FAQPage {faq}, language selector on {switched} pages")
    return 0


if __name__ == "__main__":
    sys.exit(main())
