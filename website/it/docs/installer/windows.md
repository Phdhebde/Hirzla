---
title: Installare Hirzla su Windows
description: "Installare il gestore di password Hirzla su Windows 10 e 11 (x64) con il MSI: avviso SmartScreen, WebView2 offline, primo avvio."
---

# Installare Hirzla su Windows

Hirzla si installa su Windows 10 e Windows 11, con processore x64, tramite il file
`Hirzla_2.2.0_x64_fr-FR.msi`. Il programma di installazione non è firmato con un certificato
Authenticode: Windows SmartScreen mostra quindi un avviso, che può superare dopo aver
verificato il file.

## Prima di cominciare { #avant-de-commencer }

- Scarichi il MSI e `SHA256SUMS`, poi verifichi il checksum
  ([Scaricare](index.md#verifier-le-fichier-telecharge)).
- Servono i diritti di amministratore della postazione.
- Windows ARM64 non è supportato.

## Installare { #installer }

1. Faccia doppio clic su `Hirzla_2.2.0_x64_fr-FR.msi`.
2. Windows mostra «Windows ha protetto il PC». Faccia clic su **Ulteriori informazioni**,
   verifichi che il nome del file sia quello di cui ha controllato il checksum, poi faccia
   clic su **Esegui comunque**.
3. Segua la procedura guidata. Hirzla si installa in `C:\Program Files\Hirzla\` e compare nel
   menu Start.
4. Avvii **Hirzla** dal menu Start.

!!! warning "Limitazione"
    Il MSI non ha una firma Authenticode: il progetto non ha ancora ottenuto un certificato
    (ADR 0063). Hirzla verifica da sé i propri eseguibili: all'avvio, il nucleo controlla il
    manifesto firmato con la chiave dell'editore, e ciascun client controlla il nucleo. Un
    eseguibile sostituito viene rifiutato.

## WebView2 { #webview2 }

L'applicazione usa il motore WebView2 di Microsoft. Fa parte di Windows 11 e delle versioni di
Windows 10 aggiornate. Il programma di installazione non lo scarica e non lo include.

Su una postazione isolata che non lo ha, distribuisca prima il **WebView2 Runtime** nella
versione autonoma (offline) con i Suoi strumenti abituali, poi installi Hirzla. Senza
WebView2, l'applicazione non si apre; la riga di comando `hirzla` funziona comunque.

## Primo avvio { #premier-lancement }

L'applicazione avvia il nucleo, poi mostra la schermata **Bienvenue dans Hirzla**
(*Benvenuto in Hirzla*). Faccia clic su **Créer mon coffre** (*Crea la mia cassaforte*) e
scelga la Sua password principale. La cassaforte viene creata in
`%APPDATA%\Hirzla\coffre.hirzla`.

![Schermata «Bienvenue dans Hirzla» al primo avvio, con il pulsante «Créer mon coffre»](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Schermata «Bienvenue dans Hirzla» al primo avvio, con il pulsante «Créer mon coffre»](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Il seguito è descritto in [Primi passi](../utiliser/index.md).

## Windows Hello e chiave di sicurezza { #windows-hello-et-cle-de-securite }

Una volta creata la cassaforte, può sbloccarla con Windows Hello o con una chiave di sicurezza
FIDO2 (**Réglages › Sécurité › Déverrouillage** (*Impostazioni › Sicurezza › Sblocco*)).
Windows Hello si basa su una crittografia classica: è disattivato per impostazione predefinita
e si autorizza dopo un avviso. Il chip TPM non viene usato. Vedere
[Bloccare e sbloccare](../utiliser/deverrouillage.md).

## Riga di comando { #ligne-de-commande }

`hirzla.exe` viene installato in `C:\Program Files\Hirzla\`. Nulla nella configurazione del
programma di installazione aggiunge questa cartella al `PATH`: richiami il comando con il suo
percorso completo, oppure aggiunga Lei stesso la cartella. Vedere
[Riga di comando](../cli/index.md).

## Estensione del browser { #extension-de-navigateur }

Il MSI non registra l'host nativo dell'estensione: questo passaggio è manuale, con una chiave
di registro. Vedere [Estensione del browser](extension.md).

## Disinstallare { #desinstaller }

Vedere [Disinstallare Hirzla](desinstaller.md). La Sua cassaforte non viene eliminata dalla
disinstallazione.
