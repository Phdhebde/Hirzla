---
title: Zustimmungen und Quorum
description: "Entfernen eines Eigentümers oder Quorumänderung in einem geteilten Hirzla-Schließfach von mehreren Eigentümern freigeben: vorbereiten, signieren."
---

# Zustimmungen und Quorum

In einem geteilten Schließfach verlangen Aktionen, die einem Eigentümer sein Schließfach
entziehen könnten, die signierte Zustimmung mehrerer Eigentümer: das **Quorum**. Ein einzelner
kompromittierter Arbeitsplatz kann die anderen Eigentümer daher nicht verdrängen. Anfragen und
Zustimmungen reisen versiegelt über den Server, der sie weder lesen noch signieren kann; jeder
Arbeitsplatz prüft jede Signatur. Verfügbar seit Version 1.0.0 (ADR 0044 und 0070).

## Aktionen, die eine Zustimmung verlangen { #les-actions-qui-exigent-un-accord }

| Aktion | Zustimmung erforderlich |
| --- | --- |
| Einen Eigentümer mit **höherem Dienstalter** als Sie im Schließfach entfernen | Ja |
| Die Rolle eines Eigentümers mit höherem Dienstalter als Sie ändern | Ja |
| Das Quorum des Schließfachs ändern | Ja, nach dem geltenden Quorum |
| Einen Eigentümer mit geringerem Dienstalter entfernen oder seine Rolle ändern | Nein: Der Dienstältere handelt allein |
| Jede andere Aktion (ein Mitglied hinzufügen, die Rolle eines Nicht-Eigentümers ändern…) | Nein |

## Das Quorum { #le-quorum }

- Das Quorum ist die Anzahl der Eigentümer, die der Aktion zustimmen müssen, **Sie
  eingeschlossen**. Es beträgt standardmäßig **2** und lässt sich pro Schließfach von 2 bis 16
  einstellen.
- Eine Zustimmung kann nur von einem **anderen Eigentümer** des Schließfachs kommen, der weder
  der Antragsteller noch das betroffene Mitglied ist.
- Bei nur zwei Eigentümern kann der dienstjüngere den dienstälteren daher nicht entfernen: Es
  braucht einen dritten Eigentümer, der signiert.
- Der Mitgliederbereich nennt das geltende Quorum: „Quorum: N Eigentümer müssen zustimmen, um einen dienstälteren Eigentümer zu entfernen, seine Rolle oder das Quorum zu ändern.“

## Eine Anfrage vorbereiten { #preparer-une-demande }

1. Öffnen Sie das Schließfach, dann **Mitglieder und Rollen**.
2. Klicken Sie in der Zeile des betroffenen Eigentümers auf **Zustimmung zum Entfernen anfragen…** oder **Zustimmung zur Rollenänderung anfragen…** (sie erscheinen, wenn die Aktion eine
   Zustimmung verlangt; **Entfernen** ist dann ausgegraut, mit Begründung). Für das
   Quorum klicken Sie auf **Quorum ändern…** und geben das **Neues Quorum (zustimmungspflichtige Eigentümer)** ein.
3. Klicken Sie unter **Zustimmung der Eigentümer anfragen** auf **Anfrage vorbereiten**.

![Bereich „Membres“: Das Entfernen eines dienstälteren Eigentümers verlangt eine Zustimmung](/assets/captures/membres-accord-requis-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Bereich „Membres“: Das Entfernen eines dienstälteren Eigentümers verlangt eine Zustimmung](/assets/captures/membres-accord-requis-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Die Anwendung zeigt „Anfrage vorbereitet: 1 Zustimmung von N (Ihre).“ an, dann, wie sie versendet wird:

- „Sie wurde über den Server an die anderen Eigentümer gesendet.“;
- oder, wenn der Server nicht erreichbar ist, „elle partira à la prochaine synchronisation“
  (*sie wird bei der nächsten Synchronisierung gesendet*);
- oder, bei einem Fehler, die Aufforderung, sie per Kopie zu übermitteln (Schaltfläche
  **Anfrage kopieren**).

![Anfrage vorbereitet und über den Server an die anderen Eigentümer gesendet](/assets/captures/demande-preparee-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Anfrage vorbereitet und über den Server an die anderen Eigentümer gesendet](/assets/captures/demande-preparee-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Das betroffene Mitglied wird vom Server nicht benachrichtigt.

## Eine empfangene Anfrage prüfen und signieren { #examiner-et-signer-une-demande-recue }

Anfragen treffen bei der Synchronisierung ein, unter **Server › Zustimmungen zwischen Eigentümern ›
Zu prüfende Anfragen**.
Jede nennt das Schließfach, die Aktion, „Angefragt von…“ mit dem
Fingerabdruck des Antragstellers und das „Betroffenes Mitglied“.

![Zu prüfende Anfragen in der Ansicht „Serveur“](/assets/captures/demandes-a-examiner-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Zu prüfende Anfragen in der Ansicht „Serveur“](/assets/captures/demandes-a-examiner-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

1. **Prüfen Sie mündlich** beim Antragsteller, dass die Anfrage wirklich von ihm stammt: Rufen
   Sie ihn an oder treffen Sie ihn.
2. Klicken Sie auf **Prüfen und signieren**, lesen Sie die Aktion erneut
   und bestätigen Sie dann. Die Anwendung meldet „Zustimmung signiert und über den Server an … zurückgesendet.“
   (*Zustimmung signiert und über den Server an … zurückgesendet.*)
3. Zum Ablehnen klicken Sie auf **Ablehnen**: Der Antragsteller wird vom Server über
   Ihre Ablehnung informiert.

![Prüfung einer Anfrage vor der Signatur](/assets/captures/examiner-une-demande-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Prüfung einer Anfrage vor der Signatur](/assets/captures/examiner-une-demande-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Ihre Zustimmung wird mit dem Schlüssel Ihres Arbeitsplatzes signiert und gilt nur für diese
Anfrage. Sind Sie das betroffene Mitglied oder nicht mehr Eigentümer des Schließfachs, erscheint
die Anfrage ohne Signaturschaltfläche.

## Ihre Anfrage verfolgen und anwenden { #suivre-et-appliquer-votre-demande }

**Server › Zustimmungen zwischen Eigentümern › Ihre Anfragen** listet Ihre laufenden
Anfragen auf:

- „Es fehlen N Zustimmungen“, solange das Quorum nicht
  erreicht ist, dann „Quorum erreicht“;
- „Abgelehnt von …“, wenn ein Eigentümer abgelehnt hat;
- den Versandstatus („Gesendet …“, „Noch nicht über den Server gesendet“, „Wartet auf Versand: Der Server ist nicht erreichbar“);
- die Schaltflächen **Anfrage kopieren**, **Senden** oder **Erneut senden**, **Anwenden** und **Verwerfen**.

Wenn das Quorum erreicht ist:

1. Klicken Sie auf **Anwenden** und bestätigen Sie dann. Die Operation wird von Ihrem
   Arbeitsplatz mit den gesammelten Zustimmungen signiert und sofort an den Server gesendet.
2. Die Anwendung meldet „Anfrage mit den Zustimmungen der Eigentümer angewendet.“

![„Ihre Anfragen“: Quorum erreicht, die Anfrage kann angewandt werden](/assets/captures/accords-quorum-atteint-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![„Ihre Anfragen“: Quorum erreicht, die Anfrage kann angewandt werden](/assets/captures/accords-quorum-atteint-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

**Verwerfen** verwirft die Anfrage und die bereits gesammelten Zustimmungen. Eine Anfrage läuft
nicht ab; der Server bewahrt die Zustimmungspost höchstens 30 Tage auf.

## Per Kopie austauschen, ohne Umweg über den Server { #echanger-par-copie-sans-passer-par-le-serveur }

Anfragen und Zustimmungen sind auch Texte, die Sie auf anderem Weg übermitteln können
(Messenger, USB-Stick). Klappen Sie **Per Kopie austauschen, ohne den Server** auf:

| Schritt | Wer | Wo |
| --- | --- | --- |
| Anfrage kopieren | Antragsteller | **Anfrage kopieren**: ein Text, der mit `hirzla-demande:` beginnt |
| Signieren | Anderer Eigentümer | **Erhaltene Anfrage signieren…** › die **Erhaltene Anfrage** einfügen › **Prüfen** (Schließfach, Aktion, Antragsteller, betroffenes Mitglied) › **Signieren** › **Zustimmung kopieren** |
| Zustimmung zurückgeben | Anderer Eigentümer | Ein Text, der mit `hirzla-accord:` beginnt, an den Antragsteller zurückgesendet |
| Zustimmung hinzufügen | Antragsteller | In **Erhaltene Zustimmung hinzufügen** einfügen › **Zustimmung hinzufügen**, dann **Anwenden** |

![Dialog „Zustimmungsanfrage signieren“ nach der Prüfung](/assets/captures/signer-une-demande-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Dialog „Zustimmungsanfrage signieren“ nach der Prüfung](/assets/captures/signer-une-demande-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Signierte Zustimmung, an den Antragsteller zurückzugeben](/assets/captures/accord-signe-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Signierte Zustimmung, an den Antragsteller zurückzugeben](/assets/captures/accord-signe-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Eine veränderte Zustimmung, eine von einem Nicht-Eigentümer signierte, eine bereits gezählte oder
eine für eine andere Anfrage bestimmte Zustimmung wird abgelehnt: „Accord refusé : …“
(*Zustimmung abgelehnt: …*).

## Per Kommandozeile { #en-ligne-de-commande }

```sh
hirzla accord preparer Atelier retrait MEMBRE      # oder: role MEMBRE ROLE, quorum 3
hirzla accord envoyer ID
hirzla accord recues                               # zu prüfende Anfragen
hirzla accord repondre ID accepter                 # oder refuser
hirzla accord liste Atelier
hirzla accord appliquer ID
hirzla accord voir 'hirzla-demande:…'              # per Kopie
hirzla accord signer 'hirzla-demande:…'
hirzla accord ajouter 'hirzla-accord:…'
hirzla accord annuler ID
```

`accord signer` signiert ohne Bestätigungsabfrage: Prüfen Sie zuerst mit `accord voir`. Siehe
[Server, Geräte, Zustimmungen](../cli/serveur.md).

!!! info "Nächste Version"
    Im Entwicklungszweig verfügbar, noch in keiner veröffentlichten Version (2.2.0).

Im Entwicklungszweig wird auch eine Organisationsrichtlinie durch Zustimmungen von Eigentümern
freigegeben. Siehe [Kontotypen und Organisationsrichtlinie](organisation.md).
