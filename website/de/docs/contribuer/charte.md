---
title: Erscheinungsbild und Vokabular
description: "Erscheinungsbild von Hirzla für Oberfläche und Dokumentation: Farben in Hexadezimal, Schriften, Logo, Tonfall, Siezen und verbindliches Vokabular."
---

# Erscheinungsbild und Vokabular

Diese Seite fasst zusammen, was beim Schreiben eines Oberflächentexts, einer
Dokumentationsseite oder eines Bildschirms von Hirzla zu beachten ist: Farben, Schriften, Logo,
Tonfall und Vokabular. Maßgeblich ist der Ordner
[`brand/`](https://github.com/Phdhebde/Hirzla/tree/main/brand) des Repositorys (`README.md`,
`tokens.css`, `tokens.json`; auf Französisch).

## Farben { #couleurs }

Die Farbnamen sind die französischen Namen aus `brand/`.

| Name | Hexadezimal | Verwendung |
| --- | --- | --- |
| Braise (Glut) | `#EF753C` | Einzige Akzentfarbe, weniger als 10 % einer Fläche: Logo, Zustände, Favoriten. Nie eine Schaltflächenfarbe. |
| Braise foncée (dunkle Glut) | `#B8501C` | Links und orangefarbener Text auf hellem Hintergrund. |
| Fonte (Gusseisen) | `#1B2023` | Dunkler Hintergrund; Text auf Braise. |
| Ardoise (Schiefer) | `#30373C` | Dunkle Flächen; Fließtext auf hellem Hintergrund. |
| Acier (Stahl) | `#5C6870` | Sekundärtext auf hellem Hintergrund. |
| Brume (Nebel) | `#A9B4BA` | Sekundärtext auf dunklem Hintergrund. |
| Trait (Linie) | `#DDE3E6` | Rahmen und Trennlinien. |
| Givre (Raureif) | `#F5F7F8` | Heller Hintergrund; Text auf dunklem Hintergrund. |
| Glacier (Gletscher) | `#8FB3C2` | Kryptografische Markierungen, Schemata. |

Zustandsfarben:

| Zustand | Text | Hintergrund | Form |
| --- | --- | --- | --- |
| Versiegelt | `#1F6245` | `#E3F1EA` | Quadrat |
| Entsperrt | `#8A3A12` | `#FDEBDD` | Kreis |
| Warnung | `#9B2520` | `#FBE4E2` | Dreieck |

Regeln:

- Text auf Braise ist immer in Fonte, nie in Weiß;
- orangefarbener Text auf hellem Hintergrund ist in Braise foncée, nicht in Braise;
- ein Zustand ist an seiner Form ebenso erkennbar wie an seiner Farbe;
- Auswahl und Hover sind in neutralem Grau, nie eingefärbt.

## Schriften { #typographies }

Die drei Schriftfamilien stehen unter der OFL und sind **eingebettet**: kein Laden von einem
CDN, weder in der Anwendung noch auf dieser Website.

| Familie | Verwendung |
| --- | --- |
| Space Grotesk | Die gesamte Oberfläche (Titel, Text, Schaltflächen), in Strichstärke 400 oder 500. Die Strichstärke 600 ist dem Schriftzug HIRZLA vorbehalten, mit einer Laufweite von +6 %. |
| JetBrains Mono | Jeder Wert, den man abschreibt: Geheimnisse, Fingerabdrücke, Pfade, Befehle. |
| Inter | Langer Text in Dokumenten und auf der Website. |

Keine Abschnittstitel in gesperrten Großbuchstaben: normale Schreibweise.

## Logo { #logo }

Das Symbol „die Schichten“: zwei sechseckige Ringe mit versetzten Öffnungen um einen Kern in
Braise, für die beiden Verschlüsselungsschichten, klassisch und postquantensicher, um das
Geheimnis.

| Datei (`brand/logo/`) | Verwendung |
| --- | --- |
| `hirzla-symbole-fond-sombre.svg` | Referenzversion, auf Fonte |
| `hirzla-symbole-fond-clair.svg` | Dokumente, helle Oberflächen |
| `hirzla-symbole-monochrome.svg` | Eine einzige Farbe, auf Braise |
| `hirzla-symbole-petit-fond-clair.svg`, `hirzla-symbole-petit-fond-sombre.svg` | Unter 24 px: ein einziger Ring, vergrößerter Kern (Symbol, Favicon) |

Regeln: Schutzzone von einem Viertel der Symbolhöhe; die Ringe nicht drehen und ihre Öffnungen
nicht ausrichten; weder Verlauf noch Schatten; Braise nur in der Mitte. Im Satz schreibt man
„Hirzla“, nicht „HIRZLA“.

Name, Logo und Erscheinungsbild werden durch die Lizenz der Software nicht eingeräumt: siehe
[Lizenz](../aide/licence.md#marque).

## Oberfläche { #interface }

- Flache Flächen: Abstand trennt, eine feine Linie nur zwischen Spalten.
- Pillenförmige Schaltflächen; nur eine Hauptaktion pro Bereich.
- Radien: 12 px für Karten, 20 px für Dialoge.

## Tonfall { #ton }

Sachlich, nüchtern, direkt, mit **Siezen** (im Französischen *vouvoiement*).

| So schreiben wir | So nicht |
| --- | --- |
| „Der Tresor ist gesperrt.“ (*Der Tresor ist gesperrt.*) | „Oups, votre coffre est fermé !“ (*Hoppla, Ihr Tresor ist zu!*) |
| „Accès refusé : votre rôle ne couvre pas ce casier. Demandez l'accès à son propriétaire.“ (*Zugriff verweigert: Ihre Rolle umfasst dieses Schließfach nicht. Bitten Sie seinen Eigentümer um Zugriff.*) | Eine vage Meldung oder eine, die einem Angreifer nützliche Einzelheiten verrät |
| „Conçu selon les recommandations de l'ANSSI. Ni certifié ni qualifié à ce jour.“ (*Nach den Empfehlungen der ANSSI, der französischen Cybersicherheitsbehörde, entwickelt. Bis heute weder zertifiziert noch qualifiziert.*) | „ANSSI-zertifiziert“, „qualifiziert“, „konform“ mit einem Regelwerk |
| Was das Produkt tatsächlich tut, mit seinen Grenzen | „Sicherheit auf militärischem Niveau“, „unverletzlich“, „unknackbar“ |

Eine Fehlermeldung sagt, was passiert ist und was zu tun ist, ohne je geheime Daten zu nennen.

## Verbindliches Vokabular { #vocabulaire-impose }

Diese Begriffe sind durch
[`docs/glossaire.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/glossaire.md) (auf Französisch)
festgelegt: Französisch in der Oberfläche und in der Dokumentation, Englisch im Code. Verwenden
Sie genau diese Namen. Die deutsche Spalte gibt den Begriff an, der in der deutschen
Übersetzung dieser Dokumentation verwendet wird.

| Französisch | Deutsch | Code | Vermeiden (Französisch) |
| --- | --- | --- | --- |
| coffre | Tresor | `Vault` | base, portefeuille |
| casier | Schließfach | `Locker` | collection, coffre partagé |
| dossier | Ordner | `Folder` | répertoire, groupe |
| secret | Geheimnis | `Secret` | entrée, élément |
| scellé / descellé | versiegelt / entsiegelt | `sealed` / `unsealed` | chiffré / déchiffré (für den Zustand eines Geheimnisses) |
| verrouillé / ouvert | gesperrt / entsperrt | `locked` / `unlocked` | déverrouillé (für den Zustand des Tresors) |
| bail | befristeter Zugriff | `Lease` | accès temporaire, jeton |
| noyau | Kern | `Core` | moteur, démon, service |
| appareil | Gerät | `Device` | terminal |
| membre | Mitglied | `Member` | utilisateur (in einem Schließfach) |
| empreinte | Fingerabdruck | `Fingerprint` | hash, condensat |
| kit de recouvrement | Wiederherstellungskit | `RecoveryKit` | clés de secours, codes de récupération |
| registre de transparence | Transparenzprotokoll | `KeyLog` | annuaire des clés |
| sceau | Siegel | `Seal` | coffre du serveur |
| clé d'éditeur | Herausgeberschlüssel | `PublisherKey` | certificat |

Man sagt „mode Self“ und „mode Serveur“ (auf Deutsch Self-Modus und Server-Modus), mit
Großbuchstaben. Der Server wird `hirzlad` geschrieben, als Code. Das Verb für die Handlung ist
„déverrouiller“ oder „ouvrir“ (entsperren), der Zustand ist „ouvert“ (entsperrt). Die
vollständige Liste mit der Bedeutung jedes Begriffs steht im [Glossar](../aide/glossaire.md).

## Auf dieser Website { #sur-ce-site }

Zusätzlich zum Vorstehenden folgen die Seiten dieser Website einigen Formregeln:

- eine Seite behandelt eine Aufgabe oder eine Frage und beginnt mit einem Satz, der sagt, wozu
  sie dient;
- die genauen Bezeichnungen der Oberfläche stehen in Fettschrift (**Nouveau secret**),
  Menüpfade werden „Réglages › Sécurité › Coffre“ geschrieben; die Übersetzungen zitieren die
  Bezeichnung, die die Anwendung in ihrer Sprache anzeigt: **Neues Geheimnis**, „Einstellungen ›
  Sicherheit › Tresor“;
- Befehle, Pfade und Fingerabdrücke stehen als `code`;
- kein Geviertstrich als Satzzeichen, kein dekoratives Emoji, kein Bild und keine Schrift, die
  von einer anderen Website geladen wird;
- was nicht in einer veröffentlichten Version enthalten ist, wird mit einem Kasten „Nächste
  Version“, „Noch nicht verfügbar“ oder „In Entwicklung“ gekennzeichnet.
