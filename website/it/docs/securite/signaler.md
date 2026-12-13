---
title: Segnalare una vulnerabilità
description: "Segnalare una vulnerabilità nel gestore di password Hirzla: segnalazione privata su GitHub o contact@hirzla.fr, tempi di risposta, versioni supportate."
---

# Segnalare una vulnerabilità

Questa pagina spiega come segnalare una vulnerabilità di sicurezza in Hirzla. In breve: non
pubblichi nulla, usi la segnalazione privata di GitHub o scriva a **contact@hirzla.fr** con
«Sécurité» nell'oggetto. Il progetto conferma la ricezione entro 3 giorni lavorativi. Il criterio
di riferimento è
[`SECURITY.md`](https://github.com/Phdhebde/Hirzla/blob/main/SECURITY.md).

## Come segnalare { #comment-signaler }

1. **Non apra un ticket pubblico** e non pubblichi la vulnerabilità prima della sua correzione.
2. Usi preferibilmente la
   [segnalazione privata di GitHub](https://github.com/Phdhebde/Hirzla/security/advisories/new)
   (scheda **Security** › **Report a vulnerability** del repository).
3. Senza un account GitHub, scriva a **contact@hirzla.fr**, con «Sécurité» nell'oggetto.
4. Indichi:
    - la versione di Hirzla (`hirzla --version`, o il nome del file installato);
    - il sistema operativo e la sua versione;
    - i passaggi per riprodurre il problema;
    - l'impatto che stima.

Il progetto conferma la ricezione entro **3 giorni lavorativi**.

!!! warning "Limitazione"
    Non è ancora possibile inviare un messaggio cifrato: la chiave GPG prevista a questo scopo
    non è pubblicata (solo la sua impronta figura in `SECURITY.md`). Se la Sua segnalazione è
    sensibile, preferisca la segnalazione privata di GitHub, e non alleghi segreti reali.

## Che cosa rientra nel perimetro { #ce-qui-entre-dans-le-perimetre }

Tutto ciò che permette:

- di leggere un segreto senza esserne autorizzati;
- di usurpare un ruolo;
- di falsificare il registro di audit;
- di far accettare una chiave pubblica non legittima;
- di far uscire una chiave dal nucleo.

I limiti già dichiarati (veda [Modello di minaccia e limiti](modele-de-menace.md)), ad esempio
una postazione compromessa mentre la cassaforte è aperta, non sono vulnerabilità di per sé. Un
modo per aggravarli o aggirarli lo è.

## Versioni supportate { #versions-prises-en-charge }

Solo l'**ultima versione pubblicata** riceve correzioni di sicurezza: la 2.2.0 a oggi. Aggiorni
prima di segnalare un problema, e verifichi che sia ancora presente (veda
[Aggiornare](../installer/mise-a-jour.md)).

Le applicazioni Android e iOS non fanno parte dei file pubblicati: non sono supportate a questo
titolo.

## Per un problema che non è una vulnerabilità { #pour-un-probleme-qui-nest-pas-une-faille }

Per una domanda, un difetto senza impatto sulla sicurezza o un suggerimento, scriva a
contact@hirzla.fr. Veda anche [Il progetto](../aide/projet.md).
