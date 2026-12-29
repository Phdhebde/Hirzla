---
title: Postquantensicherer Passwort-Tresor, frei, offline
title_seo: Hirzla · Postquantensicherer Passwort-Tresor, frei, offline
description: "Hirzla, Open-Source-Passwort-Manager (AGPL-3.0) für Windows, macOS und Linux: hybrid postquantensicher verschlüsselt, offline oder selbst gehostet."
hide:
  - navigation
  - toc
  - path
---

<div class="hz-accueil" markdown>

# Hirzla, der postquantensichere Passwort-Tresor

<p class="hz-chapeau">Hirzla ist ein freier Passwort-Manager (AGPL-3.0) für Windows, macOS und
Linux. Er bewahrt Ihre Passwörter, TOTP-Codes, SSH-Schlüssel und Passkeys in einem
verschlüsselten Tresor auf Ihrem Rechner auf, mit hybrider klassischer und Post-Quanten-Kryptografie
(ML-KEM, ML-DSA). Er funktioniert eigenständig, ohne Konto und ohne Netzwerk, oder verbunden mit
einem Server `hirzlad`, den Ihre Organisation betreibt und der nichts lesen kann.</p>

[Hirzla 2.6.1 herunterladen](installer/index.md){ .md-button .md-button--primary }
[Hirzla kennenlernen](decouvrir/index.md){ .md-button }

</div>

![Persönliches Schließfach: Seitenleiste, Ordner und Geheimnisse in der Mitte, Detailansicht eines Passworts rechts](/assets/captures/liste-et-fiche-clair.webp){ .capture .clair width="1600" height="1000" }
![Persönliches Schließfach: Seitenleiste, Ordner und Geheimnisse in der Mitte, Detailansicht eines Passworts rechts](/assets/captures/liste-et-fiche-sombre.webp){ .capture .sombre width="1600" height="1000" }

## Hirzla in Kürze { #hirzla-en-bref }

Die aktuelle Version ist **2.6.1**, veröffentlicht am 29. Dezember 2026. Hirzla ist in Rust
geschrieben, Code und Spezifikationen sind öffentlich, und es sendet nichts ins Netzwerk, solange
Sie es nicht mit einem Server verbunden haben.

<div class="hz-cartes" markdown>

<div class="hz-carte" markdown>
### Verschlüsselt auf Ihrem Rechner { #chiffre-sur-votre-poste }
Der Kern `hirzla-core` ver- und entschlüsselt auf Ihrem Computer. Er ist der einzige Prozess,
der die Schlüssel hält.
</div>

<div class="hz-carte" markdown>
### Hybrid postquantensicher { #post-quantique-hybride }
Jede Schlüsselvereinbarung kombiniert ECDH P-384 und ML-KEM-1024, jede Signatur ECDSA P-384 und
ML-DSA-87. Beide müssen standhalten.
</div>

<div class="hz-carte" markdown>
### Self-Modus oder Server-Modus { #mode-self-ou-mode-serveur }
Ein lokaler Tresor, ohne Server und ohne Konto. Oder geteilte Schließfächer, Rollen und ein
Audit-Protokoll für ein Team.
</div>

<div class="hz-carte" markdown>
### Ein blinder Server { #un-serveur-aveugle }
Den Server `hirzlad` betreiben Sie selbst. Er speichert und verteilt verschlüsselte Blöcke, ohne
jemals einen Schlüssel zu besitzen, der sie öffnen könnte.
</div>

<div class="hz-carte" markdown>
### Offline zuerst { #hors-ligne-dabord }
Keine Telemetrie, kein CDN; die Suche nach neuen Versionen ist standardmäßig deaktiviert.
Hirzla lässt sich in einem isolierten Netzwerk installieren und nutzen.
</div>

<div class="hz-carte" markdown>
### Frei und überprüfbar { #libre-et-verifiable }
Lizenz AGPL-3.0, Prüfsummen `SHA256SUMS`, Build-Provenienz über Sigstore und ein vom Herausgeber
signiertes Manifest der ausführbaren Dateien.
</div>

</div>

## Wo Sie anfangen { #par-ou-commencer }

| Sie sind | Beginnen Sie mit | Danach |
| --- | --- | --- |
| **Anwender**: Sie möchten einen Tresor für sich | [Herunterladen und installieren](installer/index.md) | [Erste Schritte](utiliser/index.md), [Aus KeePass oder einer CSV-Datei importieren](utiliser/importer.md), [Browsererweiterung](installer/extension.md) |
| **Team**: Sie teilen Zugangsdaten | [Self-Modus und Server-Modus](decouvrir/modes.md) | [Einem Server beitreten](equipe/index.md), [Geteilte Schließfächer und Rollen](equipe/casiers-partages.md) |
| **Administrator**: Sie betreiben den Server | [Überblick und Voraussetzungen](administrer/index.md) | [`hirzlad` installieren und initialisieren](administrer/installer.md), [Sicherung und Wiederherstellung](administrer/sauvegarde.md) |
| **Sicherheit**: Sie bewerten das Produkt | [Wie Hirzla Ihre Geheimnisse schützt](securite/index.md) | [Kryptografie](securite/cryptographie.md), [Bedrohungsmodell und Grenzen](securite/modele-de-menace.md), [Einen Download überprüfen](securite/verifier.md) |
| **Mitwirkende**: Sie möchten den Code lesen oder ändern | [Mitwirken](contribuer/index.md) | [Aus den Quellen bauen](contribuer/compiler.md), [Architekturentscheidungen](contribuer/adr.md) |

Was jede Version genau enthält und was noch nicht verfügbar ist, steht unter
[Stand der Funktionen](decouvrir/fonctions.md).

## Transparenz { #transparence }

Hirzla ist nach den Empfehlungen der ANSSI (die französische Cybersicherheitsbehörde)
entwickelt. Es ist bis heute weder zertifiziert noch qualifiziert, und es hat noch kein Audit
durch Dritte stattgefunden. Die Apps für Android und iOS sind in Entwicklung und gehören nicht
zu den veröffentlichten Dateien.

Produktvorstellung: [hirzla.fr](https://hirzla.fr/de/). Code, Spezifikationen und
Architekturentscheidungen: [GitHub-Repository](https://github.com/Phdhebde/Hirzla). Kontakt:
`contact@hirzla.fr`.
