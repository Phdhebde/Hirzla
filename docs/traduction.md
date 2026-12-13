# Traduction des sites et de la documentation

Cette charte fixe la manière de traduire le site vitrine (`vitrine/`, https://hirzla.fr) et la
documentation (`website/`, https://docs.hirzla.fr) en anglais, espagnol, italien et allemand.
Le français est la langue source : toute page naît en français, puis est traduite. Le glossaire
ci-dessous s'impose à toutes les traductions, comme `docs/glossaire.md` s'impose au français.

## Langues et registre

| Code | Langue | Variante | Registre | Guillemets |
| --- | --- | --- | --- | --- |
| `fr` | Français | France | vouvoiement | « … » |
| `en` | Anglais | britannique dans la prose (*licence*, *organisation*) ; libellés de l'interface cités tels quels (américains) | *you* | “…” |
| `es` | Espagnol | neutre, compris en Espagne et en Amérique latine | *usted* | «…» ou “…” |
| `it` | Italien | standard | *Lei* (forme de politesse) ou tournure impersonnelle | «…» |
| `de` | Allemand | Allemagne, orthographe réformée | *Sie* | „…“ |

Ton de la charte (`brand/README.md`) dans toutes les langues : factuel, sobre, direct. Pas de
superlatif commercial, pas de promesse que le logiciel ne tient pas.

## Règles de fond

1. **Rien de plus, rien de moins que le français.** Même faits, mêmes limites, mêmes encadrés
   « Pas encore disponible », « Prochaine version », « Limite ». Une traduction n'ajoute aucune
   fonction et n'en retire aucune réserve.
2. **Jamais « certifié ».** Hirzla est conçu selon les recommandations de l'ANSSI ; il n'est ni
   certifié ni qualifié. À la première mention dans une page : *ANSSI (the French national
   cybersecurity agency)*, *ANSSI (la agencia nacional de ciberseguridad de Francia)*, *ANSSI
   (l'agenzia nazionale francese per la cybersicurezza)*, *ANSSI (die französische
   Cybersicherheitsbehörde)*.
3. **Interface de l'application.** Depuis la version 2.3.0, l'application de bureau,
   l'extension et les lignes de commande existent dans les cinq langues (ADR 0096) ; les
   applications Android et iOS restent en français. Une traduction cite un libellé de
   l'application tel que l'application l'affiche dans sa langue, en gras, repris des catalogues
   (`apps/desktop/ui/locales/`, `apps/extension/src/_locales/`) : **New secret**. Un libellé des
   applications mobiles reste en français, en gras, suivi de sa traduction en italique entre
   parenthèses à sa première occurrence dans la page. Les noms de commandes et d'options de
   `hirzla` et `hirzlad` restent en français dans toutes les langues. Les libellés de Windows,
   macOS ou d'un navigateur sont ceux du système dans la langue du lecteur.
4. **Ce qui ne se traduit pas** : le code, les commandes, les options, les noms de fichiers, les
   variables, les sorties de terminal, les identifiants de code (`Locker`, `SecretPut`), les
   noms d'algorithmes et de normes (ML-KEM-1024, FIPS 203, Argon2id), les noms de produits
   (Hirzla, `hirzlad`, KeePassXC, Bitwarden, SignPath), les adresses. Les commentaires d'un
   bloc de code peuvent être traduits.
5. **Pages légales** (mentions légales, confidentialité, licence, accessibilité, CLA) : le
   droit applicable reste le droit français. Chaque traduction porte en tête l'avertissement :
   la version française fait foi, la traduction est donnée pour information.
6. **Code signing policy** : la page `/code-signing-policy/` reste en anglais, texte imposé par
   SignPath ; elle n'est pas traduite.
7. **Liens.** Un lien vers une page qui existe dans la langue pointe vers sa version dans
   cette langue ; un lien vers une ressource uniquement française (spécification, ADR, CLA)
   le signale : *(in French)*, *(en francés)*, *(in francese)*, *(auf Französisch)*.
8. **Référencement.** Le titre (≤ 60 caractères avec « · Hirzla ») et la description
   (≤ 155 caractères) sont rédigés pour les recherches réelles dans la langue (*password
   manager*, *gestor de contraseñas*, *gestore di password*, *Passwort-Manager*), pas calqués
   mot à mot sur le français.

## Glossaire en cinq langues

Les termes maison sont fixés. Une fois choisi, un terme ne varie plus dans la langue.
**Pour tout terme de l'interface, le lexique de l'application, [`docs/lexique-traduction.md`](lexique-traduction.md),
fait foi** : les sites et la documentation reprennent ses mots. La table ci-dessous le suit et
ajoute les termes propres aux sites.

### Produit et coffre

| Français | English | Español | Italiano | Deutsch |
| --- | --- | --- | --- | --- |
| coffre-fort de mots de passe | password vault | bóveda de contraseñas | cassaforte per password | Passwort-Tresor |
| gestionnaire de mots de passe | password manager | gestor de contraseñas | gestore di password | Passwort-Manager |
| coffre | vault | bóveda | cassaforte | Tresor |
| casier | locker | casillero | armadietto | Schließfach |
| casier personnel | personal locker | casillero personal | armadietto personale | persönliches Schließfach |
| casier partagé | shared locker | casillero compartido | armadietto condiviso | geteiltes Schließfach |
| dossier | folder | carpeta | cartella | Ordner |
| secret | secret | secreto | segreto | Geheimnis |
| scellé / descellé | sealed / unsealed | sellado / desellado | sigillato / dissigillato | versiegelt / entsiegelt |
| sceller / desceller | seal / unseal | sellar / desellar | sigillare / dissigillare | versiegeln / entsiegeln |
| verrouillé / ouvert | locked / unlocked | bloqueado / desbloqueado | bloccato / sbloccato | gesperrt / entsperrt |
| verrouiller / déverrouiller | lock / unlock | bloquear / desbloquear | bloccare / sbloccare | sperren / entsperren |
| bail | lease | acceso temporal | accesso temporaneo | befristeter Zugriff |
| version (d'un secret) | version | versión | versione | Version |
| historique | history | historial | cronologia | Verlauf |
| noyau | core | núcleo | nucleo | Kern |
| mot de passe maître | master password | contraseña maestra | password principale | Master-Passwort |
| phrase de passe | passphrase | frase de contraseña | passphrase | Passphrase |
| générateur de mots de passe | password generator | generador de contraseñas | generatore di password | Passwort-Generator |
| modèle (générateur) | pattern | patrón | modello | Muster |
| profil de génération | generator profile | perfil de generación | profilo di generazione | Generierungsprofil |
| code TOTP | TOTP code | código TOTP | codice TOTP | TOTP-Code |
| clé d'accès (passkey) | passkey | llave de acceso (passkey) | passkey | Passkey |
| connexion SSH / RDP | SSH / RDP connection | conexión SSH / RDP | connessione SSH / RDP | SSH-/RDP-Verbindung |
| rebond | jump host | host de salto | host di salto | Sprunghost |
| saisie automatique (application) | auto-type | escritura automática | digitazione automatica | Auto-Type |
| remplissage (extension) | autofill | autorrelleno | compilazione automatica | automatisches Ausfüllen |
| extension de navigateur | browser extension | extensión de navegador | estensione del browser | Browsererweiterung |
| kit de recouvrement | recovery kit | kit de recuperación | kit di recupero | Wiederherstellungskit |
| recouvrement | recovery | recuperación | recupero | Wiederherstellung |
| dépositaire | trustee | depositario | depositario | Treuhänder |
| leurre | decoy | señuelo | esca | Köder |
| fichier d'échange | exchange file | archivo de intercambio | file di scambio | Austauschdatei |
| importer / exporter | import / export | importar / exportar | importare / esportare | importieren / exportieren |

### Modes, serveur et équipe

| Français | English | Español | Italiano | Deutsch |
| --- | --- | --- | --- | --- |
| mode Self | Self mode | modo Self | modalità Self | Self-Modus |
| mode Serveur | Server mode | modo Servidor | modalità Server | Server-Modus |
| serveur aveugle | blind server | servidor ciego | server cieco | blinder Server |
| auto-hébergé | self-hosted | autoalojado | self-hosted (ospitato in proprio) | selbst gehostet |
| hors ligne | offline | sin conexión | offline | offline |
| réseau isolé | air-gapped network | red aislada | rete isolata (air gap) | isoliertes Netzwerk (Air-Gap) |
| poste | workstation (computer) | equipo | postazione | Arbeitsplatz (Rechner) |
| appareil | device | dispositivo | dispositivo | Gerät |
| clé du poste | device key | clave del dispositivo | chiave del dispositivo | Geräteschlüssel |
| enrôlement | enrollment | registro del dispositivo | registrazione del dispositivo | Geräteregistrierung |
| membre | member | miembro | membro | Mitglied |
| membre machine | machine member | miembro máquina | membro macchina | Maschinenmitglied |
| rôle | role | rol | ruolo | Rolle |
| Propriétaire | Owner | Propietario | Proprietario | Eigentümer |
| Gestionnaire | Manager | Gestor | Gestore | Verwalter |
| Éditeur | Editor | Editor | Editor | Bearbeiter |
| Lecteur | Reader | Lector | Lettore | Leser |
| Auditeur | Auditor | Auditor | Revisore | Prüfer |
| attribution | grant | concesión | assegnazione | Zuweisung |
| accord | approval | aprobación | approvazione | Zustimmung |
| quorum | quorum | quórum | quorum | Quorum |
| ancienneté | seniority | antigüedad | anzianità | Dienstalter |
| quarantaine | quarantine | cuarentena | quarantena | Quarantäne |
| casier gelé | frozen locker | casillero congelado | scomparto congelato | eingefrorenes Schließfach |
| registre de transparence | transparency log | registro de transparencia | registro di trasparenza | Transparenzprotokoll |
| empreinte | fingerprint | huella | impronta | Fingerabdruck |
| nom affiché | display name | nombre visible | nome visualizzato | Anzeigename |
| invitation | invitation | invitación | invito | Einladung |
| sceau (serveur) | seal | sello | sigillo | Siegel |
| descellement (serveur) | unsealing | desellado | dissigillo | Entsiegelung |
| journal d'audit | audit log | registro de auditoría | registro di audit | Audit-Protokoll |
| opération | operation | operación | operazione | Operation |
| synchronisation | synchronisation | sincronización | sincronizzazione | Synchronisierung |
| alerte | alert | alerta | avviso | Warnung |
| politique d'organisation | organisation policy | política de la organización | criterio dell'organizzazione | Organisationsrichtlinie |

### Cryptographie et sécurité

| Français | English | Español | Italiano | Deutsch |
| --- | --- | --- | --- | --- |
| post-quantique | post-quantum | poscuántico | post-quantistico | Post-Quanten- / postquantensicher |
| cryptographie post-quantique | post-quantum cryptography | criptografía poscuántica | crittografia post-quantistica | Post-Quanten-Kryptografie |
| chiffrement hybride | hybrid encryption | cifrado híbrido | cifratura ibrida | hybride Verschlüsselung |
| chiffrer / déchiffrer | encrypt / decrypt | cifrar / descifrar | cifrare / decifrare | verschlüsseln / entschlüsseln |
| chiffré de bout en bout | end-to-end encrypted | cifrado de extremo a extremo | cifrato end-to-end | Ende-zu-Ende-verschlüsselt |
| clé publique / privée | public / private key | clave pública / privada | chiave pubblica / privata | öffentlicher / privater Schlüssel |
| signature | signature | firma | firma | Signatur |
| établissement de clé | key establishment | establecimiento de claves | definizione delle chiavi | Schlüsselvereinbarung |
| dérivation de clé | key derivation | derivación de claves | derivazione delle chiavi | Schlüsselableitung |
| empreinte SHA-256 (somme) | SHA-256 checksum | suma SHA-256 | checksum SHA-256 | SHA-256-Prüfsumme |
| modèle de menace | threat model | modelo de amenazas | modello di minaccia | Bedrohungsmodell |
| faille, vulnérabilité | vulnerability | vulnerabilidad | vulnerabilità | Sicherheitslücke |
| fuite de données | data breach | filtración de datos | violazione dei dati | Datenleck |
| à connaissance nulle | zero-knowledge | conocimiento cero | zero-knowledge | Zero-Knowledge |
| logiciel libre | free and open source software | software libre | software libero | freie Software |
| ordinateur quantique | quantum computer | ordenador cuántico | computer quantistico | Quantencomputer |
| « récolter maintenant, déchiffrer plus tard » | harvest now, decrypt later | «recolectar ahora, descifrar después» | «raccogli ora, decifra dopo» | „Jetzt speichern, später entschlüsseln“ |

## URL

- **Vitrine** : français à la racine, autres langues sous `/en/`, `/es/`, `/it/`, `/de/`, avec
  des adresses traduites (`/en/password-generator/`, `/de/passwort-generator/`). La table des
  correspondances est `vitrine/src/i18n/routes.ts` ; elle produit le sélecteur de langue, les
  `hreflang` et les sitemaps.
- **Documentation** : français à la racine, chaque langue est un site Zensical à part
  (`website/en`, `website/es`, `website/it`, `website/de`) servi sous `/<langue>/`, avec les
  **mêmes chemins de fichiers que le français** (`/de/installer/windows/`). Le sélecteur de
  langue et les `hreflang` relient donc une page à ses traductions sans table.

## Tenir les traductions à jour

Quand une page française change, la même demande de fusion met à jour ses traductions, ou
ouvre un ticket `docs` qui les liste. Le script `website/scripts/i18n_check.py` signale les
pages absentes d'une langue.
