#!/usr/bin/env python3
"""Keeps the translated documentation sites (website/<lang>/) in step with the French one.

1. Writes website/<lang>/zensical.toml from website/zensical.toml: same theme, extensions and
   page order, translated navigation (i18n_nav.py) and site texts.
2. Gives every heading of a translated page the anchor of the matching French heading
   (`{ #french-anchor }`), matched by order, so that links and anchors are the same in every
   language. A page whose headings do not line up with the French page is an error.
3. Reports French pages missing from a language (exit 1).

Run from website/: python3 scripts/i18n_sync.py [--check]
Standard library only.
"""

from __future__ import annotations

import re
import sys
import tomllib
import unicodedata
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from i18n_nav import PAGES, SECTIONS  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
LANGS = ["en", "es", "it", "de"]
NAMES = {"fr": "Français", "en": "English", "es": "Español", "it": "Italiano", "de": "Deutsch"}

SITE = {
    "en": {
        "description": "Hirzla is a free, open source password manager for Windows, macOS and Linux, with hybrid post-quantum encryption. Works alone, offline, or with a self-hosted server that cannot read anything.",
        "author": "Hirzla project",
        "copyright": "Hirzla is free software under the AGPL-3.0-or-later licence. Designed following ANSSI recommendations; neither certified nor qualified to date. The French version of this documentation prevails.",
        "dark": "Switch to dark mode", "light": "Switch to light mode",
        "github": "Hirzla on GitHub", "site": "Hirzla website: hirzla.fr",
    },
    "es": {
        "description": "Hirzla es un gestor de contraseñas gratuito y de código abierto para Windows, macOS y Linux, con cifrado poscuántico híbrido. Funciona solo, sin conexión, o con un servidor autoalojado que no puede leer nada.",
        "author": "Proyecto Hirzla",
        "copyright": "Hirzla es software libre bajo licencia AGPL-3.0-or-later. Diseñado según las recomendaciones de la ANSSI; sin certificación ni cualificación hasta la fecha. La versión francesa de esta documentación es la que prevalece.",
        "dark": "Cambiar al tema oscuro", "light": "Cambiar al tema claro",
        "github": "Hirzla en GitHub", "site": "Sitio de Hirzla: hirzla.fr",
    },
    "it": {
        "description": "Hirzla è un gestore di password gratuito e open source per Windows, macOS e Linux, con cifratura ibrida post-quantistica. Funziona da solo, offline, o con un server self-hosted che non può leggere nulla.",
        "author": "Progetto Hirzla",
        "copyright": "Hirzla è software libero con licenza AGPL-3.0-or-later. Progettato secondo le raccomandazioni dell'ANSSI; né certificato né qualificato a oggi. Fa fede la versione francese di questa documentazione.",
        "dark": "Passa al tema scuro", "light": "Passa al tema chiaro",
        "github": "Hirzla su GitHub", "site": "Sito di Hirzla: hirzla.fr",
    },
    "de": {
        "description": "Hirzla ist ein kostenloser Open-Source-Passwort-Manager für Windows, macOS und Linux mit hybrider Post-Quanten-Verschlüsselung. Läuft allein, offline oder mit einem selbst gehosteten Server, der nichts lesen kann.",
        "author": "Projekt Hirzla",
        "copyright": "Hirzla ist freie Software unter der Lizenz AGPL-3.0-or-later. Entwickelt nach den Empfehlungen der ANSSI; bislang weder zertifiziert noch qualifiziert. Maßgeblich ist die französische Fassung dieser Dokumentation.",
        "dark": "Zum dunklen Design wechseln", "light": "Zum hellen Design wechseln",
        "github": "Hirzla auf GitHub", "site": "Website von Hirzla: hirzla.fr",
    },
}


def q(s: str) -> str:
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def french_nav() -> list[tuple[str | None, str]]:
    """(section or None, path) in navigation order."""
    nav = tomllib.loads((ROOT / "zensical.toml").read_text(encoding="utf-8"))["project"]["nav"]
    out: list[tuple[str | None, str]] = []
    for entry in nav:
        for label, value in entry.items():
            if isinstance(value, list):
                for sub in value:
                    for _, path in sub.items():
                        out.append((label, path))
            else:
                out.append((None, value))
    return out


def write_toml(lang: str) -> None:
    src = (ROOT / "zensical.toml").read_text(encoding="utf-8")
    t = SITE[lang]
    pages = french_nav()
    labels = PAGES[lang]
    if len(labels) != len(pages):
        sys.exit(f"i18n_nav.py: {lang} has {len(labels)} labels for {len(pages)} pages")
    lines = ["nav = ["]
    current = object()
    for (section, path), label in zip(pages, labels):
        if section != current:
            if current is not object() and isinstance(current, str):
                lines.append("  ] },")
            if section is not None:
                lines.append(f"  {{ {q(SECTIONS[section][lang])} = [")
            current = section
        indent = "    " if section else "  "
        lines.append(f"{indent}{{ {q(label)} = {q(path)} }},")
    if isinstance(current, str):
        lines.append("  ] },")
    lines.append("]")
    nav = "\n".join(lines)

    out = re.sub(r"(?ms)^nav = \[.*?^\]\n", nav + "\n", src, count=1)
    out = re.sub(r"(?m)^# .*\n(?=# |\n|\[project\])", "", out)  # drop the French header comments
    header = (f"# {NAMES[lang]} translation of the Hirzla documentation. GENERATED by scripts/i18n_sync.py\n"
              f"# from ../zensical.toml: edit the French file or i18n_nav.py, then run the script.\n"
              f"# Built in {lang}/site/ and copied to site/{lang}/ (the French site serves the stylesheet and fonts).\n\n")
    out = header + out.lstrip()
    rep = {
        r'(?m)^site_url = .*$': f'site_url = "https://docs.hirzla.fr/{lang}/"',
        r'(?m)^site_description = .*$': f"site_description = {q(t['description'])}",
        r'(?m)^site_author = .*$': f"site_author = {q(t['author'])}",
        r'(?m)^copyright = .*$': f"copyright = {q(t['copyright'])}",
        r'(?m)^edit_uri = .*$': f'edit_uri = "edit/dev/website/{lang}/docs/"',
        r'(?m)^extra_css = .*$': 'extra_css = ["../stylesheets/hirzla.css"]',
        r'(?m)^language = "fr"$': f'language = "{lang}"',
        r'(?m)^custom_dir = .*$': 'custom_dir = "../overrides"',
        r'(?m)^toggle\.name = "Passer au thème sombre"$': f"toggle.name = {q(t['dark'])}",
        r'(?m)^toggle\.name = "Passer au thème clair"$': f"toggle.name = {q(t['light'])}",
        r'(?m)^vitrine = .*$': f'vitrine = "https://hirzla.fr/{lang}/"',
        r'(?m)^name = "Hirzla sur GitHub"$': f"name = {q(t['github'])}",
        r'(?m)^name = "Site de Hirzla : hirzla.fr"$': f"name = {q(t['site'])}",
        r'(?m)^link = "https://hirzla.fr"$': f'link = "https://hirzla.fr/{lang}/"',
    }
    for pat, val in rep.items():
        out, n = re.subn(pat, val.replace("\\", "\\\\"), out)
        if n == 0:
            sys.exit(f"zensical.toml: pattern not found: {pat}")
    # Brand fonts come from the French site: no CDN, nothing else to change.
    (ROOT / lang / "zensical.toml").write_text(out, encoding="utf-8")


# --- anchors ---------------------------------------------------------------------------------

HEADING = re.compile(r"^(#{1,6})\s+(.*?)\s*$")
ATTR = re.compile(r"\s*\{\s*([^}]*)\}\s*$")


def headings(text: str) -> list[tuple[int, int, str]]:
    """(line index, level, text) of the Markdown headings outside fenced code and front matter."""
    out = []
    lines = text.split("\n")
    i = 0
    if lines and lines[0] == "---":
        i = lines.index("---", 1) + 1
    fence: str | None = None
    for n in range(i, len(lines)):
        line = lines[n]
        m = re.match(r"^\s*(`{3,}|~{3,})", line)
        if m:
            if fence is None:
                fence = m.group(1)[0] * 3
            elif line.strip().startswith(fence):
                fence = None
            continue
        if fence:
            continue
        h = HEADING.match(line)
        if h:
            out.append((n, len(h.group(1)), h.group(2)))
    return out


def plain(md: str) -> str:
    s = re.sub(r"!\[[^\]]*\]\([^)]*\)", "", md)
    s = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", s)
    s = re.sub(r"\+\+([^+]+)\+\+", r"\1", s)
    s = re.sub(r"[*_`]", "", s)
    s = re.sub(r"<[^>]+>", "", s)
    return s


def slugify(value: str) -> str:
    value = unicodedata.normalize("NFKD", value).encode("ascii", "ignore").decode("ascii")
    value = re.sub(r"[^\w\s-]", "", value).strip().lower()
    return re.sub(r"[-\s]+", "-", value)


def french_ids(text: str) -> list[str]:
    seen: set[str] = set()
    ids = []
    for _, _, t in headings(text):
        m = ATTR.search(t)
        explicit = m and re.search(r"#([\w-]+)", m.group(1))
        if explicit:
            ident = explicit.group(1)
        else:
            base = slugify(plain(ATTR.sub("", t)))
            ident, k = base, 1
            while ident in seen:
                ident, k = f"{base}_{k}", k + 1
        seen.add(ident)
        ids.append(ident)
    return ids


def anchor(lang: str, rel: Path, check: bool) -> list[str]:
    fr_text = (ROOT / "docs" / rel).read_text(encoding="utf-8")
    path = ROOT / lang / "docs" / rel
    text = path.read_text(encoding="utf-8")
    fr_h, tr_h = headings(fr_text), headings(text)
    if [h[1] for h in fr_h] != [h[1] for h in tr_h]:
        return [f"{lang}/{rel}: headings do not match the French page ({len(tr_h)} vs {len(fr_h)})"]
    ids = french_ids(fr_text)
    lines = text.split("\n")
    changed = False
    for (n, level, t), ident in zip(tr_h, ids):
        if level == 1:
            continue  # the page title needs no stable anchor
        m = ATTR.search(t)
        if m and re.search(r"#[\w-]+", m.group(1)):
            if f"#{ident}" not in m.group(1):
                return [f"{lang}/{rel}: heading «{t}» carries another anchor than #{ident}"]
            continue
        attrs = f"#{ident}" + (" " + m.group(1).strip() if m else "")
        lines[n] = f"{'#' * level} {ATTR.sub('', t)} {{ {attrs} }}"
        changed = True
    if changed:
        if check:
            return [f"{lang}/{rel}: anchors missing (run scripts/i18n_sync.py)"]
        path.write_text("\n".join(lines), encoding="utf-8")
    return []


def main() -> int:
    check = "--check" in sys.argv
    errors: list[str] = []
    fr_pages = sorted(p.relative_to(ROOT / "docs") for p in (ROOT / "docs").rglob("*.md"))
    for lang in LANGS:
        if not check:
            write_toml(lang)
        for rel in fr_pages:
            if not (ROOT / lang / "docs" / rel).exists():
                errors.append(f"{lang}/{rel}: missing translation")
                continue
            errors += anchor(lang, rel, check)
        for p in (ROOT / lang / "docs").rglob("*.md"):
            if not (ROOT / "docs" / p.relative_to(ROOT / lang / "docs")).exists():
                errors.append(f"{lang}/{p.relative_to(ROOT / lang / 'docs')}: no French page")
    for e in errors:
        print(e, file=sys.stderr)
    print(f"[i18n] {len(fr_pages)} French pages, {len(LANGS)} languages, {len(errors)} problem(s)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
