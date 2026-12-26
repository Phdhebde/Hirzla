---
title: Hirzla im Überblick
description: "Hirzla, Open-Source-Passwort-Manager und postquantensicherer Passwort-Tresor: was er tut, für wen er gedacht ist, was ihn auszeichnet, was er nicht ist."
---

# Hirzla im Überblick

Hirzla ist ein freier und kostenloser **Passwort-Tresor** (Lizenz AGPL-3.0) für Windows, macOS
und Linux. Er bewahrt Ihre Geheimnisse in einer verschlüsselten Datei auf Ihrem Rechner auf, mit
hybrider klassischer und Post-Quanten-Kryptografie, und funktioniert ohne Konto und ohne
Netzwerk. Verbunden mit einem Server `hirzlad`, den Ihre Organisation betreibt, synchronisiert und
teilt er Schließfächer, ohne dass der Server auch nur ein einziges Geheimnis lesen kann.

Aktuelle Version: **2.4.0** (23. Dezember 2026). Produktvorstellung und Kontakt:
[hirzla.fr](https://hirzla.fr/de/).

![Startseite von Hirzla bei entsperrtem Tresor: Anzahl der Geheimnisse, Karten „Erste Schritte“ und Navigation nach Schließfächern und Ordnern](/assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Startseite von Hirzla bei entsperrtem Tresor: Anzahl der Geheimnisse, Karten „Erste Schritte“ und Navigation nach Schließfächern und Ordnern](/assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Was Hirzla aufbewahrt { #ce-que-hirzla-range }

| Art des Geheimnisses | Beispiele |
| --- | --- |
| Passwort | Benutzername, Passwort, Webadressen, zugeordneter TOTP-Code, Schlagwörter, Notizen |
| TOTP-Code | Zwei-Faktor-Authentifizierung (RFC 6238), eingegeben über `otpauth://` oder Base32-Schlüssel |
| Notiz | Versiegelter Text |
| SSH-Verbindung, RDP-Verbindung | Host, Port, Benutzername, Domäne, Sprunghost, Host-Fingerabdruck |
| SSH-Schlüssel | Privater OpenSSH-Schlüssel, vom Kern nie herausgegeben; öffentlicher Schlüssel kopierbar |
| Passkey | Von der Browsererweiterung erstellt und verwendet; der private Schlüssel verlässt den Kern nicht |

Die Geheimnisse werden in **Schließfächern** (Einheit der Verschlüsselung und der Freigabe) und
darin in **Ordnern** abgelegt. Favoriten, Suche, Versionsverlauf und Papierkorb gibt es seit 1.0.

## Was Hirzla für Sie tut { #ce-que-hirzla-fait-pour-vous }

- Er **generiert** Passwörter, Passphrasen, PIN-Codes und Werte nach einem Muster, jeweils mit
  Angabe der Entropie.
- Er **füllt** Ihre Zugangsdaten in Firefox und Chromium-Browsern aus, auf Anforderung und nur
  auf der exakt gespeicherten `https`-Website.
- Er **tippt** einen Benutzernamen oder ein Passwort in eine andere Anwendung (Windows,
  Linux X11).
- Er **importiert** aus KeePass (KDBX 3.1 und 4) und aus einer CSV-Datei (KeePass, KeePassXC,
  Bitwarden, Firefox, Chrome, Tabellenkalkulationen).
- Er **lässt sich entsperren** mit dem Master-Passwort, Windows Hello, Touch ID oder einem
  FIDO2-Sicherheitsschlüssel, und mit einem **Wiederherstellungskit**, falls das Master-Passwort
  verloren ist.
- Er **teilt** Schließfächer im Team, mit sechs Rollen, Zustimmungen mehrerer Personen und einem
  Audit-Protokoll, im Server-Modus.

Die Einzelheiten, Version für Version, stehen unter [Stand der Funktionen](fonctions.md).

## Was ihn auszeichnet { #ce-qui-le-distingue }

| Entscheidung | Was das für Sie bedeutet |
| --- | --- |
| Verschlüsselung auf dem Rechner | Ihre Geheimnisse werden auf Ihrem Computer versiegelt, bevor sie gespeichert oder gesendet werden |
| Hybrid postquantensicher | ECDH P-384 + ML-KEM-1024 und ECDSA P-384 + ML-DSA-87: Ein Angreifer muss den klassischen **und** den Post-Quanten-Algorithmus brechen |
| Blinder Server | Der Server empfängt und speichert kein Geheimnis im Klartext und keinen Schlüssel, der eines entsiegeln könnte |
| Rollen durch Schlüssel | Ein Recht haben heißt, einen Schlüssel besitzen. Der Administrator des Servers kann sich keinen Zugang verschaffen |
| Isolierter Kern | Die Schlüssel leben nur im Prozess `hirzla-core`. Die Anwendung, die Kommandozeile und die Erweiterung erhalten nur das angeforderte Geheimnis |
| Offline zuerst | Keine Telemetrie und keine Suche nach neuen Versionen ohne Ihre Zustimmung (standardmäßig deaktiviert). Ein Serverausfall hindert niemanden daran, seinen Tresor zu lesen |
| Freie Software | Code, Tresorformat, Protokoll und Bedrohungsmodell sind öffentlich |

Einzelheiten: [Wie Hirzla Ihre Geheimnisse schützt](../securite/index.md) und
[Post-Quanten-Kryptografie](../securite/cryptographie.md).

## Was Hirzla nicht ist { #ce-que-hirzla-nest-pas }

- **Kein Onlinedienst.** Es gibt weder ein Hirzla-Konto noch eine Hirzla-Cloud. Im Server-Modus
  gehört der Server Ihnen.
- **Keine veröffentlichte Mobil-App.** Die Apps für Android und iOS sind in Entwicklung und nicht
  Teil der veröffentlichten Dateien (siehe [Hirzla auf dem Smartphone](../installer/telephones.md)).
- **Kein zertifiziertes Produkt.** Hirzla ist nach den Empfehlungen der ANSSI (die französische
  Cybersicherheitsbehörde) entwickelt. Es ist bis heute weder zertifiziert noch qualifiziert,
  und es hat kein Audit durch Dritte stattgefunden.
- **Kein Schutz vor einem kompromittierten Rechner.** Schadsoftware, die Ihre Sitzung
  kontrolliert, während der Tresor entsperrt ist, kann lesen, was Sie lesen. Siehe
  [Bedrohungsmodell und Grenzen](../securite/modele-de-menace.md).

## Weiterführend { #aller-plus-loin }

- [Self-Modus und Server-Modus](modes.md)
- [Unterstützte Systeme](plateformes.md)
- [Hirzla herunterladen](../installer/index.md)
