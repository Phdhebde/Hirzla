---
title: Siegel, Treuhänder und Entsiegelung
description: "Wie das Quorum-Siegel den Wurzelschlüssel von hirzlad, dem Server von Hirzla, schützt: Treuhänder wählen, Anteile verwahren, beim Start entsiegeln."
---

# Siegel, Treuhänder und Entsiegelung

Diese Seite erklärt das Siegel von `hirzlad` und das Entsiegelungsverfahren, das die Treuhänder
bei jedem Start des Servers durchlaufen.

Das **Siegel** schützt den Wurzelschlüssel des Servers. Dieser Schlüssel wird nach dem Verfahren
von Shamir auf `N` **Treuhänder** aufgeteilt: `T` von `N` Anteilen genügen, um ihn
wiederherzustellen. Jeder Anteil ist signiert, und der Server prüft die Signatur gegen einen bei
der Initialisierung gepinnten Schlüssel. Das Siegel gibt es seit Version 1.0.0.

## Was das Siegel schützt und was nicht { #ce-que-le-sceau-protege-et-ce-quil-ne-protege-pas }

| Der Wurzelschlüssel des Servers öffnet | Er öffnet nicht |
| --- | --- |
| Den Speicherschlüssel, der jeden Datensatz von `records.log` ein zweites Mal versiegelt | Die Geheimnisse der Mitglieder: Sie sind Ende-zu-Ende verschlüsselt, unter Schließfachschlüsseln, die der Server nie besitzt |
| Den Signaturschlüssel des Servers (Köpfe des Transparenzprotokolls, Kontrollpunkte des Audit-Protokolls) | Die Schlüssel der Mitglieder und ihrer Geräte |

Ohne Quorum zeigt eine Kopie des Datenverzeichnisses nur den Kopf `hirzlad.seal` und das
Audit-Protokoll, beide im Klartext, sowie versiegelte Datensätze.

## Treuhänder und Schwellenwert wählen { #choisir-les-depositaires-et-le-seuil }

- Der Schwellenwert `T` beträgt mindestens 2; die Zahl der Anteile `N` reicht von `T` bis 255.
- Wählen Sie `N` größer als `T`, damit fehlende oder verlorene Treuhänder verkraftet werden: Bei
  3 von 5 dürfen zwei Anteile fehlen.
- Wählen Sie Personen, die schnell erreichbar sind: `T` von ihnen werden bei **jedem** Neustart
  gebraucht, auch nach einem Ausfall oder einer Aktualisierung.
- Ein Treuhänder muss kein Administrator sein, aber seinen Anteil über den Verwaltungsport
  übergeben können, was ein Administratorzertifikat erfordert (siehe unten).

Schwellenwert und Zahl der Anteile werden bei der Initialisierung festgelegt. Kein Befehl
ermöglicht es, die Anteile eines bestehenden Servers neu zu erzeugen.

!!! warning "Einschränkung"
    Ein verlorener Anteil kann nicht ersetzt und ein kompromittierter Anteil nicht widerrufen
    werden. Bleiben weniger als `T` Anteile verfügbar, lässt sich der Server nicht mehr
    entsiegeln: Sie müssen einen neuen installieren, und jedes Mitglied muss ihm beitreten.

## Anteile verwahren { #garder-les-parts }

- Eine Datei `share-N.bin` ist ein Anteil **im Klartext**, ohne Passwort. Bewahren Sie sie offline
  auf, in der Verantwortung ihres Treuhänders (physischer Tresor, verschlüsselter Datenträger).
- Bringen Sie `T` Anteile niemals außerhalb einer Entsiegelung am selben Ort zusammen.
- Speichern Sie die Anteile nicht zusammen mit den Sicherungen des Datenverzeichnisses.
- Löschen Sie nach der Initialisierung den Ordner `--shares-out` auf dem Server.

## Den Server entsiegeln { #desceller-le-serveur }

`hirzlad serve` startet immer **versiegelt**. Solange er versiegelt ist:

- antwortet der Geräteport auf jede Anfrage mit „nicht verfügbar“;
- nimmt der Verwaltungsport sinnvollerweise nur `etat`, `desceller` und `arreter` an.

Jeder Treuhänder übergibt seinen Anteil von einem Arbeitsplatz aus, der ein von der
Zertifizierungsstelle `--admin-client-ca` ausgestelltes Administratorzertifikat besitzt.
Bereiten Sie die gemeinsamen Optionen einmal vor:

```sh
ADM="--serveur 10.0.0.10:7444 --nom hirzlad-admin.exemple.fr --ac ac-admin.pem \
     --certificat administrateur.pem --cle administrateur.key"
```

- `--serveur`: IP-Adresse und Verwaltungsport, niemals ein Name.
- `--nom`: der im Zertifikat des Verwaltungsports eingetragene Name (er wird nie aufgelöst).
- `--ac`: die Zertifizierungsstelle, die das Zertifikat des Verwaltungsports ausgestellt hat.

1. Prüfen Sie den Zustand:

    ```sh
    hirzlad admin etat $ADM
    ```

    ```text
    État : scellé
    Parts reçues : 0
    Serveur : c5ef0db49dc1d6c92d0c09314c1c3577
    Empreinte de la clé du serveur : 82d19af0…8410e9c
    ```

    Der angezeigte Fingerabdruck ist der vollständige SHA-384 in hexadezimaler Form
    (`server_key_fingerprint` bei der Initialisierung). Vergleichen Sie ihn mit dem, den Sie
    notiert haben.

2. Jeder Treuhänder übergibt seinen Anteil:

    ```sh
    hirzlad admin desceller $ADM --part share-2.bin
    ```

    ```text
    Part acceptée.
    État : scellé
    Parts reçues : 1 sur 3
    ```

    Der Schwellenwert wird nach dem ersten angenommenen Anteil angezeigt.

3. Beim `T`-ten Anteil entsiegelt sich der Server:

    ```text
    Part acceptée.
    État : descellé
    Parts reçues : 0
    ```

    Er liest dann seinen gesamten Zustand in den Speicher ein, öffnet das Audit-Protokoll (legt
    es bei der ersten Entsiegelung an), trägt die während der Versiegelung beobachteten
    Verwaltungsverbindungen ein und bedient anschließend die Arbeitsplätze. Die Einlesezeit hängt
    vom gespeicherten Volumen ab.

4. Der Treuhänder löscht seinen Anteil vom Verwaltungsarbeitsplatz, falls er dort nicht auf
   einem Wechseldatenträger lag.

### Mögliche Ablehnungen { #refus-possibles }

| Meldung | Ursache |
| --- | --- |
| `part refusée : elle n'appartient pas à ce serveur, est altérée ou a déjà été remise.` | Anteil eines anderen Servers, veränderte Datei oder seit dem Start bereits erhaltener Anteil. |
| `le serveur n'a pas pu se desceller (stockage indisponible).` | Quorum erreicht, aber das Datenverzeichnis konnte nicht geöffnet werden. Die erhaltenen Anteile werden verworfen: Sie müssen erneut übergeben werden. |
| `connexion impossible : serveur injoignable, certificat du serveur non reconnu ou certificat d'administrateur refusé.` | Adresse, `--nom`, `--ac` oder Clientzertifikat falsch, oder Filterung im Netzwerk. |
| `le serveur est scellé ou indisponible : descellez-le d'abord.` | Befehl, der einen entsiegelten Server erfordert (`creer-compte`, `point-de-controle`…). |

Ein während eines Starts übergebener Anteil zählt nur für diesen Start. Nach einem Stopp beginnt
die Zählung wieder bei null.

## Verwaltungsverbindungen während der Versiegelung { #connexions-dadministration-pendant-le-scellement }

Das Audit-Protokoll wird erst bei der Entsiegelung geöffnet. Die vorher beobachteten Verbindungen
zum Verwaltungsport (erfolgreiche und fehlgeschlagene) werden in einer Warteschlange gehalten,
höchstens 256 Fehlschläge und 256 Erfolge, und bei der Entsiegelung eingetragen. Darüber hinaus
erhält das Protokoll das Ereignis `admin_events_dropped` mit der Zahl der verlorenen Ereignisse
(Version 2.2.0). Achten Sie darauf: Es ist ein Zeichen wiederholter Versuche am Verwaltungsport.

## Den Server stoppen { #arreter-le-serveur }

| Mittel | Wirkung |
| --- | --- |
| `hirzlad admin arreter $ADM` | Sauberer Stopp: Das Lauschen endet, die Verbindungen schließen ihre Anfrage ab, der Prozess beendet sich. Funktioniert auch bei versiegeltem Server. |
| `SIGTERM` oder `SIGINT` (`systemctl stop`, ++ctrl+c++) | Sofortiger Stopp. Jeder bestätigte Schreibvorgang liegt bereits auf der Festplatte; ein unvollständiger Datensatz wird beim nächsten Start abgeschnitten. |

Es wird kein Stopp-Ereignis im Audit-Protokoll eingetragen; der nächste Start trägt `log_resumed`
ein. In beiden Fällen startet der Server versiegelt neu.

!!! warning "Noch nicht verfügbar"
    Spezifiziert (ADR 0028), aber noch nicht programmiert: Siegel durch ein Hardwaremodul
    (HSM PKCS#11) oder durch ein TPM. Es gibt nur das Quorum-Siegel; `init` wählt immer dieses.

## Siehe auch { #voir-aussi }

- [`hirzlad` installieren und initialisieren](installer.md)
- [Referenz von `hirzlad admin`](reference.md)
- [ADR 0028, Server `hirzlad`](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0028-serveur-hirzlad.md) (auf Französisch)
