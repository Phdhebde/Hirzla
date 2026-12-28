---
title: Perché il post-quantistico adesso
description: "Perché un gestore di password post-quantistico già oggi: «raccogli ora, decifra dopo», ML-KEM-1024, cifratura ibrida."
---

# Perché il post-quantistico adesso

Un computer quantistico sufficientemente potente violerebbe gli algoritmi a chiave pubblica
usati ovunque oggi (RSA, curve ellittiche). Un attaccante può **raccogliere ora** dati cifrati
per **decifrarli dopo**, quando ne avrà i mezzi. Per questo Hirzla combina, per ogni operazione
a chiave pubblica che protegge i Suoi segreti, un algoritmo classico e un algoritmo
post-quantistico normalizzato dal NIST: ML-KEM-1024 per lo scambio di chiavi, ML-DSA-87 per la
firma. Occorre violarli entrambi.

## «Raccogli ora, decifra dopo» { #enregistrer-aujourdhui-dechiffrer-demain }

Nessuno sa dire quando esisterà un computer quantistico in grado di violare RSA o le curve
ellittiche, né se esisterà. Ma la domanda non è soltanto «quando»:

- i dati cifrati intercettati o rubati oggi possono essere **conservati** per anni;
- una password di amministrazione, una chiave di infrastruttura o un segreto aziendale resta
  spesso utile a lungo;
- cambiare algoritmo in un prodotto già distribuito richiede tempo: formato dei file,
  protocollo, parco macchine da aggiornare.

Un gestore di password che condivide segreti in team fa circolare chiavi cifrate a chiave
pubblica. È proprio ciò che un attaccante paziente ha interesse a conservare.

## Che cosa fa Hirzla { #ce-que-fait-hirzla }

### Cifratura ibrida { #chiffrement-hybride }

| Funzione | Classico | Post-quantistico | Combinazione |
| --- | --- | --- | --- |
| Scambio di chiavi (condivisione di un armadietto, esportazione, approvazioni) | ECDH P-384 | **ML-KEM-1024** (FIPS 203) | I due segreti, i due testi cifrati e la chiave del destinatario entrano in una derivazione HKDF-SHA-512: ritrovare la chiave richiede di violarli entrambi. |
| Firma (operazioni, ruoli, dispositivi, registro, aggiornamenti) | ECDSA P-384 | **ML-DSA-87** (FIPS 204) | Le due firme vengono sempre verificate e devono essere entrambe valide. |

ML-KEM-1024 e ML-DSA-87 sono le varianti con il livello di sicurezza più alto delle norme
FIPS 203 e FIPS 204 del NIST. Le primitive provengono dalla libreria AWS-LC, tramite
`aws-lc-rs`, e sono testate con i vettori ufficiali del NIST.

### Perché ibrido e non solo post-quantistico { #pourquoi-hybride-et-pas-seulement-post-quantique }

Gli algoritmi post-quantistici sono recenti. Una debolezza può ancora essere scoperta,
nell'algoritmo o in un'implementazione. Mantenendo accanto un algoritmo classico collaudato,
Hirzla resta almeno solido quanto un prodotto classico se l'algoritmo post-quantistico cedesse,
e protetto contro il computer quantistico se a cedere fosse quello classico. È l'approccio che
l'ANSSI (l'agenzia nazionale francese per la cybersicurezza) raccomanda per il periodo di
transizione.

### La cifratura simmetrica { #le-chiffrement-symetrique }

I Suoi segreti sono cifrati in **AES-256-GCM**, e la cassaforte locale è protetta dalla Sua
password principale elaborata da **Argon2id**. Questi meccanismi simmetrici non sono minacciati
allo stesso modo: l'algoritmo di Grover dimezza, in bit, il margine di una chiave simmetrica, e
una chiave di 256 bit conserva un margine ampio. La cassaforte e l'esportazione di un
armadietto resistono quindi a un avversario quantistico perché sono simmetriche a 256 bit, non
grazie all'ibrido.

## Ciò che non è post-quantistico { #ce-qui-nest-pas-post-quantique }

Hirzla lo dichiara invece di nasconderlo:

| Elemento | Algoritmo | Perché |
| --- | --- | --- |
| Windows Hello | RSA | Imposto dal sistema. Disattivato per impostazione predefinita; da autorizzare esplicitamente dopo un avviso. |
| Touch ID | ECDH P-256 con la Secure Enclave | Imposto dall'hardware Apple. Disattivato per impostazione predefinita, stesso avviso. |
| Passkey | ES256 o Ed25519 | Imposto dai siti e dalla norma WebAuthn. Disattivato per impostazione predefinita nell'estensione. |
| Codici TOTP | HMAC-SHA-1, SHA-256 o SHA-512 | Imposto dai siti (eccezione dichiarata, ADR 0010). |
| Canale TLS verso `hirzlad` | P-384 + ML-KEM-1024 | Ibrido. Dalla versione 2.4.0; con una postazione o un server meno recente, la connessione usa X25519 + ML-KEM-768. Il contenuto è comunque già cifrato end-to-end in ML-KEM-1024 ibrido. |
| Certificato TLS del server | firma classica | Compensato: l'identità del server si basa sulla sua chiave ibrida, fissata (pinning) e legata alla sessione. |

!!! warning "Limitazione"
    Se autorizza Windows Hello o Touch ID, un avversario quantistico che avesse ottenuto la
    chiave pubblica corrispondente e una copia del file della cassaforte potrebbe sbloccarla.
    Una chiave FIDO2 (`hmac-secret`, simmetrica) non presenta questo rischio. La password
    principale resta sempre valida.

L'algoritmo SLH-DSA, previsto a complemento per alcune firme radice, non viene usato: non è
disponibile nella libreria scelta.

## E in modalità Self, senza server? { #et-en-mode-self-sans-serveur }

In modalità Self, nulla circola in rete: il rischio «raccogli ora» riguarda soprattutto una
copia del file della cassaforte o di un'esportazione di armadietto, protette da una cifratura
simmetrica a 256 bit e dalla Sua password. La qualità della
[password principale](mot-de-passe-maitre.md) conta allora più dell'ibrido.

## Che cosa non significa { #ce-que-cela-ne-veut-pas-dire }

- Hirzla non è né certificato né qualificato, e nessun audit di terze parti ha avuto luogo. È
  progettato secondo le raccomandazioni dell'ANSSI.
- Il post-quantistico protegge la cifratura, non una postazione compromessa: un software
  dannoso presente mentre la cassaforte è sbloccata legge ciò che legge Lei.

I dettagli sugli algoritmi, sulla gerarchia delle chiavi e sui test si trovano in
[Crittografia post-quantistica](../securite/cryptographie.md).
