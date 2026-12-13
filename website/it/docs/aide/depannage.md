---
title: Risoluzione dei problemi
description: "Risoluzione dei problemi di Hirzla: SmartScreen, Gatekeeper, accesso negato dal nucleo, host nativo non trovato, Touch ID, FIDO2, server irraggiungibile."
---

# Risoluzione dei problemi

Questa pagina aiuta a risolvere i problemi più comuni di Hirzla 2.2.0 partendo dal messaggio esatto
visualizzato. L'applicazione è per ora in francese: i messaggi sono riportati nella forma originale,
seguiti dalla traduzione in italiano. Cercate il messaggio con ++ctrl+f++ nel browser. I messaggi
della riga di comando sono gli stessi, con l'iniziale minuscola e il prefisso `hirzla :`.

## Installazione { #installation }

### Windows: «Windows ha protetto il PC» { #windows-windows-a-protege-votre-ordinateur }

I programmi di installazione non sono firmati Authenticode: Windows SmartScreen mostra un avviso al
primo avvio del file MSI.

1. Verificate prima il file ([Verificare un download](../securite/verifier.md)).
2. Fate clic su **Ulteriori informazioni**, poi su **Esegui comunque**.

L'autenticità degli eseguibili installati viene poi controllata dal nucleo stesso, tramite il
manifesto dei client firmato con la chiave dell'editore.

### macOS: il pacchetto è bloccato da Gatekeeper { #macos-le-paquet-est-bloque-par-gatekeeper }

Il pacchetto `.pkg` non è firmato da Apple. Se macOS si rifiuta di aprirlo:

1. Fate clic su **OK** nell'avviso.
2. Aprite Impostazioni di Sistema › Privacy e sicurezza, poi fate clic su **Apri comunque**
   accanto al pacchetto Hirzla.
3. Avviate di nuovo il pacchetto.

Potete anche installarlo dalla riga di comando:
`sudo installer -pkg Hirzla_2.2.0_aarch64.pkg -target /`. A seconda della versione di macOS, il clic
destro › **Apri** potrebbe non bastare più. Vedere [Installare su macOS](../installer/macos.md).

!!! warning "Limitazione"
    Non installate Hirzla trascinando `Hirzla.app` in un'altra posizione: il pacchetto copia anche il
    manifesto dei client in `/Library/Application Support/Hirzla/`, senza il quale il nucleo si
    rifiuta di avviarsi. Sono supportati solo i Mac con chip Apple.

### Linux: dipendenze mancanti { #linux-dependances-manquantes }

Il pacchetto deb richiede `libudev1`, `libayatana-appindicator3-1`, `libwebkit2gtk-4.1-0` e
`libgtk-3-0`; serve glibc 2.34 o successiva. Installate il file con
`sudo apt install ./Hirzla_2.2.0_amd64.deb` (oppure `dnf install` per il pacchetto rpm), che risolve
le dipendenze. Su una distribuzione troppo vecchia, usate l'archivio della riga di comando.
Vedere [Installare su Linux](../installer/linux.md).

## Avvio e nucleo { #demarrage-et-noyau }

| Messaggio | Causa | Cosa fare |
| --- | --- | --- |
| «Accès refusé : cette application n'est pas autorisée à parler au noyau. Si Hirzla vient d'être mis à jour, le noyau de la version précédente tourne encore : fermez votre session ou redémarrez le poste. Sinon, réinstallez Hirzla.» (*Accesso negato: questa applicazione non è autorizzata a comunicare con il nucleo. Se Hirzla è appena stato aggiornato, il nucleo della versione precedente è ancora in esecuzione: chiudete la sessione o riavviate la postazione. Altrimenti, reinstallate Hirzla.*) | Subito dopo un aggiornamento, il vecchio nucleo è ancora in esecuzione; oppure un eseguibile è stato spostato, sostituito o mescolato con un'altra versione | Chiudete la sessione o riavviate. Se il messaggio persiste, reinstallate Hirzla da un file verificato. |
| «Le noyau Hirzla ne répond pas et n'a pas pu être démarré.» (*Il nucleo Hirzla non risponde e non è stato possibile avviarlo.*) (schermata «Le noyau ne répond pas», *Il nucleo non risponde*) | `hirzla-core` assente o rifiutato all'avvio | Fate clic su **Réessayer** (*Riprova*). Altrimenti, reinstallate: il nucleo deve trovarsi nella stessa cartella dell'applicazione. |
| «Le processus à l'écoute n'est pas le noyau Hirzla attendu, ou son point de connexion n'est pas réservé à votre compte. Rien ne lui a été envoyé.» (*Il processo in ascolto non è il nucleo Hirzla atteso, oppure il suo punto di connessione non è riservato al vostro account. Non gli è stato inviato nulla.*) | Il nucleo non corrisponde al manifesto dei client, oppure un altro processo occupa il suo punto di connessione | Reinstallate da un file verificato. Se il problema si ripresenta, trattatelo come un incidente di sicurezza. |
| `hirzla : la signature du noyau n'est pas reconnue (éditeur différent ou manifeste des clients non conforme) : connexion refusée, rien n'a été envoyé.` (*la firma del nucleo non è riconosciuta (editore diverso o manifesto dei client non conforme): connessione rifiutata, non è stato inviato nulla.*) | Il nucleo vicino non è firmato con la stessa chiave dell'editore | Non mescolate eseguibili di versioni o provenienze diverse. Reinstallate. |
| «Le noyau ne prend pas en charge cette version de l'application.» (*Il nucleo non supporta questa versione dell'applicazione.*) | Applicazione e nucleo di versioni diverse | Reinstallate la stessa versione di tutti i componenti. |
| «La connexion au noyau a été perdue. Redémarrez l'application pour la rétablir.» (*La connessione al nucleo è stata persa. Riavviate l'applicazione per ripristinarla.*) | Il nucleo si è arrestato | Riavviate l'applicazione. |
| «Le fichier de ce coffre est introuvable à l'emplacement inscrit.» (*Il file di questa cassaforte non si trova nella posizione registrata.*) | Il file della cassaforte è stato spostato o eliminato | Rimettete il file al suo posto, oppure ripristinate un backup. |

## Aprire la cassaforte { #ouvrir-le-coffre }

| Messaggio | Cosa fare |
| --- | --- |
| «Déverrouillage refusé : mot de passe incorrect, ou coffre altéré.» (*Sblocco rifiutato: password errata, oppure cassaforte alterata.*) | Controllate il layout della tastiera e l'avviso «Verrouillage des majuscules activé.» (*Bloc Maiusc attivo.*). |
| «Trop d'essais. Réessayez dans N s.» (*Troppi tentativi. Riprovate tra N s.*) | Dopo tre tentativi falliti, il nucleo impone un'attesa crescente, fino a 300 secondi. Il pulsante **Ouvrir** (*Apri*) mostra il conto alla rovescia. |
| «Le coffre a été verrouillé : inactivité, mise en veille ou verrouillage de la session.» (*La cassaforte è stata bloccata: inattività, sospensione o blocco della sessione.*) | Comportamento normale; regolate i tempi in **Réglages** (*Impostazioni*) › Sécurité › Coffre. |
| «Le coffre est corrompu ou a été modifié.» (*La cassaforte è danneggiata o è stata modificata.*) | Non modificate il file; ripristinate un backup. |

Password dimenticata: solo il [kit di recupero](../utiliser/recouvrement.md) riapre la cassaforte,
tramite il collegamento **Mot de passe perdu ? Ouvrir avec le kit de recouvrement** (*Password
persa? Apri con il kit di recupero*). Senza kit, nessuno può riaprire la cassaforte.

## Windows Hello, Touch ID, chiave FIDO2 { #windows-hello-touch-id-cle-fido2 }

| Messaggio o sintomo | Cosa fare |
| --- | --- |
| «Windows Hello et Touch ID sont désactivés par défaut. Autorisez-les dans Réglages › Déverrouillage, après avoir lu l'avertissement.» (*Windows Hello e Touch ID sono disattivati per impostazione predefinita. Autorizzateli in Impostazioni › Sblocco, dopo aver letto l'avviso.*) | Aprite **Réglages** › Sécurité › Déverrouillage, selezionate **Autoriser Windows Hello / Touch ID** (*Autorizza Windows Hello / Touch ID*), leggete l'avviso post-quantistico e confermate. |
| Touch ID sempre rifiutato, senza richiesta dell'impronta digitale | Difetto della versione 1.1.0, corretto nella 1.1.1. Aggiornate; i metodi già aggiunti restano validi. |
| In Windows 11, l'aggiunta di una chiave FIDO2 non riesce con «Si è verificato un problema durante la connessione con la passkey» | Difetto delle versioni 1.1.0 e 1.1.1, corretto nella 1.1.2. Aggiornate. |
| «Cette méthode n'est pas disponible sur ce poste : matériel absent, système trop ancien ou prise en charge non incluse.» (*Questo metodo non è disponibile su questa postazione: hardware assente, sistema troppo vecchio o supporto non incluso.*) | L'hardware non viene rilevato. Una chiave FIDO2 deve supportare l'estensione `hmac-secret`. |
| «La clé matérielle n'existe plus ou ne correspond plus (réinitialisée, empreintes modifiées, autre clé présentée). Ouvrez le coffre avec le mot de passe maître, retirez cette méthode puis ajoutez-la de nouveau.» (*La chiave hardware non esiste più o non corrisponde più (reimpostata, impronte modificate, presentata un'altra chiave). Aprite la cassaforte con la password principale, rimuovete questo metodo e aggiungetelo di nuovo.*) | Seguite il messaggio. Modificare le impronte di Touch ID o reimpostare Windows Hello invalida il metodo. |
| «Code PIN de la clé de sécurité requis ou incorrect.» (*PIN della chiave di sicurezza richiesto o errato.*) | Inserite il PIN della chiave in **Code PIN de la clé de sécurité** (*PIN della chiave di sicurezza*). |
| «La clé de sécurité est bloquée après trop de codes PIN erronés. Ouvrez le coffre avec le mot de passe maître.» (*La chiave di sicurezza è bloccata dopo troppi PIN errati. Aprite la cassaforte con la password principale.*) | Aprite con la password; sbloccate o reimpostate la chiave con lo strumento del produttore, poi aggiungetela di nuovo. |
| All'apertura viene proposto un solo metodo hardware | La schermata propone il primo metodo utilizzabile su questa postazione. Gli altri restano validi. |
| Una cassaforte legata alla postazione appare come «Méthode inconnue» (*Metodo sconosciuto*) in **Réglages** › Sécurité › Déverrouillage | Limitazione dell'applicazione 2.2.0: la cassaforte legata si gestisce dalla riga di comando (`hirzla methods`). Si apre normalmente con la password principale. Corretto nella prossima versione. |

In ogni caso, la password principale apre sempre la cassaforte.

## Estensione del browser { #extension-de-navigateur }

| Messaggio | Cosa fare |
| --- | --- |
| «L'hôte Hirzla n'est pas installé pour ce navigateur. Voir la notice d'installation de l'extension.» (*L'host Hirzla non è installato per questo browser. Vedere le istruzioni di installazione dell'estensione.*) | Il manifesto dell'host nativo manca o è errato. Vedere sotto. |
| «Le noyau Hirzla n'est pas démarré. Ouvrez le coffre avec l'application ou « hirzla unlock ».» (*Il nucleo Hirzla non è avviato. Aprite la cassaforte con l'applicazione o con «hirzla unlock».*) | Aprite la vostra cassaforte. |
| «Le coffre est verrouillé. Ouvrez-le avec l'application ou « hirzla unlock », puis rouvrez Hirzla.» (*La cassaforte è bloccata. Apritela con l'applicazione o con «hirzla unlock», poi riaprite Hirzla.*) | L'estensione non apre mai la cassaforte: apritela nell'applicazione, poi riaprite l'estensione. |
| «Ouvrez Hirzla sur ce poste.» (*Aprite Hirzla su questa postazione.*) | Il pulsante **Ouvrir Hirzla** (*Apri Hirzla*) porta in primo piano la finestra dell'applicazione, ma non la avvia. Avviate l'applicazione. |
| «Aucun identifiant enregistré pour ce site exact.» (*Nessuna credenziale salvata per questo sito esatto.*) | L'indirizzo salvato deve avere esattamente lo stesso nome host della pagina: né sottodominio, né dominio padre, né «www.» in più o in meno. Correggete gli indirizzi del segreto. |
| «Hirzla ne remplit que les pages servies en https.» (*Hirzla compila solo le pagine servite in https.*) | Comportamento voluto: nessuna pagina in `http` viene compilata. |
| «Remplissage refusé : le champ de mot de passe est masqué ou recouvert.» (*Compilazione rifiutata: il campo della password è nascosto o coperto.*) | Il campo deve essere visibile; scorrete la pagina o chiudete la finestra che lo copre. |
| «Remplissage refusé : seul le document principal de la page est rempli.» (*Compilazione rifiutata: viene compilato solo il documento principale della pagina.*) | Il modulo si trova in un riquadro incorporato: Hirzla non lo compila. Copiate la password dall'applicazione. |
| «Le processus à l'écoute n'est pas le noyau Hirzla attendu : connexion refusée.» (*Il processo in ascolto non è il nucleo Hirzla atteso: connessione rifiutata.*) | Vedere la sezione Avvio e nucleo. |
| «Un identifiant avec ce nom existe déjà pour ce site. Modifiez-le dans l'application.» (*Esiste già una credenziale con questo nome per questo sito. Modificatela nell'applicazione.*) | L'estensione non sostituisce mai una credenziale esistente. |
| L'estensione è scomparsa al riavvio di Firefox | È caricata come componente aggiuntivo temporaneo: ricaricatela da `about:debugging`. Non esiste ancora un pacchetto firmato da Mozilla. |

### L'host nativo non viene trovato { #lhote-natif-est-introuvable }

Nessun programma di installazione copia il manifesto dell'host nativo: occorre farlo a mano.
Verificate che:

1. Il file si chiami `hirzla.native_host.json` e si trovi nella cartella del browser interessato
   (in Windows: la chiave di registro
   `HKCU\Software\…\NativeMessagingHosts\hirzla.native_host` punta a esso).
2. Il suo campo `path` sia il percorso assoluto di `hirzla-native-host`: `C:\Program Files\Hirzla\hirzla-native-host.exe`,
   `/usr/bin/hirzla-native-host` o `/Applications/Hirzla.app/Contents/MacOS/hirzla-native-host`.
3. Per Chromium, Chrome, Edge o Brave, `allowed_origins` contenga l'identificativo attuale
   dell'estensione (`chrome://extensions`). Questo identificativo dipende dalla cartella da cui
   l'estensione è stata caricata: se è cambiato, aggiornate il manifesto.
4. Per Firefox, `allowed_extensions` contenga `extension@hirzla.invalid`.
5. Un browser installato tramite Snap o Flatpak in genere non può avviare l'host nativo: usate un
   pacchetto deb, rpm o quello dell'editore del browser.
6. `hirzla-native-host` resti nella stessa cartella di `hirzla-core`.

Le cartelle esatte per ogni browser si trovano in [Installare l'estensione](../installer/extension.md).

## Modalità Server { #mode-serveur }

| Messaggio | Causa | Cosa fare |
| --- | --- | --- |
| «Serveur injoignable, ou connexion sécurisée impossible. Vérifiez l'adresse et le réseau, puis réessayez. Vos secrets restent disponibles sur ce poste.» (*Server irraggiungibile, oppure connessione sicura impossibile. Verificate l'indirizzo e la rete, poi riprovate. I vostri segreti restano disponibili su questa postazione.*) | Indirizzo o porta errati (7443 per impostazione predefinita), firewall, certificato del server che non copre il nome usato, autorità di certificazione sbagliata, oppure server arrestato | Verificate l'indirizzo e la rete. Un server riavviato resta sigillato finché i suoi depositari non lo hanno dissigillato: avvisate l'amministratore se la situazione si prolunga. |
| «L'empreinte du serveur n'est pas encore confirmée : rien n'est envoyé au serveur avant. Comparez-la avec celle que vous a transmise l'administrateur, puis confirmez-la.» (*L'impronta del server non è ancora confermata: prima di allora non viene inviato nulla al server. Confrontatela con quella che vi ha trasmesso l'amministratore, poi confermatela.*) | Passaggio normale del collegamento | Ricopiate l'impronta trasmessa dall'amministratore, attraverso un canale diverso dalla rete. |
| «Empreinte inattendue : elle ne correspond pas à la clé présentée. Rien n'a été enregistré ni envoyé. Vérifiez l'empreinte auprès de son détenteur par un autre canal ; si elle est exacte, quelqu'un s'interpose peut-être entre vous et le serveur.» (*Impronta inattesa: non corrisponde alla chiave presentata. Non è stato salvato né inviato nulla. Verificate l'impronta con il suo titolare attraverso un altro canale; se è corretta, forse qualcuno si sta interponendo tra voi e il server.*) | Errore di battitura, oppure intercettazione | Verificate di nuovo l'impronta a voce. Se è corretta, non proseguite e avvisate il vostro team di sicurezza. |
| «Lien d'invitation non valide ou altéré. Demandez-le à nouveau à l'administrateur du serveur, ou saisissez l'adresse, l'autorité et l'empreinte séparément.» (*Link di invito non valido o alterato. Richiedetelo all'amministratore del server, oppure inserite separatamente l'indirizzo, l'autorità e l'impronta.*) | Link troncato o modificato | Seguite il messaggio. |
| «Le serveur refuse ce poste. Si votre compte n'existe pas encore, transmettez votre identité à son administrateur, puis synchronisez. Si ce poste a été révoqué depuis un autre de vos appareils, c'est définitif : il ne recevra plus rien.» (*Il server rifiuta questa postazione. Se il vostro account non esiste ancora, trasmettete la vostra identità al suo amministratore, poi sincronizzate. Se questa postazione è stata revocata da un altro dei vostri dispositivi, la revoca è definitiva: non riceverà più nulla.*) | Account non ancora creato, oppure postazione revocata | Trasmettete la vostra identità all'amministratore, oppure aggiungete questa postazione come nuovo dispositivo. |
| «Ce poste a été révoqué depuis un autre de vos appareils. Les casiers partagés en ont été effacés ; votre casier personnel est gardé. Pour les retrouver, ajoutez ce poste à votre compte comme un nouvel appareil.» (*Questa postazione è stata revocata da un altro dei vostri dispositivi. Gli armadietti condivisi ne sono stati cancellati; il vostro armadietto personale è conservato. Per ritrovarli, aggiungete questa postazione al vostro account come nuovo dispositivo.*) | Revoca ricevuta e verificata | Vedere [I vostri dispositivi](../equipe/appareils.md). |
| «Accès perdu : le serveur ne vous sert plus ce casier. Demandez l'accès à son propriétaire.» (*Accesso perso: il server non vi fornisce più questo armadietto. Chiedete l'accesso al suo proprietario.*) | Siete stati rimossi dall'armadietto | Chiedete l'accesso al proprietario. |
| «Registre des clés suspect : la clé de ce membre n'est pas prouvée par le registre de transparence, ou le serveur présente un registre incohérent. Le partage est suspendu. Prévenez votre administrateur de sécurité.» (*Registro delle chiavi sospetto: la chiave di questo membro non è provata dal registro di trasparenza, oppure il server presenta un registro incoerente. La condivisione è sospesa. Avvisate il vostro amministratore della sicurezza.*) (banner «Registre suspect : partage suspendu», *Registro sospetto: condivisione sospesa*) | Il registro di trasparenza presentato dal server è incoerente, oppure una chiave non vi è provata | I vostri armadietti restano leggibili e modificabili, ma non è possibile alcuna nuova condivisione. Lo stato non torna normale da solo: avvisate il vostro amministratore della sicurezza. |
| «Écritures gelées dans ce casier : une révocation annoncée par le registre des clés n'a pas été reçue depuis plus d'une heure. Synchronisez ; si le gel persiste, prévenez votre administrateur de sécurité. La lecture reste possible.» (*Scritture congelate in questo armadietto: una revoca annunciata dal registro delle chiavi non è stata ricevuta da più di un'ora. Sincronizzate; se il congelamento persiste, avvisate il vostro amministratore della sicurezza. La lettura resta possibile.*) | Manca una revoca annunciata | Sincronizzate. Il congelamento si scioglie da solo quando arriva la revoca. |
| «Accès refusé : votre rôle dans ce casier ne permet pas cette action, ou elle exige l'accord de plusieurs propriétaires.» (*Accesso negato: il vostro ruolo in questo armadietto non consente questa azione, oppure essa richiede l'approvazione di più proprietari.*) | Ruolo insufficiente, oppure quorum richiesto | Vedere [Approvazioni e quorum](../equipe/accords.md). |
| «Quota du serveur dépassé. Prévenez son administrateur.» (*Quota del server superata. Avvisate il suo amministratore.*) | Limite di archiviazione dell'armadietto raggiunto | Avvisate l'amministratore. |

Gli avvisi del registro di trasparenza sono descritti in dettaglio in
[Quarantena, congelamento, registro sospetto](../equipe/alertes.md).

## Linux { #linux }

- **La cassaforte non si blocca alla sospensione**: in Linux, la sospensione e il blocco della
  sessione vengono rilevati dall'applicazione desktop, che deve essere in esecuzione.
- **Chiudere la finestra arresta Hirzla**: senza area di notifica (GNOME senza estensione),
  chiudere la finestra blocca la cassaforte ed esce dall'applicazione. È voluto.
- **«Attention : la mémoire du noyau n'est pas verrouillée ; des secrets peuvent être écrits dans
  le fichier d'échange.»** (*Attenzione: la memoria del nucleo non è bloccata; dei segreti possono
  essere scritti nel file di swap.*) (mostrato da `hirzla status`): avviate il nucleo con un limite
  di memoria bloccata illimitato (`LimitMEMLOCK=infinity` in un'unità systemd) oppure cifrate il
  file di swap.
- **`hirzla : presse-papiers indisponible. Utilisez --stdout pour écrire le secret sur la sortie
  standard.`** (*appunti non disponibili. Usate --stdout per scrivere il segreto sullo standard
  output.*): la CLI non gestisce gli appunti in Wayland puro, ma solo in X11 o XWayland.
- **Nessun pulsante «Saisir dans une application…»** (*Digita in un'applicazione…*): la
  digitazione automatica richiede X11; non esiste in Wayland puro, né in macOS.

## Importazione { #import }

I messaggi di importazione sono spiegati in [Importare da CSV](../guides/migrer-csv.md#format-du-fichier)
e [Passare da KeePass a Hirzla](../guides/quitter-keepass.md#bases-acceptees).

## Segnalare un problema { #signaler-un-probleme }

- Un malfunzionamento: aprite un [ticket GitHub](https://github.com/Phdhebde/Hirzla/issues/new/choose)
  indicando la versione (`hirzla --version`, oppure **Réglages** › Sécurité › Coffre), il sistema
  e il messaggio esatto, senza alcun segreto.
- Una vulnerabilità: **non** aprite un ticket pubblico, vedere
  [Segnalare una vulnerabilità](../securite/signaler.md).
