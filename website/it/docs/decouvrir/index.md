---
title: Presentazione di Hirzla
description: "Hirzla, gestore di password open source e cassaforte post-quantistica: che cosa fa, a chi si rivolge, che cosa lo distingue e che cosa non è."
---

# Presentazione di Hirzla

Hirzla è una **cassaforte per password** libera e gratuita (licenza AGPL-3.0) per Windows,
macOS e Linux. Custodisce i Suoi segreti in un file cifrato sulla Sua postazione, con una
crittografia ibrida classica e post-quantistica, e funziona senza account né rete. Collegato a
un server `hirzlad` ospitato dalla Sua organizzazione, sincronizza e condivide armadietti senza
che il server possa leggere un solo segreto.

Versione attuale: **2.4.0** (23 dicembre 2026). Presentazione commerciale e contatti:
[hirzla.fr](https://hirzla.fr/it/).

![Home di Hirzla, cassaforte sbloccata: numero di segreti, schede «Per iniziare» e navigazione per armadietti e cartelle](/assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Home di Hirzla, cassaforte sbloccata: numero di segreti, schede «Per iniziare» e navigazione per armadietti e cartelle](/assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Che cosa custodisce Hirzla { #ce-que-hirzla-range }

| Tipo di segreto | Esempi |
| --- | --- |
| Password | Nome utente, password, indirizzi web, codice TOTP associato, etichette, note |
| Codice TOTP | Autenticazione a due fattori (RFC 6238), inserito tramite `otpauth://` o chiave base32 |
| Nota | Testo sigillato |
| Connessione SSH, connessione RDP | Host, porta, nome utente, dominio, host di salto, impronta dell'host |
| Chiave SSH | Chiave privata OpenSSH, mai restituita dal nucleo; chiave pubblica copiabile |
| Passkey | Creata e usata dall'estensione del browser; la chiave privata non lascia il nucleo |

I segreti si organizzano in **armadietti** (unità di cifratura e di condivisione) e, al loro
interno, in **cartelle**. Preferiti, ricerca, cronologia delle versioni e cestino sono
disponibili dalla 1.0.

## Che cosa fa Hirzla per Lei { #ce-que-hirzla-fait-pour-vous }

- **Genera** password, passphrase, codici PIN e valori secondo un modello, indicando
  l'entropia di ciascun valore.
- **Compila** le Sue credenziali in Firefox e nei browser Chromium, su richiesta, solo sul
  sito `https` esatto registrato.
- **Digita** un nome utente o una password in un'altra applicazione (Windows, Linux X11).
- **Importa** da KeePass (KDBX 3.1 e 4) e da un file CSV (KeePass, KeePassXC, Bitwarden,
  Firefox, Chrome, fogli di calcolo).
- **Si sblocca** con la password principale, Windows Hello, Touch ID o una chiave di sicurezza
  FIDO2, e si riapre con un **kit di recupero** se la password principale viene persa.
- **Condivide** armadietti in team, con sei ruoli, approvazioni a più persone e un registro di
  audit, in modalità Server.

Il dettaglio, versione per versione, si trova in [Stato delle funzioni](fonctions.md).

## Che cosa lo distingue { #ce-qui-le-distingue }

| Scelta | Che cosa cambia per Lei |
| --- | --- |
| Cifratura sulla postazione | I Suoi segreti vengono sigillati sul Suo computer prima di qualsiasi archiviazione o invio |
| Post-quantistico ibrido | ECDH P-384 + ML-KEM-1024 ed ECDSA P-384 + ML-DSA-87: un attaccante deve violare l'algoritmo classico **e** l'algoritmo post-quantistico |
| Server cieco | Il server non riceve né archivia alcun segreto in chiaro né alcuna chiave in grado di dissigillarne uno |
| Ruoli legati a chiavi | Avere un diritto significa detenere una chiave. L'amministratore del server non può concedersi un accesso |
| Nucleo isolato | Le chiavi vivono solo nel processo `hirzla-core`. L'applicazione, la riga di comando e l'estensione ricevono soltanto il segreto richiesto |
| Prima di tutto offline | Nessuna telemetria, né ricerca delle nuove versioni senza il Suo consenso (disattivata per impostazione predefinita). Un guasto del server non impedisce a nessuno di leggere la propria cassaforte |
| Software libero | Codice, formato della cassaforte, protocollo e modello di minaccia sono pubblici |

Per i dettagli: [Come Hirzla protegge i Suoi segreti](../securite/index.md) e
[Crittografia post-quantistica](../securite/cryptographie.md).

## Che cosa Hirzla non è { #ce-que-hirzla-nest-pas }

- **Non è un servizio online.** Non esistono né un account Hirzla né un cloud Hirzla. In
  modalità Server, il server è il Suo.
- **Non è un'app mobile pubblicata.** Le app Android e iOS sono in sviluppo e assenti dai
  file pubblicati (vedere [Hirzla su un telefono](../installer/telephones.md)).
- **Non è un prodotto certificato.** Hirzla è progettato secondo le raccomandazioni
  dell'ANSSI (l'agenzia nazionale francese per la cybersicurezza). Ad oggi non è né
  certificato né qualificato, e nessun audit di terze parti ha avuto luogo.
- **Non è una protezione contro una postazione compromessa.** Un software dannoso che
  controlla la Sua sessione mentre la cassaforte è sbloccata può leggere ciò che legge Lei.
  Vedere [Modello di minaccia e limiti](../securite/modele-de-menace.md).

## Approfondire { #aller-plus-loin }

- [Modalità Self e modalità Server](modes.md)
- [Sistemi supportati](plateformes.md)
- [Scaricare Hirzla](../installer/index.md)
