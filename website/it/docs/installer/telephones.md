---
title: Hirzla su un telefono
description: "App Android e iOS del gestore di password Hirzla: in sviluppo, escluse dalle versioni pubblicate, e procedura per sviluppatori."
---

# Hirzla su un telefono

Non esiste ancora un'app Hirzla pubblicata per telefono: né sull'App Store, né sul Play Store,
né tra i file delle versioni. Le app Android e iOS sono in sviluppo nel repository. Uno
sviluppatore può compilarle e installarle sul proprio telefono, secondo la procedura
riassunta di seguito.

!!! note "In sviluppo"
    Escluse dai file pubblicati: le app Android (ADR 0080) e iOS (ADR 0090) non fanno parte di
    alcuna versione pubblicata, 2.2.0 compresa. Sono escluse dalla configurazione destinata a
    una valutazione CSPN.

## Che cosa fanno le app oggi { #ce-que-font-les-applications-aujourdhui }

Secondo le note di rilascio dalla 2.0.0 alla 2.2.0, entrambe le app sanno creare e sbloccare
una cassaforte, elencare, mostrare e copiare i segreti, visualizzare i codici TOTP, modificare
un segreto, gestire più casseforti, collegarsi al Suo account in modalità Server e
sincronizzare. Android offre anche la compilazione automatica nelle altre app; iOS si sblocca
con Face ID.

!!! warning "Limitazione"
    Una build di rilascio del nucleo Android si rifiuta di avviarsi finché il controllo del
    certificato dell'app non è stato scritto, e la chiave di firma dell'APK non è ancora stata
    scelta (ADR 0083, allo stato «proposto»). Su iPhone, con un account Apple gratuito, l'app
    smette di aprirsi dopo 7 giorni se non viene reinstallata.

## Procedura per sviluppatori, in sintesi { #procedure-de-developpeur-en-resume }

Questa procedura è rivolta agli sviluppatori. Compila l'app dai sorgenti su una postazione,
poi la installa sul telefono collegato via USB. La versione completa si trova in
[`docs/installer-sur-un-telephone.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/installer-sur-un-telephone.md)
(in francese).

| | iPhone | Android |
| --- | --- | --- |
| Postazione | Mac con Xcode | Mac o Linux |
| Telefono | iOS 18 o superiore | Android 14 o superiore, arm64 |
| Strumenti | Rust, repository clonato, Xcode, `xcodegen`, ID Apple (team personale gratuito) | Rust, repository clonato, SDK e NDK Android 27.1.12297006, `cargo-ndk`, `tauri-cli` 2, JDK 17 o superiore |
| Preparare il telefono | «Autorizza» la postazione, poi Modalità sviluppatore | Opzioni sviluppatore, poi «Debug USB» |
| Comando | `HIRZLA_TEAM=ABCDE12345 apps/ios/scripts/install-iphone.sh` | `apps/mobile/scripts/install-android.sh` |
| Firma | Account Apple gratuito: da ripetere ogni 7 giorni | Chiave di debug della postazione |

Ogni script verifica prima la postazione e il telefono, e indica che cosa manca. Dopo la prima
installazione su un iPhone, approvi il Suo account sviluppatore in
**Impostazioni › Generali › VPN e gestione dispositivi**. Su Android, attivi la compilazione
automatica da Hirzla › Réglages › **Choisir Hirzla dans les réglages d'Android** (*Scegli
Hirzla nelle impostazioni di Android*).

### Aggiornare { #mettre-a-jour }

Esegua di nuovo lo stesso comando: le casseforti vengono conservate. Su Android, l'APK deve
essere firmato con la stessa chiave della versione installata.

### Che cosa cancella la cassaforte dal telefono { #ce-qui-efface-le-coffre-du-telephone }

La cassaforte vive nello spazio di archiviazione privato dell'app, escluso dai backup del
telefono. Viene eliminata quando:

- elimina o disinstalla l'app;
- cambia l'identificativo dell'app iPhone (`HIRZLA_BUNDLE_ID`);
- passa da un APK di sviluppo a un APK firmato con un'altra chiave: Android richiede di
  disinstallare prima.

Prima di una di queste operazioni, conservi un modo per ritrovare i Suoi segreti: un altro
dispositivo collegato allo stesso account (modalità Server), un'[esportazione di
armadietto](../utiliser/exporter-un-casier.md) o il [kit di recupero](../utiliser/recouvrement.md).

## Nel frattempo { #en-attendant }

Su un telefono, non è possibile usare Hirzla con una versione pubblicata. Per seguire
l'avanzamento, consulti [Stato delle funzioni](../decouvrir/fonctions.md) e
[Il progetto](../aide/projet.md).
