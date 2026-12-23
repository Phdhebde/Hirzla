# Lexique de traduction

Traductions fixées des termes de l'interface (ADR 0096). Le français fait foi ; le sens de
chaque terme est dans `docs/glossaire.md`. Utiliser exactement ces mots dans tous les
catalogues, et n'en introduire un nouveau qu'en l'ajoutant ici.

## Ton

| Langue | Adresse | Remarques |
| --- | --- | --- |
| Français | vous | Référence. Phrases courtes, ton factuel (`brand/README.md`). |
| English | you | Anglais américain (*color*, *synchronize*, *enrollment*). Majuscule au premier mot seulement dans les titres et boutons (*Master password*, *Add a secret*). |
| Español | usted | Infinitif ou impératif de *usted* sur les boutons (*Guardar*, *Abra la bóveda*). Pas d'anglicismes quand un mot espagnol existe. |
| Italiano | Lei | Boutons à l'infinitif (*Salva*, *Apri*). Messages au registre formel. |
| Deutsch | Sie | Boutons à l'infinitif (*Speichern*, *Tresor öffnen*). Noms composés plutôt que tirets. |

Les noms propres et marques ne se traduisent pas : Hirzla, Hornn, Windows Hello, Touch ID,
FIDO2, KeePass, TOTP, SSH, RDP, Wi-Fi, BIP-39, ML-KEM, ML-DSA.

## Termes

| Français | English | Español | Italiano | Deutsch |
| --- | --- | --- | --- | --- |
| coffre | vault | bóveda | cassaforte | Tresor |
| casier | locker | casillero | armadietto | Schließfach |
| casier personnel | personal locker | casillero personal | armadietto personale | persönliches Schließfach |
| casier partagé | shared locker | casillero compartido | armadietto condiviso | geteiltes Schließfach |
| dossier | folder | carpeta | cartella | Ordner |
| secret | secret | secreto | segreto | Geheimnis |
| mot de passe maître | master password | contraseña maestra | password principale | Master-Passwort |
| mot de passe | password | contraseña | password | Passwort |
| identifiant (compte) | username | usuario | nome utente | Benutzername |
| scellé / descellé | sealed / unsealed | sellado / desellado | sigillato / dissigillato | versiegelt / entsiegelt |
| verrouillé / ouvert | locked / unlocked | bloqueado / desbloqueado | bloccato / sbloccato | gesperrt / entsperrt |
| verrouiller / déverrouiller | lock / unlock | bloquear / desbloquear | bloccare / sbloccare | sperren / entsperren |
| bail | lease | acceso temporal | accesso temporaneo | befristeter Zugriff |
| noyau | core | núcleo | nucleo | Kern |
| membre | member | miembro | membro | Mitglied |
| appareil | device | dispositivo | dispositivo | Gerät |
| enrôlement | enrollment | registro del dispositivo | registrazione del dispositivo | Geräteregistrierung |
| empreinte | fingerprint | huella | impronta | Fingerabdruck |
| empreinte de l'hôte | host key fingerprint | huella del host | impronta dell'host | Host-Fingerabdruck |
| nom affiché | display name | nombre visible | nome visualizzato | Anzeigename |
| accord (d'un propriétaire) | approval | aprobación | approvazione | Zustimmung |
| demande d'accord | approval request | solicitud de aprobación | richiesta di approvazione | Zustimmungsanfrage |
| quorum | quorum | quórum | quorum | Quorum |
| quarantaine | quarantine | cuarentena | quarantena | Quarantäne |
| casier de politique | policy locker | casillero de política | armadietto del criterio | Richtlinien-Schließfach |
| casier gelé | frozen locker | casillero congelado | armadietto congelato | eingefrorenes Schließfach |
| registre de transparence | transparency log | registro de transparencia | registro di trasparenza | Transparenzprotokoll |
| kit de recouvrement | recovery kit | kit de recuperación | kit di recupero | Wiederherstellungskit |
| part (de recouvrement) | share | fragmento | frammento | Anteil |
| dépositaire | trustee | depositario | depositario | Treuhänder |
| leurre | decoy | señuelo | esca | Köder |
| corbeille | trash | papelera | cestino | Papierkorb |
| historique (des versions) | history | historial | cronologia | Verlauf |
| version | version | versión | versione | Version |
| générateur | generator | generador | generatore | Generator |
| phrase de passe | passphrase | frase de contraseña | passphrase | Passphrase |
| profil de génération | generator profile | perfil de generación | profilo di generazione | Generierungsprofil |
| modèle (générateur) | pattern | patrón | modello | Muster |
| entropie | entropy | entropía | entropia | Entropie |
| robustesse | strength | robustez | robustezza | Stärke |
| connexion SSH / RDP | SSH / RDP connection | conexión SSH / RDP | connessione SSH / RDP | SSH- / RDP-Verbindung |
| rebond | jump host | host de salto | host di salto | Sprunghost |
| lien de secret | secret link | enlace de secreto | collegamento al segreto | Geheimnisverknüpfung |
| code TOTP | TOTP code | código TOTP | codice TOTP | TOTP-Code |
| clé d'accès (passkey) | passkey | llave de acceso | passkey | Passkey |
| clé de sécurité | security key | llave de seguridad | chiave di sicurezza | Sicherheitsschlüssel |
| méthode de déverrouillage | unlock method | método de desbloqueo | metodo di sblocco | Entsperrmethode |
| saisie automatique | auto-type | escritura automática | digitazione automatica | Auto-Type |
| saisie automatique (Android) | autofill | autorrelleno | compilazione automatica | automatisches Ausfüllen |
| remplissage (extension) | autofill | autorrelleno | compilazione automatica | automatisches Ausfüllen |
| zone de notification | system tray | área de notificación | area di notifica | Infobereich |
| presse-papiers | clipboard | portapapeles | appunti | Zwischenablage |
| mode Self / mode Serveur | Self mode / Server mode | modo Self / modo Servidor | modalità Self / modalità Server | Self-Modus / Server-Modus |
| serveur | server | servidor | server | Server |
| synchroniser | sync | sincronizar | sincronizzare | synchronisieren |
| invitation | invitation | invitación | invito | Einladung |
| fichier d'échange | exchange file | archivo de intercambio | file di scambio | Austauschdatei |
| registre des coffres | vault registry | registro de bóvedas | registro delle casseforti | Tresorverzeichnis |
| alias de coffre | vault alias | alias de bóveda | alias della cassaforte | Tresoralias |
| politique d'organisation | organization policy | política de la organización | criterio dell'organizzazione | Organisationsrichtlinie |
| imposé par l'organisation | enforced by your organization | impuesto por la organización | imposto dall'organizzazione | von der Organisation vorgegeben |
| échéance | expiry date | fecha de vencimiento | scadenza | Ablaufdatum |
| clé d'éditeur | publisher key | clave del editor | chiave dell'editore | Herausgeberschlüssel |
| paquet de mise à jour | update package | paquete de actualización | pacchetto di aggiornamento | Aktualisierungspaket |
| journal (d'audit) | audit log | registro de auditoría | registro di audit | Audit-Protokoll |
| révocation | revocation | revocación | revoca | Widerruf |
| révoquer | revoke | revocar | revocare | widerrufen |
| exporter / importer | export / import | exportar / importar | esportare / importare | exportieren / importieren |
| étiquette | tag | etiqueta | etichetta | Schlagwort |
| favori | favorite | favorito | preferito | Favorit |
| réglages | settings | ajustes | impostazioni | Einstellungen |
| post-quantique | post-quantum | poscuántico | post-quantistico | Post-Quanten- |

## Rôles

| Français | English | Español | Italiano | Deutsch |
| --- | --- | --- | --- | --- |
| Propriétaire | Owner | Propietario | Proprietario | Eigentümer |
| Gestionnaire | Manager | Gestor | Gestore | Verwalter |
| Éditeur | Editor | Editor | Editor | Bearbeiter |
| Lecteur | Reader | Lector | Lettore | Leser |
| Utilisateur sans divulgation | Blind user | Usuario sin divulgación | Utente senza divulgazione | Nutzer ohne Einsicht |
| Auditeur | Auditor | Auditor | Revisore | Prüfer |

## Types de compte (ADR 0086)

| Français | English | Español | Italiano | Deutsch |
| --- | --- | --- | --- | --- |
| interne | internal | interno | interno | intern |
| prestataire | contractor | proveedor externo | fornitore esterno | externer Dienstleister |
| machine | machine | máquina | macchina | Maschine |
