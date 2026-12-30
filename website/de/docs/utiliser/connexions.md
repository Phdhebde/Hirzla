---
title: SSH- und RDP-Verbindungen, SSH-Schlüssel
description: "SSH- und RDP-Zugänge in Hirzla ablegen: Host, Port, Benutzername, Passwort, SSH-Schlüssel, Sprunghost und Host-Fingerabdruck, versiegelt im Tresor."
---

# SSH- und RDP-Verbindungen, SSH-Schlüssel

Eine **Verbindung** enthält alles, was Sie brauchen, um einen Rechner zu erreichen: Host, Port,
Benutzername, Passwort, SSH-Schlüssel, Sprunghost (Bastion) und Host-Fingerabdruck. Ein
**SSH-Schlüssel** enthält einen versiegelten privaten OpenSSH-Schlüssel. Hirzla bewahrt sie auf
und kopiert ihre Werte. Für SSH und SFTP startet es den Client Ihres Systems. In den veröffentlichten
Dateien seit Version 1.0.0 enthalten (die Versionshinweise kündigen es mit 1.1.0 an).

## SSH-Schlüssel ablegen { #ranger-une-cle-ssh }

1. Klicken Sie auf **Hinzufügen**, dann auf **SSH-Schlüssel**.
2. Geben Sie einen **Titel** ein.
3. „Datei des privaten Schlüssels“: Klicken Sie auf **Choisir…**
   (*Auswählen …*) und wählen Sie Ihren Schlüssel (OpenSSH-Format, das mit
   `-----BEGIN OPENSSH PRIVATE KEY-----` beginnt).
4. Ist der Schlüssel geschützt, geben Sie seine „Passphrase des Schlüssels (falls vorhanden)“
   (*Passphrase des Schlüssels (falls vorhanden)*) ein.
5. Fügen Sie bei Bedarf einen **Benutzername** und Schlagwörter hinzu und klicken
   Sie dann auf **Speichern**.

Liegt eine Datei `.pub` neben dem Schlüssel, wird der öffentliche Schlüssel mit abgelegt. Die
Originaldatei wird nicht verändert.

![Formular Nouveau secret vom Typ Clé SSH: Datei des privaten Schlüssels, Passphrase, Benutzername](/assets/captures/nouvelle-cle-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Formular Nouveau secret vom Typ Clé SSH: Datei des privaten Schlüssels, Passphrase, Benutzername](/assets/captures/nouvelle-cle-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Die Detailansicht eines SSH-Schlüssels zeigt den „Clé publique“ (*Öffentlicher Schlüssel*;
Schaltfläche **Öffentlichen Schlüssel kopieren**, *Öffentlichen Schlüssel kopieren*) und die versiegelte
„Passphrase“.

!!! warning "Einschränkung"
    Der private Schlüssel bleibt im Tresor versiegelt, und **kein Befehl gibt ihn heraus**: weder
    die Anwendung noch die Befehlszeile. Hirzla signiert damit, wenn Sie eine Verbindung öffnen, und erzeugt keine
    Schlüssel. Bewahren Sie Ihre Schlüsseldatei auf: Der Tresor ist keine nutzbare Sicherung
    davon. Ein SSH-Schlüssel lässt sich nach dem Erstellen nicht mehr bearbeiten.

## SSH-Verbindung erstellen { #creer-une-connexion-ssh }

1. Klicken Sie auf **Hinzufügen**, dann auf **SSH, SFTP oder RDP**. SFTP läuft über
   SSH: Dieselbe Verbindung dient für beides.
2. Füllen Sie aus:

    | Feld | Inhalt |
    | --- | --- |
    | Titel | Pflichtfeld |
    | Hôte (nom ou adresse) (*Host (Name oder Adresse)*) | Pflichtfeld: Name des Rechners oder IP-Adresse |
    | Port | Optional, von 1 bis 65535; standardmäßig 22 |
    | Benutzername | Das Konto auf dem Rechner |
    | Verbinden mit | Passwort, SSH-Schlüssel oder beides: Nur die nötigen Felder erscheinen |
    | Passwort | Optional; **Generieren** erzeugt eines |
    | SSH-Schlüssel aus dem Tresor | Ein bereits im Tresor abgelegter SSH-Schlüssel |
    | Rebond (connexion SSH par laquelle passer) (*Sprunghost (SSH-Verbindung, über die verbunden wird)*) | Eine andere SSH-Verbindung, die als Bastion dient |
    | Fingerabdruck des Hostschlüssels | Optional: `SHA256:` gefolgt von 43 Zeichen |

3. Fügen Sie bei Bedarf Schlagwörter und Notizen hinzu, aktivieren Sie **Favorit**
   und klicken Sie dann auf **Speichern**.

![Formular einer SSH-Verbindung: Host, Port, Benutzername, SSH-Schlüssel aus dem Tresor und Sprunghost](/assets/captures/nouvelle-connexion-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Formular einer SSH-Verbindung: Host, Port, Benutzername, SSH-Schlüssel aus dem Tresor und Sprunghost](/assets/captures/nouvelle-connexion-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## RDP-Verbindung erstellen { #creer-une-connexion-rdp }

Dasselbe Formular mit dem Typ **RDP-Verbindung**: „Host“, „Port“
(standardmäßig 3389), „Benutzername“, **Domäne**, „Passwort“, ein SSH-Sprunghost,
falls der Rechner nur über eine Bastion erreichbar ist, und der Fingerabdruck des
Serverzertifikats. Eine RDP-Verbindung nimmt keinen SSH-Schlüssel auf.

## Die Detailansicht einer Verbindung { #la-fiche-dune-connexion }

Die Detailansicht zeigt Host und Port („Port 22 (Standard)“), den
Benutzernamen, die Domäne (RDP), das versiegelte Passwort, den verknüpften SSH-Schlüssel, die
vollständige Kette der Sprunghosts mit der Adresse jedes einzelnen und den Fingerabdruck des
Hosts. Die Aktionen **Passwort kopieren**, **Benutzernamen kopieren** und **Saisir dans une application…** (*In eine Anwendung eingeben …*;
siehe [Auto-Type](saisie-automatique.md)) stehen oben.

Klicken Sie auf den Namen des SSH-Schlüssels oder eines Sprunghosts, um dessen Detailansicht zu
öffnen.

![Detailansicht einer SSH-Verbindung: Host, Benutzername, versiegeltes Passwort, SSH-Schlüssel, Sprunghost und Fingerabdruck](/assets/captures/connexion-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Detailansicht einer SSH-Verbindung: Host, Benutzername, versiegeltes Passwort, SSH-Schlüssel, Sprunghost und Fingerabdruck](/assets/captures/connexion-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Detailansicht einer RDP-Verbindung: Host, Port 3389, Benutzername, Domäne und Sprunghost](/assets/captures/connexion-rdp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Detailansicht einer RDP-Verbindung: Host, Port 3389, Benutzername, Domäne und Sprunghost](/assets/captures/connexion-rdp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Defekte Verknüpfungen { #liens-rompus }

Schlüssel und Sprunghost sind **Verknüpfungen** zu anderen Geheimnissen: Sie gewähren keinerlei
Rechte. Fehlt das Ziel, weist die Detailansicht darauf hin:

| Meldung | Ursache |
| --- | --- |
| „Defekte Verknüpfung: Das Ziel fehlt auf diesem Computer“ | Geheimnis gelöscht oder in einem Schließfach, das Sie nicht lesen können |
| „Ziel im Papierkorb“ | Stellen Sie das Ziel wieder her oder wählen Sie ein anderes |
| „Verknüpfung abgelehnt: Das Ziel hat nicht den erwarteten Typ“ | Die Verknüpfung zeigt nicht auf einen SSH-Schlüssel oder eine SSH-Verbindung |
| „Kette von Sprunghosts zu lang oder zirkulär“ | Mehr als 8 Sprunghosts, oder A läuft über B, das über A läuft |

In einem geteilten Schließfach ist eine Verknüpfung zu Ihrem persönlichen Schließfach erlaubt,
aber die anderen Mitglieder sehen sie als defekt.

## Ihre Verbindungen wiederfinden { #retrouver-vos-connexions }

Der Filter **Verbindungen** über der Liste fasst die SSH- und RDP-Verbindungen
zusammen; der Filter **SSH-Schlüssel** die Schlüssel.

## Verbindung bearbeiten { #modifier-une-connexion }

Klicken Sie auf **Bearbeiten**. Lassen Sie das Passwort leer, um es zu behalten, oder
aktivieren Sie **Aktuelles Passwort löschen**. Die übrigen
Felder lassen sich direkt ändern.

## Eine SSH- oder SFTP-Verbindung öffnen { #le-coffre-nouvre-pas-de-session }

In der Detailansicht einer SSH-Verbindung startet **Öffnen** neben „Terminal (SSH)“ oder „Dateien
(SFTP)“ den OpenSSH-Client Ihres Systems in einem Terminal. **Kopieren** liefert denselben Befehl zum
Einfügen. Er enthält weder das Passwort noch den Schlüssel.

1. Bei einer Verbindung mit Passwort kopieren Sie es aus der Detailansicht und fügen es ein, wenn der
   Client danach fragt.
2. Bei einer Verbindung mit Schlüssel signiert Hirzla unter macOS und Linux mit dem **im Tresor
   abgelegten Schlüssel**. Der Client erhält nur die Signatur, nie den Schlüssel.
3. Vergleichen Sie bei der ersten Verbindung den vom Client angezeigten Fingerabdruck mit dem in der
   Detailansicht.

### Mit einem Schlüssel aus dem Tresor verbinden { #cle-du-coffre }

- **Der Host-Fingerabdruck ist gespeichert**: Ein Klick auf **Öffnen** gilt als Zustimmung für eine
  Verbindung, innerhalb einer Minute. Bei jeder anderen Anfrage werden Sie gefragt.
- **Er ist es nicht**: Hirzla zeigt den empfangenen Fingerabdruck. Vergleichen Sie ihn mit dem des
  Servers und wählen Sie **Zulassen**; ein Kontrollkästchen speichert ihn in der Verbindung.
- **Der Rechner zeigt einen anderen Fingerabdruck**: Hirzla lehnt ab und meldet es. Es wird nichts
  signiert.

„Für diesen Rechner bis zum Sperren nicht mehr fragen“ gilt für diesen Schlüssel und diesen Rechner. Ohne
Antwort wird die Anfrage nach einer Minute abgelehnt. Das Sperren des Tresors hebt alle Zustimmungen auf
und schließt den Zugang zu den Schlüsseln; eine bereits offene SSH-Sitzung läuft weiter.

Der Schlüssel muss vom Typ Ed25519, ECDSA P-256 oder P-384 sein, mit seiner Passphrase im Eintrag, falls er
eine hat. OpenSSH 8.9 oder neuer ist erforderlich. Hirzla lehnt Anfragen eines an einen anderen Rechner
weitergeleiteten Agenten (`ssh -A`) und Host-Zertifikate ab.

**Öffnen** erscheint nicht, wenn ein Sprunghost defekt ist oder der Host oder Benutzername ein
Leerzeichen oder Sonderzeichen enthält. Der OpenSSH-Client muss auf dem Computer installiert sein.

Auf der Befehlszeile zeigt `hirzla connexion voir NOM` den passenden `ssh`-Befehl an
(`ssh -p PORT -J REBOND identifiant@hôte`), den Sie abschreiben können.

!!! warning "Einschränkung"
    Der Schlüssel dient nur Verbindungen, die mit **Öffnen** gestartet wurden, nicht einem anderswo
    eingegebenen `ssh`. Enthält der Name Ihres Benutzerordners unter Windows ein Leerzeichen oder einen
    Umlaut, verwendet der Client Ihre eigene Schlüsseldatei. Hirzla startet keinen Remotedesktop-Client
    und übergibt ihm kein Passwort.

## Auf der Befehlszeile { #en-ligne-de-commande }

```sh
hirzla cle-ssh ajouter "Clé d'administration" ~/.ssh/id_ed25519 --phrase
hirzla connexion ssh "Serveur de sauvegarde" --hote 10.20.0.14 --identifiant sauvegarde \
  --cle "Clé d'administration" --rebond "Bastion de l'atelier" --mot-de-passe
hirzla connexion rdp "Poste de comptabilité" --hote compta-01.atelier.lan --domaine ATELIER
hirzla connexion voir "Serveur de sauvegarde"
hirzla connexion modifier "Serveur de sauvegarde" --port 2222
```

Siehe [Geheimnisse, TOTP, Verbindungen, Generator](../cli/secrets.md) und
[ADR 0067](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0067-connexions-ssh-et-rdp.md)
(auf Französisch).
