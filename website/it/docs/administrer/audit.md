---
title: Registro di audit e SIEM
description: Verificare il registro di audit concatenato e firmato di hirzlad, server del gestore di password Hirzla, ed esportarlo in CEF, JSON o syslog verso un SIEM.
---

# Registro di audit e SIEM

Questa pagina spiega cosa contiene il registro di audit di `hirzlad`, come verificarlo con
`hirzla-audit-verify` e come trasmetterne il contenuto a un SIEM.

## Il registro { #le-journal }

| Proprietà | Valore |
| --- | --- |
| File | `DATA/audit/server.log` (nella directory `--data`), creato al primo dissigillo |
| Concatenazione | Ogni voce porta l'hash SHA3-256 della precedente: una voce rimossa, inserita, spostata o modificata spezza la catena |
| Firma | Un punto di controllo firmato dalla chiave del server (firma ibrida ECDSA P-384 e ML-DSA-87) ogni 64 voci, e su richiesta (`hirzlad admin point-de-controle`) |
| Scrittura | Ogni voce viene scritta su disco prima della risposta alla postazione |
| Leggibilità | In chiaro, senza chiave: non contiene alcun segreto, ma metadati (indirizzi IP, identificativi di membri, dispositivi, armadietti e operazioni) |
| Disponibilità | Dalla versione 1.0.0 |

Il registro è leggibile anche con il server sigillato. Lo protegga come un dato personale:
dice chi si è connesso, da dove e quando.

## Eventi principali { #evenements-principaux }

| Codice | Evento | Quando |
| --- | --- | --- |
| 1 | `session_opened` | Un dispositivo si autentica (membro, dispositivo, indirizzo IP). |
| 2 | `session_closed` | La sua sessione termina. |
| 3 | `authentication_failed` | Un'autenticazione fallisce. Motivo: `bad_signature`, `unknown_device`, `revoked`, `bad_certificate` o `protocol`. |
| 10 | `operation_accepted` | Il server accetta un'operazione in un armadietto. Il tipo di un'operazione sui dati resta sigillato; è visibile solo quello di un'operazione di controllo. |
| 12 | `operation_quarantined` | Un'operazione concorrente a una rimozione finisce in quarantena. |
| 14 | `locker_pulled` | Un dispositivo scarica un armadietto. |
| 20, 21 | `role_granted`, `role_revoked` | Un ruolo viene assegnato o rimosso in un armadietto. |
| 22 | `locker_key_rotated` | La chiave di un armadietto viene rinnovata. |
| 23, 24 | `device_added`, `device_revoked` | Un dispositivo viene iscritto o revocato. |
| 25 | `quorum_changed` | Il quorum di un armadietto cambia. |
| 40, 41 | `admin_login`, `admin_login_failed` | Connessione alla porta di amministrazione, riuscita (identificativo derivato dal certificato client, indirizzo) o rifiutata. |
| 42 | `account_created` | `hirzlad admin creer-compte` crea un account. |
| 45 | `admin_events_dropped` | Alcune connessioni di amministrazione viste con il server sigillato non hanno potuto essere conservate (versione 2.2.0). |
| 50 | `log_started` | Prima voce del registro. |
| 51 | `log_resumed` | Ripresa dopo un riavvio; indica se un record incompleto è stato troncato. |

La versione 2.3.0 aggiunge `account_kind_set` (26), `org_policy_changed` (27) e il motivo di
fallimento `expired`. Il catalogo completo si trova in
[`docs/evenements.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/evenements.md)
(in francese).

Da sorvegliare in priorità: `admin_login_failed`, `admin_events_dropped`, le raffiche di
`authentication_failed` e qualsiasi `admin_login` inatteso.

!!! info "Prossima versione"

    **Rotazione** (ADR 0102). Oltre 64 MiB (opzione `--audit-file-max-mib`), il server chiude
    `server.log`, lo rinomina `audit/server-<data>-<identificativo>.log` e inizia un nuovo
    `server.log`, la cui prima voce nomina il precedente e la sua ultima testa. Le sequenze
    ripartono da 0. **Il server non elimina mai un file chiuso**: li copi fuori dal server, poi li
    elimini secondo la Sua durata di conservazione.

    **Fallimenti raggruppati.** Oltre 8 fallimenti in 10 minuti per una stessa sorgente o uno
    stesso dispositivo, i successivi sono contati in un unico evento:

    | Codice | Evento | Che cosa fare |
    | --- | --- | --- |
    | 4 | `authentication_failures_grouped` | Con `ip`: limiti o blocchi la sorgente sul firewall, oppure corregga la postazione. Con `device`: individui quel dispositivo, revocato o scaduto. Senza nessuno dei due: attacco da più di 256 sorgenti, filtri a monte. |
    | 46 | `admin_login_failures_grouped` | Sempre anomalo: la porta di amministrazione deve essere raggiungibile solo dalle postazioni di amministrazione. |

    Sorvegli anche lo spazio su disco della directory dei dati.

!!! warning "Limitazione"
    Alcuni tipi del catalogo non vengono mai emessi dal server: `operation_rejected` (11),
    `quarantine_resolved` (13), `decoy_triggered` (35), `account_disabled` (43),
    `policy_changed` (44), `audit_viewed` (52), `audit_exported` (53), `device_log_ingested` (54).
    Nessun evento segnala l'arresto del server.

## Ottenere la chiave di verifica del server { #obtenir-la-cle-de-verification-du-serveur }

`hirzla-audit-verify` verifica le firme con la chiave pubblica di verifica del server
(2.691 byte), passata a `--key`. Nessun comando la esporta: si trova in chiaro nell'intestazione
`hirzlad.seal`, sotto la chiave 6 della struttura CBOR. Il breve script Python seguente la
estrae; si limita a copiare dei byte.

```python
# extraire-cle.py: copia la chiave di verifica del server da hirzlad.seal
import sys
entete = open(sys.argv[1], "rb").read()
marque = b"\x06\x59\x0a\x83"  # chiave 6, stringa di byte di 2.691 byte
i = entete.find(marque)
if i < 0 or entete.find(marque, i + 1) >= 0:
    sys.exit("clé introuvable ou ambiguë")
open(sys.argv[2], "wb").write(entete[i + 4:i + 4 + 2691])
```

1. Copi `hirzlad.seal` fuori dal server, poi estragga la chiave:

    ```sh
    python3 -I extraire-cle.py hirzlad.seal cle-serveur.bin
    sha384sum cle-serveur.bin
    ```

2. Confronti il risultato di `sha384sum` con `server_key_fingerprint`, annotato
   all'inizializzazione, o con l'«Empreinte de la clé du serveur» di `hirzlad admin etat`.
   Devono essere identici. `hirzla-audit-verify` mostra questa impronta anche a ogni verifica.
3. Conservi `cle-serveur.bin` fuori dal server, insieme allo strumento di verifica.

## Verificare il registro { #verifier-le-journal }

```sh
hirzla-audit-verify --key cle-serveur.bin server.log
```

```text
Journal valide.
Journal          : 6142d1285629a806e2e092a066d35754
Gardien          : server
Empreinte de clé : 82d19af0…8410e9c
Séquences        : 0 à 6
Événements       : 7 visibles, 0 masqués
Points de contrôle : 2 (dernier : 6)
…
```

Codici di uscita: 0 registro valido, 1 registro non valido, 2 errore di utilizzo o di lettura.
Un rifiuto indica la sequenza in causa (`chaîne rompue à la séquence 12…`).

### Verificare una copia presa con il server in funzione { #verifier-une-copie-prise-serveur-en-marche }

Lo strumento richiede che il file termini con un punto di controllo firmato. Una copia del
registro di un server attivo termina in genere con voci non ancora firmate, e viene rifiutata
(`événements non couverts par un point de contrôle à partir de la séquence …`). Proceda così,
dalla postazione di amministrazione:

1. Faccia firmare un punto di controllo e lo conservi fuori dal server:

    ```sh
    hirzlad admin point-de-controle $ADM --sortie point-20261212.bin
    ```

2. Copi `audit/server.log` fuori dal server (ad esempio `ssh hote sudo cat …`).
3. Tronchi la copia subito dopo questo punto di controllo:

    ```python
    # couper.py: tronca una copia del registro dopo un punto di controllo noto
    import sys
    journal = open(sys.argv[1], "rb").read()
    point = open(sys.argv[2], "rb").read()
    i = journal.rfind(point)
    if i < 0:
        sys.exit("point de contrôle absent de cette copie")
    open(sys.argv[3], "wb").write(journal[:i + len(point)])
    ```

    ```sh
    python3 -I couper.py server.log point-20261212.bin extrait.log
    hirzla-audit-verify --key cle-serveur.bin --known-checkpoint point-20261212.bin extrait.log
    ```

Con `--known-checkpoint`, lo strumento verifica inoltre che il punto di controllo conservato
fuori dal server figuri effettivamente nel registro: un registro troncato o riscritto da allora
viene rifiutato (`la tête connue de la séquence … est absente`). Conservi i punti di controllo
successivi: l'opzione è ripetibile, e ogni punto di controllo passato deve ritrovarsi nel
registro.

!!! info "Prossima versione"

    `hirzla-audit-verify` accetta più registri, dal più vecchio al più recente, e verifica che
    ognuno continui il precedente. La serie viene rifiutata se manca un file intermedio.

    ```sh
    hirzla-audit-verify --key cle-serveur.bin server-*.log extrait.log
    ```

!!! note "Strumento 2.2.0 o precedente"
    Dalla versione 2.3.0, `--known-checkpoint` accetta così com'è il file scritto da
    `hirzlad admin point-de-controle`. Un `hirzla-audit-verify` 2.2.0 o precedente rifiuta i suoi
    primi due byte di involucro (`82 02`) con
    `Journal invalide : fichier mal formé ou non canonique.`: aggiorni lo strumento o rimuova
    questi due byte (`tail -c +3`).

## Esportare verso un SIEM { #exporter-vers-un-siem }

`hirzla-audit-verify --export` scrive il registro **sullo standard output**, solo dopo una
verifica riuscita (il riepilogo passa allora sullo standard error):

| Formato | Opzione | Contenuto |
| --- | --- | --- |
| JSON | `--export json` | Un oggetto per riga, con `seq`, `time`, `event`, `code`, `severity`, `fields`; i punti di controllo riportano la loro codifica completa (`cbor`), riutilizzabile con `--known-checkpoint` |
| CEF | `--export cef` | Una riga CEF (versione 0, produttore `Hirzla`) per voce e per punto di controllo |
| syslog | `--export syslog` | Messaggi RFC 5424, inquadrati secondo RFC 5425 (lunghezza in testa), facility 13; `--syslog-host` compila il campo HOSTNAME (`-` per impostazione predefinita) |
| Nativo | `--export native` | Il registro stesso, ricodificato (utile con `--scope-locker`) |

`--scope-locker ID` (ripetibile) conserva solo gli eventi di un armadietto; gli altri sono
mascherati, la catena resta verificabile. Utile per consegnare a un revisore la parte che lo
riguarda.

`hirzlad` stesso non invia nulla: l'esportazione è un'elaborazione offline, a lotti.

!!! warning "Non ancora disponibile"
    Specificato (ADR 0022) ma non ancora implementato: l'invio continuo del registro tramite
    syslog su TLS. Né `hirzlad` né `hirzla-audit-verify` aprono connessioni. L'identificativo
    dei dati strutturati dei messaggi syslog (`hirzla@32473`) è provvisorio.

??? example "Esempio: alimentare un SIEM tramite un file (da adattare)"
    Questo script viene eseguito sulla postazione di amministrazione, ad esempio ogni ora
    tramite un timer systemd o `cron`. Verifica il registro e aggiunge solo le voci nuove a un
    file JSON per righe, che l'agente del Suo SIEM (rsyslog `imfile`, Filebeat, Fluent Bit…)
    legge e trasmette tramite il proprio canale cifrato. Presuppone che `jq` sia installato.

    ```sh
    #!/bin/sh
    set -eu
    D=/srv/hirzla-audit
    A=/var/lib/hirzlad/audit
    T=$(date -u +%Y%m%dT%H%M%SZ)
    ADM="--serveur 10.0.0.10:7444 --nom hirzlad-admin.exemple.fr --ac $D/ac-admin.pem \
         --certificat $D/administrateur.pem --cle $D/administrateur.key"

    hirzlad admin point-de-controle $ADM --sortie "$D/points/$T.bin"
    ssh hirzlad-hote sudo cat "$A/server.log" > "$D/copies/$T.log"
    python3 -I "$D/couper.py" "$D/copies/$T.log" "$D/points/$T.bin" "$D/copies/$T.extrait"

    # File chiusi dalla rotazione: copiati una sola volta.
    for F in $(ssh hirzlad-hote sudo ls "$A"); do
        case "$F" in server-*.log) ;; *) continue ;; esac
        [ -e "$D/fermes/$F" ] && continue
        ssh hirzlad-hote sudo cat "$A/$F" > "$D/copies/$F.part"
        mv "$D/copies/$F.part" "$D/fermes/$F"
    done
    set -- "$D"/fermes/server-*.log
    [ -e "$1" ] || shift

    hirzla-audit-verify --key "$D/cle-serveur.bin" --known-checkpoint "$D/points/$T.bin" \
        --export json "$@" "$D/copies/$T.extrait" > "$D/copies/$T.jsonl" 2> "$D/copies/$T.resume"

    # Ultima sequenza già trasmessa, per registro.
    [ -e "$D/etat.json" ] || echo '{}' > "$D/etat.json"
    jq -c --slurpfile etat "$D/etat.json" \
        'select(.type == "entry" and .seq > ($etat[0][.log] // -1))' \
        "$D/copies/$T.jsonl" >> "$D/siem/hirzlad-audit.jsonl"
    jq -n --slurpfile etat "$D/etat.json" \
        'reduce (inputs | select(.type == "entry")) as $e ($etat[0]; .[$e.log] = $e.seq)' \
        "$D/copies/$T.jsonl" > "$D/etat.json.part"
    mv "$D/etat.json.part" "$D/etat.json"
    ```

    In caso di registro non valido, `hirzla-audit-verify` esce con il codice 1, non scrive
    nulla e lo script si arresta: tratti questo arresto come un avviso.

## Vedere anche { #voir-aussi }

- [Riferimento di `hirzla-audit-verify`](reference.md)
- [Limiti noti](limites.md): esportazione continua non implementata
- [ADR 0022, trasporto syslog TLS](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0022-transport-syslog-tls.md) (in francese)
