---
title: "Passwort-Leak: Was Sie jetzt tun sollten"
h1: Was tun nach einem Passwort-Leak?
description: "Passwort geleakt? Die Schritte nach einem Datenleck, für Sie und für ein Team, mit den Hilfsangeboten der CNIL und von cybermalveillance.gouv.fr."
answer: Ändern Sie nach einem Leak zuerst das betroffene Passwort und alle identischen Passwörter, beginnend mit Ihrem E-Mail-Konto, aktivieren Sie dann die Zwei-Faktor-Authentifizierung und prüfen Sie die aktiven Sitzungen. Achten Sie anschließend auf betrügerische Nachrichten, die die gestohlenen Daten ausnutzen.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 9
translationOf: apres-une-fuite-de-mots-de-passe
productLinks:
  - href: /de/passwort-generator/
    label: Ein neues, starkes Passwort erzeugen
  - href: /de/unternehmen/
    label: Hirzla für Teams und Unternehmen
  - href: /de/server/
    label: Widerruf, Schlüsselrotation und Audit-Protokoll mit dem Server
related:
  - de/totp-und-passkeys
  - de/passwoerter-im-team-teilen
  - de/anssi-cnil-empfehlungen
sources:
  - label: Cybermalveillance.gouv.fr, Verletzung des Schutzes oder Leak personenbezogener Daten – was tun? (auf Französisch)
    href: https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/que-faire-en-cas-de-fuite-de-donnees-personnelles
  - label: Cybermalveillance.gouv.fr, Gehacktes Konto – was tun? (auf Französisch)
    href: https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/piratage-de-compte
  - label: CNIL, Datenleck oder Datendiebstahl – woran Sie erkennen, ob Sie betroffen sind, und was Sie tun können (auf Französisch)
    href: https://www.cnil.fr/fr/conseils-fuite-vol-donnees
  - label: CNIL, 16 Milliarden Kennungen und Passwörter offengelegt – was tun? (auf Französisch)
    href: https://www.cnil.fr/fr/exposition-de-16-milliards-didentifiants-et-des-mots-de-passe-que-faire
  - label: ANSSI, Empfehlungen zur Multi-Faktor-Authentifizierung und zu Passwörtern (ANSSI-PG-078, 2021, auf Französisch)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
  - label: Have I Been Pwned (Drittanbieterdienst)
    href: https://haveibeenpwned.com/
---

Eine E-Mail, in der ein Dienst mitteilt, er habe „einen Sicherheitsvorfall erlitten“, ist nichts Außergewöhnliches: Datenbank-Leaks kommen häufig vor. Die gute Nachricht ist, dass die richtige Reaktion bekannt ist und aus wenigen Schritten besteht. Dieser Ratgeber ordnet sie nach Priorität, zuerst für eine Einzelperson, dann für ein Team, und nennt die öffentlichen Anlaufstellen. Die genannten Behörden und Angebote (CNIL, die französische Datenschutzbehörde, und cybermalveillance.gouv.fr, die staatliche französische Hilfeplattform) sind französische Referenzen.

## Womit sollten Sie anfangen?

Ändern Sie zuerst das geleakte Passwort und danach alle identischen oder fast identischen Passwörter, die Sie anderswo verwenden. Erst die Wiederverwendung macht aus dem Leak einer kleinen Website einen Zugang zu Ihrem E-Mail-Postfach oder Ihrer Bank: Angreifer probieren gestohlene Kombinationen aus Benutzername und Passwort automatisiert bei anderen Diensten aus.

Die Liste, der Reihe nach:

1. **Ändern Sie das Passwort des betroffenen Dienstes**, und zwar über die offizielle Website oder App, niemals über einen Link aus einer Nachricht.
2. **Ändern Sie alle identischen Passwörter** und auch diejenigen, die sich nur durch eine Ziffer oder ein Sonderzeichen unterscheiden. Beginnen Sie mit Ihrem **Haupt-E-Mail-Konto**: Darüber lassen sich fast alle anderen Konten zurücksetzen.
3. **Aktivieren Sie die Zwei-Faktor-Authentifizierung**, wo sie angeboten wird, vorzugsweise per App oder Sicherheitsschlüssel statt per SMS (siehe unseren Ratgeber zu [TOTP-Codes und Passkeys](/de/ratgeber/totp-und-passkeys/)).
4. **Prüfen Sie die angemeldeten Sitzungen und Geräte** in den Kontoeinstellungen und melden Sie alles ab, was Sie nicht kennen. Andernfalls kann ein bereits angemeldeter Angreifer auch nach der Passwortänderung angemeldet bleiben.
5. **Kontrollieren Sie die Wiederherstellungsoptionen**: Ersatz-E-Mail-Adresse, Telefonnummer, Weiterleitungsregeln des Postfachs. Entfernen Sie alles, was nicht zu Ihnen gehört.
6. **Aktualisieren Sie Ihren Passwort-Manager** mit den neuen Werten, damit Sie nicht versehentlich zum alten Passwort zurückkehren.

Das neue Passwort muss **einzigartig und zufällig** sein. Ein [Passwort-Generator](/de/passwort-generator/) erledigt das besser als Sie, und ein Passwort-Manager merkt es sich für Sie.

## Wie erfahren Sie, ob Sie betroffen sind?

Die zuverlässigste Quelle ist die Organisation, bei der das Leak aufgetreten ist. Setzt Sie eine Datenschutzverletzung einem hohen Risiko aus, muss sie Sie darüber informieren. Sie können dort auch direkt nachfragen.

Unabhängige Onlinedienste erfassen veröffentlichte Leaks. Mit dem bekanntesten, [Have I Been Pwned](https://haveibeenpwned.com/), können Sie prüfen, ob eine E-Mail-Adresse in den dort geladenen Leaks vorkommt, und sich für Benachrichtigungen über künftige Leaks eintragen. Mit dem Bereich „Pwned Passwords“ lässt sich prüfen, ob ein Passwort bereits im Umlauf ist, ohne es vollständig zu übermitteln: Nur die ersten Zeichen seines SHA-1-Hashwerts verlassen Ihren Browser (sogenanntes k-Anonymitäts-Verfahren).

Zwei Vorsichtsmaßnahmen:

- Die CNIL weist darauf hin, dass manche Websites behaupten, die gestohlenen Daten zu besitzen und Ihnen sagen zu können, ob Sie betroffen sind, und **rät davon ab, sie zu nutzen** ([Hinweise der CNIL nach einem Leak](https://www.cnil.fr/fr/conseils-fuite-vol-donnees), auf Französisch). Wenn Sie einen Drittanbieterdienst nutzen, wählen Sie ihn bewusst aus und vertrauen Sie ihm niemals ein Passwort im Klartext an.
- Dass Sie in keiner Suchdatenbank auftauchen, beweist nichts: Nicht alle Leaks werden veröffentlicht. Meldet ein Dienst, den Sie nutzen, ein Leak, handeln Sie, ohne auf eine Bestätigung zu warten.

## Warum sollten Sie in den folgenden Wochen bei Nachrichten misstrauisch sein?

Weil gestohlene Daten Phishing glaubwürdig machen. Ein Betrüger, der Ihren Namen, Ihre Adresse oder Ihre letzten Einkäufe kennt, kann sich als Ihre Bank, ein Paketdienst oder der Dienst selbst ausgeben und Sie drängen, einen Code oder ein Passwort zu „bestätigen“.

Die von [cybermalveillance.gouv.fr](https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/que-faire-en-cas-de-fuite-de-donnees-personnelles) (auf Französisch) empfohlenen Reflexe:

- Überprüfen Sie die Identität Ihres Gegenübers, indem Sie es über die offiziellen Kontaktdaten erneut kontaktieren, nicht über die aus der Nachricht;
- lassen Sie sich Zeit, besonders wenn man Sie zum Handeln drängt;
- geben Sie niemals einen per SMS erhaltenen Code oder einen Code der Zwei-Faktor-Authentifizierung an jemanden weiter, der Sie anruft.

Auch hier hilft ein Passwort-Manager: Wenn er die Zugangsdaten nur auf der exakt gespeicherten Adresse ausfüllt, erhält eine gefälschte Seite auf einer ähnlich aussehenden Domain nichts.

## Was tun, wenn Bank- oder Identitätsdaten geleakt wurden?

Gehören Ihre Bankdaten zum Leak, informieren Sie Ihre Bank, behalten Sie Ihre Konten im Blick und widersprechen Sie jeder Buchung, die Sie nicht kennen. Werden Ihre Daten betrügerisch verwendet, bewahren Sie Beweise auf (Nachrichten, Adressen von Websites, Bildschirmfotos) und erstatten Sie Anzeige (in Frankreich bei Polizei oder Gendarmerie oder schriftlich bei der Staatsanwaltschaft).

Sind Sie der Ansicht, dass die Organisation Ihre Daten nicht ausreichend geschützt hat, können Sie bei der CNIL Beschwerde einlegen. Die Merkblätter von [cybermalveillance.gouv.fr zum Datenleck](https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/que-faire-en-cas-de-fuite-de-donnees-personnelles) und zum [gehackten Konto](https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/piratage-de-compte) (beide auf Französisch) beschreiben jeden Schritt und nennen die Hilfe-Rufnummern.

## Was ist in einem Team oder Unternehmen zu tun?

In einem Team löst ein Leak drei Aufgaben aus: die offengelegten Geheimnisse erneuern, Zugänge kappen, die es nicht mehr geben sollte, und verstehen, was passiert ist. Die ANSSI (die französische Cybersicherheitsbehörde) ist beim ersten Punkt eindeutig: Bei vermuteter oder nachgewiesener Kompromittierung eines Authentifizierungssystems müssen alle betroffenen Passwörter sofort erneuert werden, „in der Größenordnung eines Tages“ (Empfehlung R26 ihres [Leitfadens zur Authentifizierung](https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf), auf Französisch).

| Aufgabe | Was zu tun ist |
| --- | --- |
| Rotation | Jedes geteilte Passwort, das offengelegt worden sein könnte, direkt beim jeweiligen Dienst ändern, beginnend mit privilegierten Konten |
| Widerruf | Personen und Geräte entfernen, die keinen Zugriff auf die Geheimnisse mehr haben sollen; die Schlüssel erneuern, die geteilte Geheimnisse schützen |
| Audit | Anhand eines verlässlichen Protokolls nachvollziehen, wer seit wann Zugriff worauf hatte |
| Information | Betroffene Personen benachrichtigen; als Verantwortlicher prüfen, ob eine Meldepflicht gegenüber der Datenschutzbehörde (in Frankreich der CNIL) besteht |

Ein oft vergessener Punkt: **Wer aus einem Werkzeug entfernt wird, verliert nicht, was er bereits gelesen hat.** Konnte eine Person oder ein kompromittiertes Gerät ein Passwort sehen, besteht der einzige wirkliche Schutz darin, dieses Passwort beim Dienst zu ändern. Der Ratgeber [Passwörter im Team teilen](/de/ratgeber/passwoerter-im-team-teilen/) geht auf die Organisation der Zugriffe ein.

## Wie hilft Ihnen Hirzla, und wo sind seine Grenzen?

Hirzla erleichtert das Aufräumen, erkennt Leaks aber nicht für Sie. Es baut keine nicht konfigurierte ausgehende Netzwerkverbindung auf: Es fragt also keinen Online-Prüfdienst ab. Das ist eine bewusste Designentscheidung, kein Versäumnis.

Was es im Alltag bietet:

- **Einzigartige Passwörter** dank des Generators, wodurch ein Leak auf den betroffenen Dienst beschränkt bleibt.
- **Einen Versionsverlauf** jedes Geheimnisses, damit Sie den alten Wert wiederfinden, bis Sie ihn überall geändert haben.
- **Ausfüllen nur auf der exakten Adresse**, über `https` und nur auf Ihre Anforderung, durch die Browsererweiterung.

Im Team, mit einem selbst gehosteten `hirzlad`-Server:

- **Ein Mitglied zu entfernen** erneuert den Schlüssel des Schließfachs und versiegelt die Geheimnisse unter dem neuen Schlüssel neu. Die Dokumentation erinnert daran: Wer lesen konnte, konnte kopieren; anschließend müssen die betroffenen Passwörter bei den Diensten geändert werden (siehe die [Dokumentation zum Teilen](https://docs.hirzla.fr/de/equipe/casiers-partages/)).
- **Ein verlorenes oder kompromittiertes Gerät zu widerrufen** führt ebenfalls zur Rotation der Schließfachschlüssel; seit Version 2.1.0 löscht das widerrufene Gerät seine geteilten Schließfächer bei der nächsten Verbindung. Das ist eine kooperative Maßnahme: Ein Gerät, das offline bleibt, führt sie nicht aus.
- **Das Transparenzprotokoll der Schlüssel** meldet ein unbekanntes Gerät, das unter Ihrem Namen registriert wurde.
- **Das Audit-Protokoll**, verkettet und signiert, ermöglicht es nachzuvollziehen, wer was getan hat, ohne einen einzigen Geheimniswert zu enthalten; die Rolle Prüfer kann es einsehen, ohne die Passwörter zu sehen.

Falls Ihr Master-Passwort offengelegt worden sein könnte, ändern Sie es in den Einstellungen der Anwendung (siehe die [Dokumentation zu den Geheimnissen](https://docs.hirzla.fr/de/utiliser/secrets/)). Wurde Ihr Rechner durch Schadsoftware kompromittiert, genügt es nicht, das Master-Passwort zu ändern: Betrachten Sie die auf diesem Rechner geöffneten Geheimnisse als offengelegt und ändern Sie sie bei den Diensten.

Hirzla verhindert auch nicht, dass eine schlecht gesicherte Website Ihr Passwort leakt: Das kann kein Passwort-Manager. Es stellt nur sicher, dass dieses Passwort ausschließlich für diese eine Website gilt.
