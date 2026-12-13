/**
 * Frequently asked questions of the showcase, in Italian (/it/domande-frequenti/).
 * Translation of fr.ts: same themes, same ids (anchors), same facts and the same reserves.
 *
 * `a` is the direct answer, plain text. `detail` is plain text with simple inline HTML only.
 * Documentation links are written as https://docs.hirzla.fr/<French path>/ and rewritten by
 * the page with `docs()`. Showcase links go through `href()` (French page while the Italian
 * one does not exist); guide links fall back to the French guide while it is not translated.
 *
 * Vocabulary: docs/traduction.md. Checked against release v2.2.0 on 2026-12-12.
 */
import { href } from '../../i18n/routes';
import type { FaqTheme } from './types';

const DOCS = 'https://docs.hirzla.fr';
const GH = 'https://github.com/Phdhebde/Hirzla';
const FR = '(in francese)';

const IT_GUIDES = new Set(
  Object.keys(import.meta.glob('/src/content/guides/it/*.md', { query: '?raw', import: 'default' }))
    .map((f) => f.replace(/^.*\/([^/]+)\.md$/, '$1')),
);
/** Italian guide when it exists, French guide otherwise. */
function guide(it: string, fr: string): string {
  return IT_GUIDES.has(it) ? `/it/guide/${it}/` : `/guides/${fr}/`;
}

export const FAQ: FaqTheme[] = [
  {
    id: 'choisir',
    theme: 'Scegliere',
    items: [
      {
        id: 'qu-est-ce-que-hirzla',
        q: 'Che cos’è Hirzla?',
        a: 'Hirzla è un gestore di password libero e gratuito per Windows, macOS e Linux, che cifra i Suoi segreti sulla Sua postazione con una crittografia ibrida classica e post-quantistica. Funziona da solo, senza account né server, oppure collegato a un server self-hosted che non può leggere alcun segreto.',
        detail: 'Conserva password, note, codici TOTP, passkey, connessioni SSH e RDP e file allegati, suddivisi in armadietti. L’unico processo che detiene le chiavi è il <strong>nucleo</strong> <code>hirzla-core</code>; l’applicazione, l’estensione del browser e la riga di comando ricevono solo il segreto richiesto.',
        link: { href: `${DOCS}/decouvrir/`, label: 'Scoprire Hirzla nella documentazione' },
      },
      {
        id: 'hirzla-est-il-gratuit',
        q: 'Hirzla è gratuito?',
        a: 'Sì. Hirzla è gratuito per tutti, privati, aziende e pubbliche amministrazioni, senza abbonamento, senza account e senza versione a pagamento.',
        detail: 'Anche il server <code>hirzlad</code>, l’estensione e la riga di comando sono gratuiti. Non esiste un’edizione «enterprise» con funzioni riservate.',
        link: { href: href('licence', 'it'), label: 'Licenza e condizioni d’uso' },
      },
      {
        id: 'hirzla-est-il-open-source',
        q: 'Hirzla è open source?',
        a: 'Sì. Tutto il codice di Hirzla, applicazione, nucleo, server, estensione e riga di comando, è pubblicato su GitHub con la licenza libera AGPL-3.0-or-later.',
        detail: `Le specifiche del formato della cassaforte, del protocollo di sincronizzazione e della crittografia sono pubblicate nello stesso repository, insieme al <a href="${GH}/blob/main/docs/modele-de-menace.md">modello di minaccia</a> ${FR} e alle decisioni di architettura.`,
        link: { href: href('openSource', 'it'), label: 'Un gestore di password open source' },
      },
      {
        id: 'systemes-pris-en-charge',
        q: 'Su quali sistemi funziona Hirzla?',
        a: 'L’applicazione funziona su Windows 10 e 11 (x64), su macOS 11 e versioni successive con Mac con chip Apple, e su Linux x86-64 con pacchetti deb e rpm. Il server hirzlad funziona su Linux x86-64.',
        detail: 'L’estensione funziona con Firefox 128 e versioni successive e con i browser Chromium: Chrome, Edge, Brave. La riga di comando <code>hirzla</code> è fornita per i tre sistemi. La pagina di ogni versione elenca i file effettivamente pubblicati.',
        link: { href: href('telecharger', 'it'), label: 'Scaricare Hirzla' },
      },
      {
        id: 'mac-intel',
        q: 'Hirzla funziona su un Mac con processore Intel?',
        a: 'No. L’unico programma di installazione per macOS pubblicato, Hirzla_<version>_aarch64.pkg, è destinato ai Mac con chip Apple (M1 e successivi).',
        detail: 'L’installazione avviene tramite questo pacchetto oppure con Homebrew: <code>brew tap hirzla/hirzla</code>, <code>brew trust hirzla/hirzla</code>, poi <code>brew install --cask hirzla</code>.',
        link: { href: `${DOCS}/installer/macos/`, label: 'Installare Hirzla su macOS' },
      },
      {
        id: 'applications-mobiles',
        q: 'Esiste un’app per Android o iPhone?',
        a: 'Non ancora. Le app per Android e iOS sono in sviluppo e non sono ancora pubblicate: non è disponibile alcun file né alcuna scheda negli store.',
        detail: 'Hirzla non offre nemmeno un’interfaccia web. Oggi si usa sul computer, con l’applicazione, l’estensione del browser o la riga di comando.',
        link: { href: href('comparatif', 'it'), label: 'Confronto con gli altri gestori' },
      },
      {
        id: 'faut-il-internet',
        q: 'Hirzla ha bisogno di Internet?',
        a: 'No. Hirzla si installa, si usa e si aggiorna su una postazione senza rete, e non apre alcuna connessione che Lei non abbia configurato.',
        detail: 'La modalità Server si collega soltanto al server della Sua organizzazione. L’applicazione desktop può cercare le nuove versioni, ma questa funzione è disattivata per impostazione predefinita: nulla esce dalla postazione finché Lei, o la Sua organizzazione, non la attiva.',
        link: { href: href('horsLigne', 'it'), label: 'Un gestore di password offline' },
      },
      {
        id: 'faut-il-un-compte',
        q: 'Bisogna creare un account?',
        a: 'No. In modalità Self non esistono né account né server: la Sua cassaforte è un file cifrato sulla Sua postazione.',
        detail: 'In modalità Server è l’amministratore della Sua organizzazione a registrare il Suo account sul server dell’organizzazione. Nessun account viene mai creato presso l’editore di Hirzla.',
        link: { href: `${DOCS}/decouvrir/modes/`, label: 'Le modalità Self e Server' },
      },
      {
        id: 'difference-keepass',
        q: 'Che differenza c’è con KeePass o KeePassXC?',
        a: 'Come KeePass, Hirzla è libero, gratuito e mantiene una cassaforte locale utilizzabile offline. In più offre una crittografia ibrida post-quantistica, un nucleo isolato che da solo custodisce le chiavi e una modalità Server per condividere armadietti con ruoli e un registro di audit.',
        detail: 'Hirzla importa direttamente i database KeePass e KeePassXC in formato KDBX 3.1 e 4. Dalla parte di KeePass ci sono la sua lunga storia, i numerosi plugin e le versioni per dispositivi mobili.',
        link: { href: href('alternativeKeepass', 'it'), label: 'Hirzla, alternativa a KeePass' },
      },
      {
        id: 'difference-bitwarden',
        q: 'Che differenza c’è con Bitwarden o Vaultwarden?',
        a: 'Come Bitwarden, Hirzla offre un server self-hosted e la condivisione in team. Hirzla funziona però anche senza alcun server, cifra end-to-end in modo ibrido post-quantistico e affida i diritti alle chiavi: il server non può concedere un accesso.',
        detail: 'Dalla parte di Bitwarden ci sono app mobili pubblicate, un’interfaccia web, estensioni negli store e audit esterni pubblicati, che Hirzla a oggi non ha.',
        link: { href: href('comparatif', 'it'), label: 'Confronto dettagliato' },
      },
      {
        id: 'importer-depuis-un-autre-gestionnaire',
        q: 'Posso importare le mie password da un altro gestore?',
        a: 'Sì. Hirzla importa direttamente un database KeePass o KeePassXC in formato KDBX 3.1 o 4, e le esportazioni CSV di KeePass, KeePassXC, Bitwarden, Firefox e Chrome.',
        detail: 'Il database KDBX viene decifrato nel nucleo, senza file intermedi. Un’esportazione CSV, invece, lascia un file in chiaro sul disco: lo elimini dopo l’importazione.',
        link: { href: guide('migrare-a-hirzla', 'migrer-vers-hirzla'), label: 'Guida: migrare a Hirzla' },
      },
      {
        id: 'totp-et-cles-d-acces',
        q: 'Hirzla gestisce i codici TOTP e le passkey?',
        a: 'Sì. Hirzla genera i codici TOTP per l’autenticazione a due fattori, e la sua estensione crea e utilizza passkey WebAuthn la cui chiave privata non lascia mai il nucleo.',
        detail: 'La modalità <strong>Passkey</strong> dell’estensione è disattivata per impostazione predefinita; una volta attivata, ogni creazione o accesso si conferma in una finestra di Hirzla. I TOTP importati da KeePass vengono mantenuti.',
        link: { href: guide('totp-e-passkey', 'totp-et-passkeys'), label: 'Guida: TOTP e passkey' },
      },
    ],
  },
  {
    id: 'securite',
    theme: 'Sicurezza',
    items: [
      {
        id: 'mot-de-passe-maitre-oublie',
        q: 'Che cosa succede se dimentico la password principale?',
        a: 'Nessuno può reimpostarla, perché non è memorizzata da nessuna parte. Lei riapre la cassaforte con il Suo kit di recupero, se ne ha creato uno; senza password principale né kit, la cassaforte è definitivamente illeggibile.',
        detail: 'Il kit di recupero suddivide una chiave di emergenza in frammenti (condivisione del segreto di Shamir): Lei sceglie quanti frammenti sono sufficienti, ad esempio tre su cinque, e li affida a persone di fiducia. Anche una chiave FIDO2 o Windows Hello aggiunta apre la cassaforte, ma non sostituisce il kit.',
        link: { href: `${DOCS}/utiliser/recouvrement/`, label: 'Backup e recupero' },
      },
      {
        id: 'certifie-anssi',
        q: 'Hirzla è certificato dall’ANSSI?',
        a: 'No. Hirzla è progettato secondo le raccomandazioni dell’ANSSI (l’agenzia nazionale francese per la cybersicurezza). Né certificato né qualificato a oggi.',
        detail: 'È in preparazione un dossier di valutazione CSPN (la certificazione di sicurezza di primo livello dell’ANSSI): è un obiettivo, non un risultato. Hirzla non rivendica la conformità ad alcuno standard.',
        link: { href: href('securite', 'it'), label: 'La sicurezza di Hirzla' },
      },
      {
        id: 'audite',
        q: 'Hirzla è stato sottoposto ad audit?',
        a: 'Non ancora da parte di un soggetto terzo indipendente. Il codice, le specifiche e il modello di minaccia sono pubblici per consentirne la revisione.',
        detail: 'Le primitive sono verificate con i vettori di test ufficiali (NIST ACVP e CAVP, Wycheproof, RFC 9106), con test incrociati con RustCrypto e con diciassette obiettivi di fuzzing.',
        link: { href: href('securite', 'it'), label: 'Che cosa viene verificato, e come' },
      },
      {
        id: 'cryptographie-maison',
        q: 'Hirzla usa una crittografia sviluppata in proprio?',
        a: 'No. Hirzla non implementa da sé alcun algoritmo crittografico: assembla le primitive di librerie riconosciute, AWS-LC (tramite aws-lc-rs) e RustCrypto.',
        detail: `Argon2id proviene dalla libreria RustCrypto <code>argon2</code> e la condivisione di Shamir da <code>vsss-rs</code>. I dettagli sono in <a href="${GH}/blob/main/docs/crypto.md">docs/crypto.md</a> ${FR}.`,
        link: { href: href('postQuantique', 'it'), label: 'La crittografia di Hirzla' },
      },
      {
        id: 'windows-hello-touch-id-fido2',
        q: 'Posso aprire Hirzla con Windows Hello, Touch ID o una chiave FIDO2?',
        a: 'Sì, dalla versione 1.1.0. Una chiave di sicurezza FIDO2 compatibile con hmac-secret si aggiunge direttamente; Windows Hello e Touch ID sono disattivati per impostazione predefinita e si abilitano dopo un avviso.',
        detail: 'Windows Hello e Touch ID si basano su una crittografia classica: un aggressore che in futuro disponesse di un computer quantistico potrebbe aprire una copia della cassaforte sottratta oggi. Le chiavi FIDO2 non presentano questo rischio. La password principale resta sempre valida.',
        link: { href: `${DOCS}/utiliser/deverrouillage/`, label: 'Aprire con Windows Hello, Touch ID o una chiave di sicurezza' },
      },
      {
        id: 'extension-navigateur-sure',
        q: 'L’estensione del browser può compilare le mie password su un sito falso?',
        a: 'No. L’estensione compila un identificativo solo sull’origine esatta registrata con esso, in https, e solo quando Lei lo richiede.',
        detail: 'È il nucleo, non l’estensione, a confrontare l’origine: un dominio simile o un indirizzo in <code>http</code> non riceve nulla. La compilazione si avvia con un clic sull’icona o con <code>Alt+Maiusc+H</code>. L’estensione non memorizza alcun segreto e non apre mai la cassaforte.',
        link: { href: `${DOCS}/installer/extension/`, label: 'Installare l’estensione del browser' },
      },
      {
        id: 'ou-sont-les-cles',
        q: 'Dove sono custodite le chiavi di cifratura?',
        a: 'Solo nel nucleo hirzla-core, un processo separato dall’interfaccia. L’applicazione, l’estensione e la riga di comando ricevono solo il segreto richiesto, tramite un canale locale autenticato.',
        detail: 'Il nucleo verifica la firma di ogni client prima di rispondergli, e ogni client verifica il nucleo. La cassaforte si blocca dopo un periodo di inattività, alla sospensione e al blocco della sessione; gli appunti vengono svuotati dopo una copia.',
        link: { href: `${DOCS}/decouvrir/fonctionnement/`, label: 'Come funziona Hirzla' },
      },
      {
        id: 'signaler-une-vulnerabilite',
        q: 'Come si segnala una vulnerabilità?',
        a: 'Tramite la segnalazione privata di GitHub, mai con una segnalazione pubblica. Indichi la versione, il sistema, i passaggi per riprodurla e l’impatto stimato.',
        detail: 'La conferma di ricezione viene inviata entro 3 giorni lavorativi. Solo l’ultima versione pubblicata riceve correzioni di sicurezza: verifichi il problema su di essa prima di segnalarlo.',
        link: { href: href('signaler', 'it'), label: 'Segnalare una vulnerabilità' },
      },
    ],
  },
  {
    id: 'post-quantique',
    theme: 'Post-quantistico',
    items: [
      {
        id: 'qu-est-ce-que-le-post-quantique',
        q: 'Che cosa significa «post-quantistico» per un gestore di password?',
        a: 'Significa che la cifratura è progettata per resistere anche a un futuro computer quantistico, che violerebbe gli algoritmi a chiave pubblica usati oggi (RSA, curve ellittiche).',
        detail: 'Hirzla combina algoritmi classici e algoritmi post-quantistici standardizzati dal NIST nel 2024: ML-KEM (FIPS 203) per definire le chiavi e ML-DSA (FIPS 204) per firmare.',
        link: { href: href('postQuantique', 'it'), label: 'La cifratura post-quantistica di Hirzla' },
      },
      {
        id: 'enregistrer-maintenant-dechiffrer-plus-tard',
        q: 'Che cos’è «raccogli ora, decifra dopo»?',
        a: 'È l’attacco che consiste nel copiare oggi dati cifrati per decifrarli il giorno in cui un computer quantistico ne sarà capace. Una password o un segreto di infrastruttura può conservare il suo valore per anni: va protetto fin da subito.',
        detail: 'In inglese si parla di <em>harvest now, decrypt later</em>. È la minaccia principale a cui risponde la crittografia ibrida di Hirzla, sulla cassaforte, sui backup e sulla condivisione.',
        link: { href: guide('computer-quantistici-e-password', 'ordinateur-quantique-et-mots-de-passe'), label: 'Guida: computer quantistici e password' },
      },
      {
        id: 'pourquoi-hybride',
        q: 'Perché una cifratura «ibrida»?',
        a: 'Perché bisogna violare entrambi gli algoritmi per arrivare ai Suoi segreti. Se l’algoritmo post-quantistico, più recente, rivelasse una debolezza, l’algoritmo classico continuerebbe a proteggere; se un computer quantistico violasse quello classico, il post-quantistico reggerebbe.',
        detail: 'I due segreti definiti vengono combinati con HKDF-SHA-512, e una firma è valida solo se entrambe le firme risultano verificate. È l’approccio raccomandato dall’ANSSI per la transizione post-quantistica.',
        link: { href: `${DOCS}/decouvrir/post-quantique/`, label: 'Che cosa significa ibrido' },
      },
      {
        id: 'quels-algorithmes',
        q: 'Quali algoritmi usa Hirzla?',
        a: 'ECDH P-384 combinato con ML-KEM-1024 per definire le chiavi, ECDSA P-384 combinato con ML-DSA-87 per firmare, AES-256-GCM per cifrare ogni segreto e Argon2id per la password principale.',
        detail: 'A questi si aggiungono AES-256-KW con padding (RFC 5649) per incapsulare le chiavi, HKDF-SHA-512 (RFC 5869) per derivarle, SHA-384 e SHA-512, e SHA3-256 per il registro di audit. Ogni oggetto riporta l’identificativo della propria suite (<code>SuiteId</code>), il che consente di cambiare algoritmi in futuro.',
        link: { href: href('postQuantique', 'it'), label: 'Tabella completa degli algoritmi' },
      },
      {
        id: 'aes-256-quantique',
        q: 'AES-256 resiste a un computer quantistico?',
        a: 'Sì, allo stato attuale delle conoscenze. L’algoritmo di Grover dimezza la sicurezza di una chiave simmetrica di fronte a una ricerca quantistica, il che lascia circa 128 bit per una chiave da 256 bit.',
        detail: 'Per questo Hirzla usa ovunque chiavi simmetriche da 256 bit. Sono gli algoritmi a chiave pubblica, che servono a condividere e a firmare, a dover essere sostituiti o affiancati da algoritmi post-quantistici.',
        link: { href: `${href('glossaire', 'it')}#aes-256-gcm`, label: 'AES-256-GCM nel glossario' },
      },
      {
        id: 'tout-est-il-post-quantique',
        q: 'In Hirzla è tutto post-quantistico?',
        a: 'No, ed è dichiarato: i codici TOTP, le passkey e l’agente SSH usano gli algoritmi classici imposti dai siti e dai server interessati. Non proteggono alcun dato di Hirzla.',
        detail: 'Anche lo sblocco con Windows Hello o Touch ID è classico, ed è per questo che è disattivato per impostazione predefinita. La connessione TLS al server usa un gruppo ibrido (<code>SecP384r1MLKEM1024</code> o <code>X25519MLKEM768</code>); il contenuto, invece, è già cifrato end-to-end con ML-KEM-1024 ibrido.',
        link: { href: `${GH}/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md`, label: `Decisione sui meccanismi imposti da terzi ${FR}` },
      },
    ],
  },
  {
    id: 'serveur',
    theme: 'Modalità Server',
    items: [
      {
        id: 'partage-en-equipe',
        q: 'Come si condividono le password in team con Hirzla?',
        a: 'La Sua organizzazione installa un server hirzlad, ogni persona vi collega la propria cassaforte, poi il proprietario di un armadietto vi aggiunge dei membri con un ruolo.',
        detail: 'Dare accesso significa cifrare la chiave dell’armadietto per quella persona: un diritto è una chiave, non una riga in un database. Rimuovere un membro comporta la rotazione della chiave dell’armadietto.',
        link: { href: href('entreprise', 'it'), label: 'Hirzla in azienda' },
      },
      {
        id: 'roles',
        q: 'Quali ruoli si possono assegnare in un armadietto condiviso?',
        a: 'Cinque ruoli: Proprietario (leggere, scrivere, condividere, gestire i ruoli), Gestore (leggere, scrivere, condividere), Editor (leggere, scrivere), Lettore (leggere) e Revisore (consultare il registro, senza alcun valore di segreto).',
        detail: 'Solo un proprietario con maggiore anzianità può rimuovere un proprietario; rimuovere un proprietario con maggiore anzianità richiede un <strong>quorum</strong> di proprietari, due per impostazione predefinita.',
        link: { href: `${DOCS}/utiliser/partager/`, label: 'Condividere un armadietto' },
      },
      {
        id: 'serveur-lit-mes-mots-de-passe',
        q: 'Il server può leggere le mie password?',
        a: 'No. Il server hirzlad riceve blocchi già cifrati sulle postazioni e non detiene alcuna chiave in grado di aprirli: è un server cieco.',
        detail: 'Un amministratore del server, o un aggressore che lo comprometta, non può né leggere un segreto né attribuirsi l’accesso a un armadietto. Il server conosce invece dei metadati: identificativi, dimensioni con padding, orari di connessione e sequenza delle operazioni, ma nessun contenuto e nessun nome di armadietto.',
        link: { href: href('serveur', 'it'), label: 'Il server cieco hirzlad' },
      },
      {
        id: 'administrateur-acces-casiers',
        q: 'L’amministratore del server ha accesso agli armadietti?',
        a: 'No. L’amministratore gestisce gli account e il funzionamento del server, ma non ha accesso ad alcun armadietto, e il server non può concedersi un diritto.',
        detail: 'Un registro di trasparenza delle chiavi, in sola aggiunta, rileva una sostituzione di chiave pubblica, viste divergenti o un ritorno a un vecchio backup. Ogni membro viene avvisato se un dispositivo sconosciuto viene registrato a suo nome.',
        link: { href: `${DOCS}/administrer/comptes/`, label: 'Gestire gli account' },
      },
      {
        id: 'serveur-en-panne',
        q: 'Che cosa succede se il server smette di funzionare?',
        a: 'Nessuno resta bloccato. Ogni postazione conserva una copia completa e cifrata dei propri armadietti e continua a leggere e a scrivere; le modifiche si uniscono automaticamente quando il server torna disponibile.',
        detail: 'L’unione è deterministica: non ci sono conflitti da risolvere a mano.',
        link: { href: `${DOCS}/administrer/exploitation/`, label: 'Gestire il server in esercizio' },
      },
      {
        id: 'appareil-perdu',
        q: 'Come si revoca un dispositivo perso o rubato?',
        a: 'Dal Suo dispositivo di certificazione, nell’elenco «I Suoi dispositivi»: la revoca rimuove il dispositivo da tutti i suoi armadietti e fa ruotare le relative chiavi.',
        detail: 'Dalla versione 2.1.0, il dispositivo revocato cancella i propri armadietti condivisi alla connessione successiva. È una misura cooperativa: un dispositivo rimasto offline non la applica, e la revoca non elimina ciò che è già stato letto. L’applicazione elenca i segreti da cambiare.',
        link: { href: `${DOCS}/utiliser/rejoindre-un-serveur/`, label: 'Collegarsi a un server e gestire i propri dispositivi' },
      },
      {
        id: 'journal-d-audit',
        q: 'Che cosa contiene il registro di audit?',
        a: 'Eventi concatenati con SHA3-256 e firmati, che contengono solo identificativi, impronte di chiavi, indirizzi IP, codici e contatori. Nessun valore di segreto, nessun titolo, nessuna nota, nessun indirizzo di sito e nessun nome utente.',
        detail: 'L’eliminazione, l’inserimento, la modifica o il troncamento di una voce vengono rilevati. Il registro si esporta in formato CEF tramite syslog su TLS verso il Suo SIEM, e si verifica offline con <code>hirzla-audit-verify</code>.',
        link: { href: `${GH}/blob/main/docs/evenements.md`, label: `Specifica del registro di audit ${FR}` },
      },
      {
        id: 'reseau-isole',
        q: 'Hirzla è adatto a una rete isolata?',
        a: 'Sì, è un obiettivo di progettazione. Hirzla non effettua alcuna chiamata di rete non configurata, il server hirzlad si ospita on-premise e non apre alcuna connessione in uscita, e il prodotto è in grado di applicare un aggiornamento offline, tramite pacchetto firmato.',
        detail: 'Il pacchetto di aggiornamento <code>.hirzla-maj</code> è firmato con la chiave ibrida dell’editore e verificato prima di essere applicato. Questi pacchetti non vengono pubblicati automaticamente con ogni versione: l’aggiornamento si può fare anche installando il nuovo pacchetto deb, rpm, MSI o pkg, senza rete.',
        link: { href: href('horsLigne', 'it'), label: 'Hirzla offline e in rete isolata' },
      },
      {
        id: 'prerequis-serveur',
        q: 'Che cosa serve per installare il server?',
        a: 'Una macchina Linux x86-64 raggiungibile tramite indirizzo IP (porta 7443 per impostazione predefinita), certificati TLS emessi dalla Sua autorità e dei depositari per le parti del sigillo del server.',
        detail: 'L’amministrazione passa da una porta separata, protetta da certificato client. All’avvio, un quorum di depositari (ad esempio tre) dissigilla il server. Non è necessario alcun accesso in uscita.',
        link: { href: `${DOCS}/administrer/`, label: 'Installare e amministrare il server' },
      },
    ],
  },
  {
    id: 'installation',
    theme: 'Installazione',
    items: [
      {
        id: 'avertissement-smartscreen',
        q: 'Perché Windows o macOS mostrano un avviso durante l’installazione?',
        a: 'Perché i programmi di installazione non hanno ancora una firma Authenticode né Apple. Windows SmartScreen e macOS Gatekeeper mostrano quindi un avviso alla prima installazione.',
        detail: 'È prevista una firma Authenticode gratuita da parte della SignPath Foundation. Nel frattempo, verifichi il file scaricato prima di aprirlo.',
        link: { href: '/code-signing-policy/', label: 'Criteri di firma del codice (in inglese)' },
      },
      {
        id: 'verifier-le-telechargement',
        q: 'Come si verifica un file scaricato?',
        a: 'Confronti il suo checksum SHA-256 con il file SHA256SUMS della versione, poi verifichi la sua attestazione di provenienza con gh attestation verify.',
        detail: 'Comando: <code>gh attestation verify FILE --repo Phdhebde/Hirzla</code>. Una volta installato, il nucleo verifica da sé il manifesto firmato degli eseguibili e si rifiuta di avviarsi se non corrisponde.',
        link: { href: `${DOCS}/installer/`, label: 'Scaricare e verificare' },
      },
      {
        id: 'mises-a-jour',
        q: 'Come si aggiorna Hirzla?',
        a: 'Installando la nuova versione sopra la precedente, offline con il pacchetto di aggiornamento firmato, oppure dall’applicazione se attiva la ricerca delle nuove versioni, disattivata per impostazione predefinita.',
        detail: 'Le Sue casseforti vengono conservate. L’applicazione avvia un programma di installazione solo dopo aver verificato l’avviso di versione firmato con la chiave dell’editore e l’impronta SHA-384 del file scaricato. Solo l’ultima versione pubblicata riceve correzioni di sicurezza.',
        link: { href: `${DOCS}/installer/mise-a-jour/`, label: 'Aggiornare Hirzla' },
      },
      {
        id: 'extension-boutiques',
        q: 'Perché l’estensione non è negli store dei browser?',
        a: 'A oggi non vi è pubblicata: l’estensione si installa manualmente dal file della versione, poi si registra l’host nativo che la collega al nucleo.',
        detail: 'Il file <code>hirzla-extension-&lt;version&gt;.zip</code> è pubblicato con ogni versione. La procedura copre Firefox, Chrome, Chromium, Edge e Brave.',
        link: { href: `${DOCS}/installer/extension/`, label: 'Installare l’estensione del browser' },
      },
    ],
  },
  {
    id: 'vie-privee',
    theme: 'Privacy',
    items: [
      {
        id: 'ou-sont-stockees-mes-donnees',
        q: 'Dove sono memorizzati i miei dati?',
        a: 'Sulla Sua postazione, in un file di cassaforte cifrato. In modalità Server, una copia cifrata degli armadietti condivisi è conservata anche sul server della Sua organizzazione.',
        detail: 'Nessun dato viene inviato all’editore di Hirzla né a terzi. Una postazione può ospitare fino a 16 casseforti, ciascuna aperta dal proprio nucleo.',
        link: { href: `${DOCS}/utiliser/plusieurs-coffres/`, label: 'Più casseforti su una postazione' },
      },
      {
        id: 'telemetrie',
        q: 'Hirzla invia dati di telemetria?',
        a: 'No. Hirzla non invia alcuna telemetria, alcuna statistica d’uso e alcun rapporto sugli arresti anomali, e non apre alcuna connessione che Lei non abbia configurato.',
        link: { href: href('confidentialite', 'it'), label: 'Privacy' },
      },
      {
        id: 'editeur-acces-donnees',
        q: 'L’editore di Hirzla può accedere alle mie password?',
        a: 'No. L’editore non gestisce alcun servizio online: non riceve né le Sue casseforti, né le Sue chiavi, né alcuna informazione sul Suo utilizzo.',
        detail: 'In modalità Server, il server appartiene alla Sua organizzazione e resta cieco: non detiene alcuna chiave in grado di aprire un segreto.',
        link: { href: href('securite', 'it'), label: 'La sicurezza di Hirzla' },
      },
      {
        id: 'le-site-me-suit-il',
        q: 'Il sito hirzla.fr mi traccia?',
        a: 'No. Questo sito non installa alcun cookie e non carica alcuna risorsa di terzi: né caratteri tipografici, né immagini, né script provenienti da un altro dominio.',
        link: { href: href('confidentialite', 'it'), label: 'Informativa sulla privacy del sito' },
      },
    ],
  },
  {
    id: 'licence',
    theme: 'Licenza e prezzo',
    items: [
      {
        id: 'agpl-pour-une-entreprise',
        q: 'Che cosa significa la licenza AGPL per un’azienda?',
        a: 'Può usare, studiare, modificare e ridistribuire Hirzla gratuitamente, anche a titolo professionale. In cambio, se distribuisce Hirzla, o se degli utenti usano attraverso la rete una versione da Lei modificata, mette a loro disposizione il codice sorgente corrispondente.',
        detail: `È l’articolo 13 dell’AGPL a distinguerla dalla GPL. Questo riassunto non è un parere legale; il testo che fa fede è <a href="${GH}/blob/main/LICENSE">LICENSE</a>.`,
        link: { href: href('licence', 'it'), label: 'La licenza di Hirzla spiegata' },
      },
      {
        id: 'deployer-en-interne',
        q: 'Posso distribuire Hirzla nella mia organizzazione senza formalità?',
        a: 'Sì, con la versione ufficiale non modificata: usarla internamente, server hirzlad compreso, non richiede alcuna formalità. I Suoi file di configurazione, ruoli e criteri non sono modifiche del programma.',
        detail: 'Se modifica il programma e i Suoi dipendenti lo usano attraverso la rete, metta a loro disposizione il codice sorgente della Sua versione: basta un repository interno. Se offre una versione modificata a terzi, ne pubblichi il codice sorgente con licenza AGPL.',
        link: { href: `${GH}/blob/main/LICENSING.md`, label: `LICENSING.md: distribuire hirzlad nella Sua organizzazione ${FR}` },
      },
      {
        id: 'licence-commerciale',
        q: 'Esiste una licenza commerciale o un’offerta a pagamento?',
        a: 'No. Dal 12 dicembre 2026 Hirzla è distribuito con la sola licenza AGPL-3.0-or-later, la stessa per tutti, gratuitamente; la precedente opzione di licenza particolare è stata ritirata.',
        detail: `Questa decisione è spiegata nell’<a href="${GH}/blob/main/docs/adr/0095-licence-agpl-seule.md">ADR 0095</a> ${FR}. Rende inoltre il progetto idoneo alla firma gratuita dei programmi di installazione per Windows da parte della SignPath Foundation.`,
        link: { href: href('licence', 'it'), label: 'Licenza e prezzo' },
      },
      {
        id: 'contribuer',
        q: 'Come si contribuisce a Hirzla?',
        a: 'Con una pull request su GitHub, dopo aver firmato l’accordo di contribuzione (CLA) proposto da CLA Assistant e aggiunto una riga Signed-off-by a ogni commit.',
        detail: 'Lei resta titolare dei Suoi diritti d’autore: concede una licenza, non cede nulla. Se contribuisce per conto di un datore di lavoro, si assicuri che glielo consenta.',
        link: { href: `${GH}/blob/main/CONTRIBUTING.md`, label: `Guida per contribuire ${FR}` },
      },
      {
        id: 'nom-et-logo',
        q: 'Posso ridistribuire Hirzla con il suo nome?',
        a: 'Può ridistribuire Hirzla non modificato insieme alle sue note di licenza. Una versione derivata distribuita da terzi porta un altro nome, salvo accordo dell’editore.',
        detail: 'La licenza non concede alcun diritto sul nome «Hirzla», sul suo logo né sulla sua identità visiva, come consente l’AGPL (articolo 7 e).',
        link: { href: href('licence', 'it'), label: 'Licenza e marchio' },
      },
    ],
  },
];
