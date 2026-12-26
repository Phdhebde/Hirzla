---
title: Crittografia post-quantistica
description: "Crittografia di Hirzla 2.4.0: ML-KEM-1024 e ML-DSA-87 ibridi con P-384, AES-256-GCM, Argon2id, TLS SecP384r1MLKEM1024, e ciò che resta classico."
---

# Crittografia post-quantistica

Questa pagina descrive la crittografia effettivamente usata da Hirzla 2.4.0: ogni primitiva, il
suo uso, la sua libreria e i suoi limiti. In sintesi: ogni definizione delle chiavi e ogni firma
che proteggono dati Hirzla sono **ibride**, una primitiva classica (P-384) e una primitiva
post-quantistica normalizzata (ML-KEM-1024, FIPS 203; ML-DSA-87, FIPS 204), e occorre violarle
entrambe per attaccare. Alcuni meccanismi imposti da terzi restano classici; sono elencati più
sotto.

Nessun algoritmo è scritto dal team: Hirzla assembla primitive di librerie esistenti. La
specifica completa si trova in
[`docs/crypto.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md) (in francese).

## Suite V1 { #suite-v1 }

Tutti gli oggetti cifrati o firmati riportano l'identificativo di suite `0x0001` (suite V1).
Salvo indicazione contraria, le primitive provengono da **AWS-LC**, tramite la libreria Rust
`aws-lc-rs` 1.19.

| Funzione | Primitiva | Uso in Hirzla | Libreria | Riferimento |
| --- | --- | --- | --- | --- |
| Definizione delle chiavi | ECDH P-384 + ML-KEM-1024, combinati con HKDF-SHA-512 | Involucro delle chiavi di armadietto per ogni dispositivo, esportazione di armadietti, posta delle approvazioni | `aws-lc-rs` | FIPS 203, SP 800-56A |
| Firma | ECDSA P-384 (SHA-384) + ML-DSA-87 (variante pura, contesto vuoto, firma con casualità) | Operazioni, certificati di dispositivo, assegnazioni di ruolo, teste del registro, manifesto dei client, pacchetti di aggiornamento, parti di recupero | `aws-lc-rs` | FIPS 204, FIPS 186-5 |
| Cifratura autenticata | AES-256-GCM, nonce a 96 bit generato dalla libreria, dati associati obbligatori | Ogni versione di segreto, sigillatura della cassaforte locale | `aws-lc-rs` | SP 800-38D |
| Involucro di chiave | AES-256-KW con padding | Chiave dei dati sotto la chiave di armadietto, chiave del dispositivo sotto ogni metodo di sblocco | `aws-lc-rs` | RFC 5649 |
| Derivazione | HKDF-SHA-512, sale obbligatorio, contesto tipizzato (`hirzla/v1/…`) | Tutte le chiavi derivate | `aws-lc-rs` | RFC 5869 |
| Hash | SHA-384, SHA-512; SHA3-256 | Registro di trasparenza e impronte; catena del registro di audit | `aws-lc-rs` | FIPS 180-4, FIPS 202 |
| Password | Argon2id v1.3 | Password principale, password di esportazione di armadietto | RustCrypto `argon2` 0.6 | RFC 9106 |
| Condivisione di segreto | Shamir su GF(2^8), frammenti firmati in modo ibrido | Kit di recupero, sigillo di `hirzlad` | `vsss-rs` 6.0.1 | (nessuna norma) |
| Confronto a tempo costante | `verify_slices_are_equal` | Tag, impronte, valori segreti | `aws-lc-rs` | |

Ogni firma è preceduta da un'etichetta di dominio (una per ruolo di chiave): una firma prodotta
per un uso non può essere riprodotta per un altro. Il chiamante non fornisce mai il nonce. Un
errore di decifratura non dice perché è fallita.

!!! note "SLH-DSA"
    La specifica prevede SLH-DSA-SHA2-256s (FIPS 205) **in aggiunta** alla firma ibrida per le
    radici e le versioni. `aws-lc-rs` 1.19 non lo espone: oggi non viene usato.

## Il combinatore ibrido { #le-combinateur-hybride }

I due segreti condivisi vengono combinati così:

```text
ss = HKDF-SHA-512(
  ikm  = ss_ecdh || ss_mlkem,
  salt = "hirzla/kem/v1",
  info = suite_id || ct_ecdh || ct_mlkem || pk_destinataire || contexte )
```

L'output è di 32 byte. I due segreti, i due testi cifrati e la chiave pubblica del destinatario
entrano nella derivazione: ritrovare la chiave presuppone di violare sia ECDH P-384 sia
ML-KEM-1024.

Sul lato firma, le due componenti vengono **sempre** verificate, e la firma è accettata solo se
entrambe sono valide. Una firma ML-DSA-87 valida accompagnata da una firma ECDSA errata viene
rifiutata, e viceversa.

## Password principale: Argon2id { #mot-de-passe-maitre-argon2id }

| Parametro | Valore |
| --- | --- |
| Limiti accettati | Memoria da 64 MiB a 4 GiB, da 3 a 64 passaggi, parallelismo da 1 a 16, sale di 32 byte; qualsiasi valore fuori dai limiti viene rifiutato prima del calcolo |
| Calibrazione alla creazione della cassaforte | Durata mirata di circa 1 secondo sulla postazione; memoria limitata a 1 GiB; parallelismo pari al numero di core, compreso tra 1 e 4. La calibrazione parte dal minimo, raddoppia la memoria, poi aggiunge passaggi |
| Preparazione della password | Normalizzazione Unicode NFC, cancellazione dopo l'uso |
| Freno ai tentativi | 3 errori liberi, poi un'attesa che raddoppia a ogni errore, fino a 300 s |
| Esportazione di armadietto | Costo fisso: 256 MiB, 3 passaggi, parallelismo 4 |

I parametri scelti vengono scritti nell'intestazione della cassaforte e riutilizzati a ogni
apertura. Non sostituiscono una password robusta (veda
[Scegliere una password principale](../guides/mot-de-passe-maitre.md)).

## Gerarchia delle chiavi { #hierarchie-des-cles }

1. **Chiave del dispositivo** (`DeviceKey`): 32 byte casuali, propri di un file di cassaforte.
   È incapsulata separatamente da ciascun metodo di sblocco (password, kit di recupero, chiave
   FIDO2, Windows Hello, Touch ID). Una chiave derivata da essa sigilla tutto il contenuto
   locale della cassaforte.
2. **Chiave di membro**: coppia di firma ibrida. Firma solo i certificati e le revoche dei
   dispositivi, e il profilo del membro.
3. **Coppie del dispositivo**: una coppia di scambio (ML-KEM-1024 + P-384) e una coppia di
   firma (ML-DSA-87 + P-384), certificate dalla chiave di membro e sigillate nella cassaforte.
4. **Chiave di armadietto**: una per armadietto e per epoca. È incapsulata in modo ibrido per ogni
   dispositivo non revocato di ogni lettore. Cambia alla rimozione di un membro o di un
   dispositivo.
5. **Chiave dei dati**: una per versione di segreto, incapsulata in AES-KW sotto la chiave di
   armadietto.
6. **Lato server**: una chiave radice AES-256, suddivisa con Shamir tra `t` depositari su `n`,
   protegge una chiave di archiviazione (seconda sigillatura di ogni record) e la chiave di
   firma del server.

I dati associati di ogni cifratura legano l'armadietto, l'identificativo del blocco, l'autore,
il suo rango e l'epoca: un blocco spostato o riprodotto non si decifra.

!!! warning "Limitazione"
    Senza [cassaforte legata alla postazione](#coffre-lie-au-poste), la chiave del dispositivo
    **non** è custodita da un chip: la sola password principale apre una copia del file, su
    qualsiasi macchina. La protezione di una cassaforte copiata si basa allora su Argon2id e
    sulla robustezza della password. Anche una chiave FIDO2 registrata apre una copia altrove
    (è voluto), con la chiave fisica e il suo PIN.

### Cassaforte legata alla postazione { #coffre-lie-au-poste }

Dalla 2.1.0, una cassaforte può essere legata alla postazione (metodo di tipo 8): la chiave di
sblocco dipende sia da Argon2id sia da un materiale custodito dalla Secure Enclave. La sola
password non apre più una copia del file altrove, e il kit di recupero diventa l'unico ricorso
se la postazione scompare. La cassaforte passa allora al formato 4.

!!! warning "Limitazione"
    La cassaforte legata alla postazione è disponibile solo su macOS (Mac con chip Apple, unica
    architettura Mac pubblicata), e solo da riga di comando (`hirzla methods bind`). Né Windows
    né Linux.

## Il canale TLS tra la postazione e il server { #le-canal-tls-entre-le-poste-et-le-serveur }

| Parametro | Valore |
| --- | --- |
| Libreria | `rustls` 0.23 con il provider AWS-LC |
| Versione | Solo TLS 1.3 (niente TLS 1.2) |
| Scambio di chiavi | `SecP384r1MLKEM1024` (P-384 + ML-KEM-1024) per primo; `X25519MLKEM768` (X25519 + ML-KEM-768) ancora accettato; nessun gruppo solo classico |
| Certificato del server | Firma **classica**, emessa dall'autorità di certificazione del sito |
| Autenticazione effettiva | Chiave ibrida del server, fissata al collegamento; firme ibride del server e del dispositivo legate alla sessione TLS tramite l'exporter `EXPORTER-hirzla-v1-auth` |

**Dalla versione 2.4.0**, una postazione e un server aggiornati negoziano P-384 + ML-KEM-1024
(`SecP384r1MLKEM1024`), il profilo della suite di Hirzla. Il gruppo `X25519MLKEM768`, l'unico
disponibile fino alla versione 2.3.0, resta accettato per le postazioni e i server non ancora
aggiornati: una connessione con uno di essi usa ML-KEM-768 (categoria 3 del NIST). In entrambi i
casi, il contenuto che attraversa questo canale è già cifrato end-to-end in ML-KEM-1024 ibrido. Il
canale protegge solo i metadati.

## Che cosa non è post-quantistico { #ce-qui-nest-pas-post-quantique }

| Meccanismo | Algoritmo | Perché | Conseguenza |
| --- | --- | --- | --- |
| Sblocco con Windows Hello | Firma RSA 2048 | Unico meccanismo offerto dal sistema | Un avversario che ha letto la chiave pubblica durante una sessione aperta, e che disporrà di un computer quantistico, potrà aprire una copia della cassaforte presa quel giorno. **Disattivato per impostazione predefinita**, aggiunta rifiutata senza accettazione esplicita del rischio |
| Sblocco con Touch ID | ECDH P-256 con la Secure Enclave | Unico meccanismo offerto dal sistema | Stesso rischio, stessa impostazione predefinita |
| Passkey | ES256 (ECDSA P-256) o Ed25519 | Imposto da WebAuthn e dal sito | Un avversario quantistico otterrebbe l'accesso al sito, non alla cassaforte. Funzione disattivata per impostazione predefinita nell'estensione |
| Codici TOTP | HMAC-SHA-1, SHA-256 o SHA-512 | Imposto dal sito (RFC 6238) | Simmetrico: nessun rischio quantistico rilevante per la cassaforte |
| Certificato TLS del server | Firma dell'autorità del sito | Ecosistema TLS | Compensato dalle firme ibride legate alla sessione |
| Importazione KeePass | AES, ChaCha20, Salsa20, HMAC-SHA-256 | Formato di KeePass | Serve solo a leggere un database KeePass, mai a sigillare una cassaforte Hirzla |

Lo sblocco con chiave FIDO2 (`hmac-secret`) è simmetrico e non ha il rischio di Windows Hello e
Touch ID. Veda [Bloccare e sbloccare](../utiliser/deverrouillage.md).

!!! note "Cassaforte, esportazione e backup: simmetrici"
    Il file della cassaforte, un'esportazione di armadietto e una copia di backup non contengono
    alcuna chiave pubblica: sono protetti da AES-256 e Argon2id. Un algoritmo simmetrico con
    chiave a 256 bit è considerato robusto di fronte a un computer quantistico. La loro
    resistenza non deriva quindi dall'ibrido, ma dalla lunghezza della chiave e dalla forza
    della password.

## Librerie e stato della loro valutazione { #bibliotheques-et-etat-de-leur-evaluation }

| Libreria | Ruolo | Stato |
| --- | --- | --- |
| AWS-LC (`aws-lc-rs` 1.19) | Tutte le primitive tranne Argon2id e Shamir | Compilata **senza** la sua modalità FIPS. AWS-LC dispone di un modulo validato FIPS 140-3, ma Hirzla non usa questa variante: non ci si può avvalere di tale validazione |
| RustCrypto `argon2` 0.6 | Argon2id | **Nessun audit pubblicato**. Coperto dal vettore della RFC 9106 e da un test incrociato con l'implementazione C di riferimento |
| `vsss-rs` 6.0.1 | Condivisione di Shamir | **Nessun audit pubblicato** (non è una libreria RustCrypto). Coperto da test basati su proprietà, un test del χ² e un test di tempo costante di tipo dudect; parti autenticate da firma ibrida |
| `rustls` 0.23 | TLS 1.3 | Provider AWS-LC |

Tutte le versioni sono fissate in `Cargo.lock` e controllate da `cargo deny`.

## Agilità { #agilite }

Ogni oggetto cifrato o firmato riporta il proprio identificativo di suite su due byte. Una suite
può essere vietata in scrittura pur restando leggibile, il tempo necessario a ricifrare i dati
in background. Se una delle primitive della suite V1 venisse violata, l'altra metà dell'ibrido
continuerebbe a proteggere i dati durante il passaggio a una nuova suite.

Perché questa scelta oggi: [Perché il post-quantistico ora](../guides/post-quantique.md).
