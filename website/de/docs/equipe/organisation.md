---
title: Kontotypen und Organisationsrichtlinie
description: "Kontotypen (intern, externer Dienstleister, Maschine) und signierte Organisationsrichtlinie von Hirzla im Server-Modus: nächste Version, nur per Kommandozeile."
---

# Kontotypen und Organisationsrichtlinie

Kontotypen und Organisationsrichtlinie ermöglichen es den Eigentümern einer Organisation, den an
ihren Server angebundenen Tresoren Regeln vorzuschreiben: maximale Sperrfrist, zulässige
Entsperrmethoden, Exportverbot, Ablaufdatum eines externen Dienstleisters. Diese Funktionen (ADR 0086,
Paket A) sind in **keiner veröffentlichten Version** enthalten: Es gibt sie im Entwicklungszweig,
nur auf der Kommandozeile.

!!! info "Nächste Version"
    Im Entwicklungszweig verfügbar, noch in keiner veröffentlichten Version (2.2.0).

Alles Folgende beschreibt diesen Zweig. Die Desktop-Anwendung hat **keinen Bildschirm** für diese
Funktionen: Sie zeigt nur die Ablehnungsmeldungen an, die sie auslösen. Der Versuch, eine
Richtlinie aus der Anwendung heraus vorzuschlagen, ergibt „Une politique d'organisation se
propose avec « hirzla organisation ».“ (*Eine Organisationsrichtlinie wird mit „hirzla
organisation“ vorgeschlagen.*)

## Kontotypen { #types-de-compte }

| Typ | Für wen | Besonderheiten |
| --- | --- | --- |
| Intern | Mitglied der Organisation, die den Server betreibt | Kein Ablaufdatum |
| Externer Dienstleister | Externe Person, befristeter Auftrag | Ablaufdatum möglich |
| Maschine | Automatischer Agent (Bastion Hornn, Rotation) | Ablaufdatum möglich; ein Arbeitsplatz weigert sich, ihm die Rolle Eigentümer oder Verwalter zu geben |

- Ein Konto ohne Typ wird als **externer Dienstleister ohne Ablaufdatum** behandelt, der strengste Typ.
- Der Typ wird von einem **Eigentümer der Organisation** festgelegt, nicht vom
  Serveradministrator: Dieser legt die Konten an (`hirzlad admin creer-compte`), wählt aber
  weder Typ noch Regel.
- **Ablaufdatum**: Nach diesem Datum lehnt der Server die Sitzungen des Kontos ab, und der Tresor
  seiner Geräte sperrt sich und lässt sich nicht mehr entsperren. Nur das Entfernen des Mitglieds
  aus seinen Schließfächern (der Schlüssel wird gewechselt) entzieht ihm tatsächlich den Zugriff:
  Das Ablaufdatum löscht nicht, was es bereits gelesen hat.

## Richtlinien-Schließfach { #casier-de-politique }

Typen und Richtlinie leben in einem **Richtlinien-Schließfach**: einem geteilten Schließfach ohne
Geheimnisse, dessen Eigentümer die der Organisation sind und in dem jedes Konto Leser ist.

1. Ein Eigentümer legt es mit `hirzla organisation creer-politique` an. Der Befehl zeigt seine
   Kennung und seinen **Fingerabdruck** an.
2. Der Serveradministrator registriert es ein einziges Mal:
   `hirzlad admin casier-de-politique --casier ID --empreinte EMPREINTE`.
3. Jeder Arbeitsplatz erhält es und **pinnt** es beim ersten Kontakt; ein später empfangenes
   anderes Richtlinien-Schließfach wird abgelehnt.
4. Jeder Benutzer vergleicht den Fingerabdruck über einen anderen Kanal mit einem Eigentümer oder
   dem Administrator und bestätigt ihn dann: `hirzla organisation confirmer EMPREINTE`.

## Regeln der Richtlinie { #regles-de-la-politique }

Eine Richtlinie legt Regeln pro Kontotyp fest. Sie wird von einem Eigentümer vorgeschlagen und
muss das Quorum der Eigentümer des Richtlinien-Schließfachs erreichen, wie die anderen
[Zustimmungen](accords.md).

| Schlüssel in der Datei | Regel | Werte |
| --- | --- | --- |
| `verrouillage_max` | Maximale Frist der automatischen Sperre | Sekunden, 30 bis 86 400 |
| `verrouillage_veille` | Sperre beim Ruhezustand vorgeschrieben | `oui` oder `non` |
| `verrouillage_session` | Sperre mit der Sitzung vorgeschrieben | `oui` oder `non` |
| `methodes` | Zulässige Entsperrmethoden | Liste aus `mot-de-passe`, `tpm`, `touchid`, `fido2`, `hello`, `kit`, `empreinte-android`, `poste` |
| `presse_papiers_max` | Maximale Frist bis zum Leeren der Zwischenablage | Sekunden, 5 bis 600 |
| `copie_entre_coffres` | Kopieren von Geheimnissen in einen anderen Tresor | `oui` oder `non` |
| `export` | Verschlüsselter Export eines Schließfachs | `oui` oder `non` |

- Für jede Einstellung wendet der Kern die strengere von Regel und lokaler Einstellung des
  Tresors an. Die lokale Einstellung wird nicht überschrieben: Sie wird wieder wirksam, wenn die
  Regel wegfällt.
- Master-Passwort und Wiederherstellungskit bleiben immer zulässig, damit eine Richtlinie einen
  Tresor nie unzugänglich macht.
- Ohne Richtlinie ist das Kopieren zwischen Tresoren untersagt; es gibt diese Funktion in Hirzla
  ohnehin noch nicht.
- Eine Richtlinie, die der Arbeitsplatz nicht lesen kann, hält den Tresor gesperrt: „La
  politique de l'organisation n'est pas lisible par cette version de Hirzla : le coffre reste
  fermé. Mettez Hirzla à jour.“ (*Die Organisationsrichtlinie ist für diese Version von
  Hirzla nicht lesbar: Der Tresor bleibt gesperrt. Aktualisieren Sie Hirzla.*)
- Eine von der Richtlinie abgelehnte Aktion zeigt „Refusé par la politique de l'organisation.“
  (*Von der Organisationsrichtlinie abgelehnt.*) an; ein abgelaufenes Konto „Votre compte a
  atteint son échéance : le coffre reste fermé. Demandez une prolongation à un propriétaire de
  l'organisation.“ (*Ihr Konto ist abgelaufen: Der Tresor bleibt gesperrt. Bitten Sie einen
  Eigentümer der Organisation um eine Verlängerung.*)
- Die Richtlinie gilt nur im Server-Modus. Im Self-Modus gibt es nur die lokalen Einstellungen.

Beispieldatei für `hirzla organisation proposer`:

```ini
# Regeln pro Kontotyp
[interne]
verrouillage_max = 900
presse_papiers_max = 30

[prestataire]
verrouillage_max = 300
verrouillage_veille = oui
verrouillage_session = oui
methodes = mot-de-passe, fido2, kit
export = non
```

## Befehle { #commandes }

| Befehl | Wirkung |
| --- | --- |
| `hirzla organisation politique` | Zeigt die auf diesen Tresor angewandte Richtlinie an: Kontotyp, Ablaufdatum, Richtlinien-Schließfach, Regeln, übernommene Einstellungen. |
| `hirzla organisation creer-politique` | Legt das Richtlinien-Schließfach an (einmalig) und zeigt Kennung und Fingerabdruck an. |
| `hirzla organisation confirmer EMPREINTE` | Bestätigt den außerhalb des Kanals verglichenen Fingerabdruck des Richtlinien-Schließfachs. |
| `hirzla organisation comptes` | Listet die Konten und ihre Typen auf (Eigentümer). |
| `hirzla organisation type MEMBRE interne\|prestataire\|machine [--echeance DATE]` | Gibt einem Konto seinen Typ. `DATE`: `AAAA-MM-JJ` (Tagesende, UTC) oder `AAAA-MM-JJTHH:MMZ`. |
| `hirzla organisation proposer FICHIER` | Bereitet eine Richtlinie vor und schreibt die Anfrage `hirzla-demande:…`, die andere Eigentümer signieren. |

Siehe [Server, Geräte, Zustimmungen](../cli/serveur.md).

## Kompatibilität { #compatibilite }

Sobald das Richtlinien-Schließfach registriert ist, erzeugt `hirzlad` Einladungslinks der
Version 2, die Hirzla 2.2.0 ablehnt. Der Administrator kann mit `hirzlad invitation --v1`
weiterhin einen Link der alten Version erzeugen.

## Einschränkungen { #limites }

!!! warning "Einschränkung"
    Die Richtlinie wird signiert und geprüft, aber angewandt wird sie vom Kern jedes
    Arbeitsplatzes: Sie ist eine Regel für ehrliche Clients, keine Sicherheitsgrenze. Ein
    veränderter Client ignoriert sie.

!!! warning "Noch nicht verfügbar"
    Spezifiziert (ADR 0084 und ADR 0086, Paket B), aber noch nicht programmiert: die
    Freigabegeräte und die Zustimmung eines anderen Geräts vor jeder Entsiegelung. Die Schlüssel
    `approbation`, `approbateur_distinct` und `grace_max` der Datei werden akzeptiert, aber nicht
    angewandt. Die Bildschirme „Organisation“ der Anwendung sind ebenfalls nicht programmiert.
