---
title: TOTP-Codes und Passkeys einfach erklärt
h1: "TOTP-Codes und Passkeys: Wie funktionieren sie und wo bewahrt man sie auf?"
description: "TOTP-Codes (RFC 6238), WebAuthn-Passkeys, Phishing-Resistenz und die Debatte, ob TOTP in den Passwort-Manager gehört."
answer: Ein TOTP-Code ist ein 6- oder 8-stelliger Code, der alle 30 Sekunden aus einem mit der Website geteilten Geheimnis berechnet wird; ein Passkey ist ein an die Website gebundenes Schlüsselpaar, das eine Challenge signiert, ohne je etwas Wiederverwendbares preiszugeben. Beide stärken ein Konto, aber nur der Passkey ist wirklich phishing-resistent.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 8
translationOf: totp-et-passkeys
productLinks:
  - href: /de/open-source-passwort-manager/
    label: Hirzla, freier Passwort-Manager
  - href: /de/sicherheit/
    label: Der isolierte Kern und das Sicherheitsmodell von Hirzla
  - href: /de/post-quanten/
    label: Was die Post-Quanten-Verschlüsselung von Hirzla abdeckt
related:
  - de/nach-einem-passwort-leak
  - de/quantencomputer-und-passwoerter
  - de/anssi-cnil-empfehlungen
sources:
  - label: RFC 6238, TOTP - Time-Based One-Time Password Algorithm (Mai 2011)
    href: https://www.rfc-editor.org/rfc/rfc6238
  - label: W3C, Web Authentication Level 3
    href: https://www.w3.org/TR/webauthn-3/
  - label: FIDO Alliance, Passkeys
    href: https://fidoalliance.org/passkeys/
  - label: ANSSI, Empfehlungen zur Multi-Faktor-Authentifizierung und zu Passwörtern (ANSSI-PG-078, 2021, auf Französisch)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
  - label: ADR 0010, von Dritten vorgegebene kryptografische Mechanismen (auf Französisch)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md
  - label: ADR 0078, TOTP-Codes (auf Französisch)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md
  - label: ADR 0079, Passkeys (auf Französisch)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0079-cles-d-acces-passkeys.md
---

Ein Passwort allein reicht für wichtige Konten nicht mehr aus. Websites bieten zwei gängige Verstärkungen an: den **TOTP-Code**, jene sechs Ziffern, die sich alle 30 Sekunden ändern, und den **Passkey**, der das Passwort durch eine Signatur ersetzt. Dieser Ratgeber erklärt, wie beide funktionieren, wovor sie wirklich schützen und wo man sie aufbewahrt.

## Was ist ein TOTP-Code?

Ein TOTP-Code ist ein Einmalpasswort, das aus der Uhrzeit und einem Geheimnis berechnet wird, das Sie mit der Website teilen. Der Mechanismus ist in [RFC 6238](https://www.rfc-editor.org/rfc/rfc6238) beschrieben, veröffentlicht 2011.

Das Prinzip:

1. Beim Aktivieren gibt Ihnen die Website ein **Geheimnis**, als QR-Code oder als Base32-Schlüssel (eine Folge von Buchstaben und Ziffern). Die Website behält eine Kopie.
2. Ihre App berechnet aus diesem Geheimnis und der aktuellen Uhrzeit, standardmäßig in Zeitabschnitte von 30 Sekunden eingeteilt, einen Code (HMAC-Funktion, dann Kürzung auf 6 bis 8 Ziffern).
3. Die Website führt dieselbe Berechnung durch und vergleicht. In der Regel akzeptiert sie auch den vorherigen und den nächsten Zeitabschnitt, um eine leichte Abweichung der Uhr zu tolerieren.

Der Code wird nur einmal übertragen und läuft schnell ab: Ein gestohlenes Passwort reicht nicht mehr, um sich anzumelden. Das ist ein deutlicher Fortschritt gegenüber dem Passwort allein und gegenüber dem per SMS empfangenen Code, den die ANSSI (die französische Cybersicherheitsbehörde) nicht als Weg zum Empfang eines Authentifizierungsfaktors zu verwenden empfiehlt (Empfehlung R8 ihres [Leitfadens zur Authentifizierung](https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf), auf Französisch).

## Schützt TOTP vor Phishing?

Nein, nicht vollständig. Der TOTP-Code weiß nicht, auf welcher Website Sie ihn eintippen. Imitiert eine gefälschte Seite Ihre Bank, geben Sie dort Ihr Passwort und Ihren Code ein, und der Angreifer spielt beides sofort auf der echten Website ein, innerhalb des 30-Sekunden-Fensters. Solche Echtzeitangriffe gibt es, und es gibt fertige Werkzeuge dafür.

TOTP bleibt sehr nützlich gegen die häufigsten Angriffe: Passwörter aus einem Leak, wiederverwendete oder erratene Passwörter. Es ersetzt nicht die Wachsamkeit gegenüber einem Link aus einer Nachricht.

## Was ist ein Passkey?

Ein Passkey ist ein kryptografisches Schlüsselpaar, das für eine bestimmte Website erzeugt wird: Der private Schlüssel bleibt bei Ihnen, die Website behält nur den öffentlichen Schlüssel. Er beruht auf den Standards FIDO2 und WebAuthn ([W3C, Web Authentication Level 3](https://www.w3.org/TR/webauthn-3/)).

Bei der Anmeldung schickt die Website eine zufällige Challenge, und Ihr Authenticator signiert sie mit dem privaten Schlüssel. Es gibt **kein geteiltes Geheimnis**: Ein Leak der Datenbank der Website liefert nur öffentliche Schlüssel, mit denen man sich nicht anmelden kann.

Vor allem ist der Schlüssel **an die Website gebunden**. Der Browser übermittelt die tatsächliche Herkunft der Seite, und der Authenticator verweigert die Signatur für eine andere Domain als die, für die der Schlüssel erzeugt wurde. Eine gefälschte Seite auf einer ähnlichen Domain bekommt nichts. Das macht Passkeys phishing-resistent, was TOTP nicht ist.

Die [FIDO Alliance unterscheidet zwei Familien](https://fidoalliance.org/passkeys/):

| Typ | Wo der private Schlüssel liegt | Vorteil | Einschränkung |
| --- | --- | --- | --- |
| Gerätegebundener Passkey | Ein Hardware-Sicherheitsschlüssel (USB, NFC) oder ein eigener Chip | Höchste Sicherheit: Der Schlüssel kann nicht kopiert werden | Gerät verloren heißt Schlüssel verloren; ein Ersatzschlüssel ist nötig |
| Synchronisierter Passkey | Ein Passwort-Manager (des Systems oder eine Drittanwendung), der ihn zwischen Ihren Geräten kopiert | Überall verfügbar, gesichert | So exponiert wie der Passwort-Manager, der ihn verwahrt |

## Wo bewahrt man TOTP-Codes auf?

Es gibt zwei vertretbare Antworten, und die richtige Wahl hängt davon ab, was Sie am meisten fürchten.

**Argument für ein separates Gerät** (Authenticator-App auf dem Telefon, Hardware-Schlüssel): Die Zwei-Faktor-Authentifizierung soll zwei **unabhängige** Elemente verlangen. Liegen Passwort und TOTP-Geheimnis im selben Tresor, erhält jemand, der den geöffneten Tresor erlangt, beides. Man spricht davon, „alle Eier in einen Korb zu legen“. Für die kritischsten Konten (das Haupt-E-Mail-Konto, über das sich alles andere zurücksetzen lässt, oder das Administratorkonto) bleibt es die vorsichtigste Haltung, den zweiten Faktor getrennt aufzubewahren.

**Argument für den Passwort-Manager**: TOTP schützt vor allem vor einem anderswo gestohlenen Passwort (Leak einer Website, Wiederverwendung, einfaches Phishing). Ein TOTP-Geheimnis in einem verschlüsselten Tresor erfüllt diese Aufgabe sehr gut. Es wird mit dem Tresor gesichert, während ein verlorenes Telefon ohne Sicherung Sie aus Ihren Konten aussperren kann. Und eine Zwei-Faktor-Authentifizierung, die überall aktiviert ist, weil sie einfach ist, ist oft mehr wert als eine perfekte, die auf drei Konten aktiviert ist.

Eine verbreitete Zwischenlösung: die TOTP der meisten Konten im Passwort-Manager und ein separater Faktor (Hardware-Schlüssel oder anderes Gerät) für das Haupt-E-Mail-Konto, den Passwort-Manager selbst und die Administratorkonten. Bewahren Sie in jedem Fall die **Wiederherstellungscodes**, die Websites beim Aktivieren ausgeben, an einem anderen Ort auf als nur auf dem einen Gerät, das die Codes berechnet.

## Wo bewahrt man Passkeys auf?

Für Passkeys gibt es denselben Kompromiss. Ein Hardware-Schlüssel bietet die beste Gewähr, um den Preis, einen Ersatzschlüssel verwalten zu müssen. Ein in einem Passwort-Manager synchronisierter Passkey ist praktischer und gesichert, aber nie besser geschützt als der Tresor, der ihn enthält. Die Phishing-Resistenz ist dagegen in beiden Fällen dieselbe: Sie ergibt sich aus der Bindung zwischen Schlüssel und Website.

## Was macht Hirzla mit TOTP-Codes?

Hirzla berechnet TOTP-Codes in seinem isolierten Kern, ohne das Geheimnis jemals an die Oberfläche herauszugeben. Seit Version 1.1.0 zeigt das Formular eines Geheimnisses den Code, einen sich leerenden Ring und die verbleibenden Sekunden an; **Copier le code TOTP** (*TOTP-Code kopieren*) legt ihn in die Zwischenablage, die nach der eingestellten Frist geleert wird. Die Oberfläche der Anwendung ist auf Französisch.

- **Hinzufügen**: Sie fügen die `otpauth://totp/…`-Adresse oder den Base32-Schlüssel, den die Website ausgibt, in das Formular eines Passworts oder in ein Geheimnis vom Typ **Code TOTP** (*TOTP-Code*) ein. Das Einlesen eines QR-Codes per Kamera oder Bildschirmfoto wird nicht angeboten.
- **Import**: TOTP aus einer KeePass- oder KeePassXC-Datenbank werden übernommen (siehe [Zu Hirzla wechseln](/de/ratgeber/zu-hirzla-wechseln/)).
- **Einschränkungen**: HOTP-Codes (zählerbasiert) und Steam-Codes werden abgelehnt. Der Code hängt von der Uhr des Rechners ab, ohne Synchronisierung über das Netzwerk durch Hirzla. Die Browsererweiterung liefert derzeit keinen TOTP-Code: Er wird aus der Anwendung kopiert oder mit `hirzla totp` auf der Befehlszeile abgerufen.

Die Anleitung finden Sie in der [Dokumentation zu TOTP-Codes](https://docs.hirzla.fr/de/utiliser/secrets/).

## Was macht Hirzla mit Passkeys?

Seit Version 1.2.0 erzeugt und verwendet Hirzla Passkeys im Browser, über seine Erweiterung. Die Einstellung **Clés d’accès** (*Passkeys*) der Erweiterung ist **standardmäßig deaktiviert**. Ist sie aktiviert, fordert sie Zugriff auf `https`-Websites an, und jede Erzeugung oder Anmeldung wird in einem Fenster von Hirzla bestätigt; **Un autre appareil** (*Ein anderes Gerät*) übergibt an den Authenticator des Browsers.

- **Der Kern prüft die Website**: Er signiert nur für die Domain der Seite oder eine ihrer übergeordneten Domains, niemals für ein öffentliches Suffix (in die Software einkompilierte Liste, ohne Netzwerkzugriff). Eine kompromittierte Erweiterung kann ihn nicht dazu bringen, für eine andere Website zu signieren.
- **Der private Schlüssel verlässt den Kern nie** und wird nie angezeigt. Der Passkey liegt im Tresor, wird synchronisiert und lässt sich wie die anderen Geheimnisse teilen.
- **Benutzerverifizierung**: Sie wird der Website nur gemeldet, wenn der Tresor vor weniger als 5 Minuten geöffnet wurde.

Die Grenzen, offen gesagt:

- **Ein Passkey in einem Tresor ist weniger geschützt als ein Hardware-Schlüssel.** Die Anwendung weist im Formular darauf hin.
- **Die Erweiterung wird manuell installiert** (sie ist nicht in den Stores), für Firefox 128 und neuer sowie Chromium-Browser. Siehe die [Installationsdokumentation der Erweiterung](https://docs.hirzla.fr/de/installer/extension/).
- **Kein Import von Passkeys** aus einem anderen Passwort-Manager: Hirzla verwendet die Passkeys, die es selbst erzeugt hat.
- **Keine veröffentlichte mobile App**: Die Apps für Android und iOS sind in Entwicklung.
- Diese Funktion liegt außerhalb der Konfiguration, auf die die in Vorbereitung befindliche CSPN-Evaluierung abzielt.

## Warum sind diese Mechanismen in Hirzla nicht postquantensicher?

Weil die Website den Algorithmus wählt, nicht der Passwort-Manager. Ein TOTP-Code beruht auf HMAC, ein Passkey auf ECDSA P-256 oder Ed25519, wie es die Website verlangt. Hirzla kann sie nicht hybrid machen, ohne die Kompatibilität zu brechen.

[ADR 0010](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md) (auf Französisch) stuft sie als Interoperabilitätsmechanismen außerhalb des Post-Quanten-Bereichs ein. Sie dienen niemals dem Schutz von Daten von Hirzla: Das TOTP-Geheimnis und der private Schlüssel sind selbst im Tresor versiegelt und wie alles andere geschützt (siehe [Was der Quantencomputer für Ihre Passwörter ändert](/de/ratgeber/quantencomputer-und-passwoerter/)). Beachten Sie schließlich, dass HMAC als symmetrisches Verfahren durch den Shor-Algorithmus nicht bedroht ist.
