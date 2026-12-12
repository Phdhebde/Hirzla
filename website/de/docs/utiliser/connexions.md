---
title: SSH- und RDP-Verbindungen, SSH-Schlüssel
description: "SSH- und RDP-Zugänge in Hirzla ablegen: Host, Port, Benutzername, Passwort, SSH-Schlüssel, Sprung-Host und Host-Fingerabdruck, versiegelt im Tresor."
---

# SSH- und RDP-Verbindungen, SSH-Schlüssel

Eine **Verbindung** enthält alles, was Sie brauchen, um einen Rechner zu erreichen: Host, Port,
Benutzername, Passwort, SSH-Schlüssel, Sprung-Host (Bastion) und Fingerabdruck des Hosts. Ein
**SSH-Schlüssel** enthält einen versiegelten privaten OpenSSH-Schlüssel. Hirzla bewahrt sie auf,
zeigt sie an und kopiert ihre Werte; es **öffnet selbst keine Sitzung**. In den veröffentlichten
Dateien seit Version 1.0.0 enthalten (die Versionshinweise kündigen es mit 1.1.0 an).

## SSH-Schlüssel ablegen { #ranger-une-cle-ssh }

1. Klicken Sie auf **Nouveau secret** (*Neues Geheimnis*), Typ **Clé SSH** (*SSH-Schlüssel*).
2. Geben Sie einen **Titre** (*Titel*) ein.
3. „Fichier de la clé privée“ (*Datei des privaten Schlüssels*): Klicken Sie auf **Choisir…**
   (*Auswählen …*) und wählen Sie Ihren Schlüssel (OpenSSH-Format, das mit
   `-----BEGIN OPENSSH PRIVATE KEY-----` beginnt).
4. Ist der Schlüssel geschützt, geben Sie seine „Phrase de passe de la clé (si elle en a une)“
   (*Passphrase des Schlüssels (falls vorhanden)*) ein.
5. Fügen Sie bei Bedarf einen **Identifiant** (*Benutzername*) und Schlagwörter hinzu und klicken
   Sie dann auf **Enregistrer** (*Speichern*).

Liegt eine Datei `.pub` neben dem Schlüssel, wird der öffentliche Schlüssel mit abgelegt. Die
Originaldatei wird nicht verändert.

![Formular Nouveau secret vom Typ Clé SSH: Datei des privaten Schlüssels, Passphrase, Benutzername](/assets/captures/nouvelle-cle-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Formular Nouveau secret vom Typ Clé SSH: Datei des privaten Schlüssels, Passphrase, Benutzername](/assets/captures/nouvelle-cle-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Die Detailansicht eines SSH-Schlüssels zeigt den „Clé publique“ (*Öffentlicher Schlüssel*;
Schaltfläche **Copier la clé publique**, *Öffentlichen Schlüssel kopieren*) und die versiegelte
„Phrase de passe“ (*Passphrase*).

!!! warning "Einschränkung"
    Der private Schlüssel bleibt im Tresor versiegelt, und **kein Befehl gibt ihn heraus**: weder
    die Anwendung noch die Befehlszeile. Hirzla dient nicht als SSH-Agent und erzeugt keine
    Schlüssel. Bewahren Sie Ihre Schlüsseldatei auf: Der Tresor ist keine nutzbare Sicherung
    davon. Ein SSH-Schlüssel lässt sich nach dem Erstellen nicht mehr bearbeiten.

## SSH-Verbindung erstellen { #creer-une-connexion-ssh }

1. Klicken Sie auf **Nouveau secret**, Typ **Connexion SSH** (*SSH-Verbindung*).
2. Füllen Sie aus:

    | Feld | Inhalt |
    | --- | --- |
    | Titre (*Titel*) | Pflichtfeld |
    | Hôte (nom ou adresse) (*Host (Name oder Adresse)*) | Pflichtfeld: Name des Rechners oder IP-Adresse |
    | Port | Optional, von 1 bis 65535; standardmäßig 22 |
    | Identifiant (*Benutzername*) | Das Konto auf dem Rechner |
    | Mot de passe (*Passwort*) | Optional; **Générer** (*Generieren*) erzeugt eines |
    | Clé SSH du coffre (*SSH-Schlüssel aus dem Tresor*) | Ein bereits im Tresor abgelegter SSH-Schlüssel |
    | Rebond (connexion SSH par laquelle passer) (*Sprung-Host (SSH-Verbindung, über die verbunden wird)*) | Eine andere SSH-Verbindung, die als Bastion dient |
    | Empreinte de la clé de l'hôte (*Fingerabdruck des Host-Schlüssels*) | Optional: `SHA256:` gefolgt von 43 Zeichen |

3. Fügen Sie bei Bedarf Schlagwörter und Notizen hinzu, aktivieren Sie **Favori** (*Favorit*)
   und klicken Sie dann auf **Enregistrer**.

![Formular einer SSH-Verbindung: Host, Port, Benutzername, SSH-Schlüssel aus dem Tresor und Sprung-Host](/assets/captures/nouvelle-connexion-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Formular einer SSH-Verbindung: Host, Port, Benutzername, SSH-Schlüssel aus dem Tresor und Sprung-Host](/assets/captures/nouvelle-connexion-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## RDP-Verbindung erstellen { #creer-une-connexion-rdp }

Dasselbe Formular mit dem Typ **Connexion RDP** (*RDP-Verbindung*): „Hôte“ (*Host*), „Port“
(standardmäßig 3389), „Identifiant“, **Domaine** (*Domäne*), „Mot de passe“, ein SSH-Sprung-Host,
falls der Rechner nur über eine Bastion erreichbar ist, und der Fingerabdruck des
Serverzertifikats. Eine RDP-Verbindung nimmt keinen SSH-Schlüssel auf.

## Die Detailansicht einer Verbindung { #la-fiche-dune-connexion }

Die Detailansicht zeigt Host und Port („port 22 (par défaut)“, *Port 22 (Standard)*), den
Benutzernamen, die Domäne (RDP), das versiegelte Passwort, den verknüpften SSH-Schlüssel, die
vollständige Kette der Sprung-Hosts mit der Adresse jedes einzelnen und den Fingerabdruck des
Hosts. Die Aktionen **Copier le mot de passe** (*Passwort kopieren*), **Copier l'identifiant**
(*Benutzernamen kopieren*) und **Saisir dans une application…** (*In eine Anwendung eingeben …*;
siehe [Automatisches Ausfüllen](saisie-automatique.md)) stehen oben.

Klicken Sie auf den Namen des SSH-Schlüssels oder eines Sprung-Hosts, um dessen Detailansicht zu
öffnen.

![Detailansicht einer SSH-Verbindung: Host, Benutzername, versiegeltes Passwort, SSH-Schlüssel, Sprung-Host und Fingerabdruck](/assets/captures/connexion-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Detailansicht einer SSH-Verbindung: Host, Benutzername, versiegeltes Passwort, SSH-Schlüssel, Sprung-Host und Fingerabdruck](/assets/captures/connexion-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Detailansicht einer RDP-Verbindung: Host, Port 3389, Benutzername, Domäne und Sprung-Host](/assets/captures/connexion-rdp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Detailansicht einer RDP-Verbindung: Host, Port 3389, Benutzername, Domäne und Sprung-Host](/assets/captures/connexion-rdp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Defekte Verknüpfungen { #liens-rompus }

Schlüssel und Sprung-Host sind **Verknüpfungen** zu anderen Geheimnissen: Sie gewähren keinerlei
Rechte. Fehlt das Ziel, weist die Detailansicht darauf hin:

| Meldung | Ursache |
| --- | --- |
| „Lien rompu : la cible est absente de ce poste“ (*Verknüpfung defekt: Das Ziel fehlt auf diesem Rechner*) | Geheimnis gelöscht oder in einem Schließfach, das Sie nicht lesen können |
| „Cible à la corbeille“ (*Ziel im Papierkorb*) | Stellen Sie das Ziel wieder her oder wählen Sie ein anderes |
| „Lien refusé : la cible n'est pas du type attendu“ (*Verknüpfung abgelehnt: Das Ziel hat nicht den erwarteten Typ*) | Die Verknüpfung zeigt nicht auf einen SSH-Schlüssel oder eine SSH-Verbindung |
| „Chaîne de rebonds trop longue ou qui boucle“ (*Kette der Sprung-Hosts zu lang oder zirkulär*) | Mehr als 8 Sprung-Hosts, oder A läuft über B, das über A läuft |

In einem geteilten Schließfach ist eine Verknüpfung zu Ihrem persönlichen Schließfach erlaubt,
aber die anderen Mitglieder sehen sie als defekt.

## Ihre Verbindungen wiederfinden { #retrouver-vos-connexions }

Der Filter **Connexions** (*Verbindungen*) über der Liste fasst die SSH- und RDP-Verbindungen
zusammen; der Filter **Clés SSH** (*SSH-Schlüssel*) die Schlüssel.

## Verbindung bearbeiten { #modifier-une-connexion }

Klicken Sie auf **Modifier** (*Bearbeiten*). Lassen Sie das Passwort leer, um es zu behalten, oder
aktivieren Sie **Effacer le mot de passe actuel** (*Aktuelles Passwort löschen*). Die übrigen
Felder lassen sich direkt ändern.

## Der Tresor öffnet keine Sitzung { #le-coffre-nouvre-pas-de-session }

Hirzla startet weder einen SSH-Client noch einen Remotedesktop-Client, betreibt keinen SSH-Agent
und übergibt das Passwort nicht an den RDP-Client. So verbinden Sie sich:

1. Kopieren Sie Benutzername und Passwort aus der Detailansicht oder verwenden Sie **Saisir dans
   une application…** im Fenster des Clients;
2. vergleichen Sie den von Ihrem Client angezeigten Fingerabdruck mit dem in der Detailansicht;
3. verwenden Sie für eine schlüsselbasierte Verbindung Ihre eigene Schlüsseldatei.

Auf der Befehlszeile zeigt `hirzla connexion voir NOM` den passenden `ssh`-Befehl an
(`ssh -p PORT -J REBOND identifiant@hôte`), den Sie abschreiben können.

!!! warning "Einschränkung"
    Das Öffnen einer Sitzung aus dem Tresor heraus (System-Client, vom Kern betriebener
    SSH-Agent, Übergabe des Passworts an den RDP-Client) ist weder programmiert noch
    spezifiziert: ADR 0067 verweist es auf eine spätere Entscheidung.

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
