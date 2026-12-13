---
title: Glosario
description: "Glosario del gestor de contraseñas Hirzla: bóveda, casillero, secreto sellado, núcleo, registro de transparencia, con el término francés."
---

# Glosario

Este glosario define los términos que emplea Hirzla, tanto en la aplicación como en esta
documentación. Para cada término indica el término francés, que es el que muestra la interfaz de
la aplicación (hoy en francés), y el nombre que se utiliza en el código, en inglés. Retoma el
glosario de referencia del proyecto,
[`docs/glossaire.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/glossaire.md) (en francés).

## Bóveda y secretos { #coffre-et-secrets }

| Término | Francés | En el código | Definición |
| --- | --- | --- | --- |
| Bóveda | Coffre | `Vault` | El conjunto de casilleros de un usuario o de una organización. En un equipo, un archivo `.hirzla`. |
| Casillero | Casier | `Locker` | Grupo de secretos que comparten una clave y unos derechos. |
| Casillero personal | Casier personnel | `PersonalLocker` | Casillero de un único miembro; también contiene la lista de sus dispositivos. El servidor no lo sincroniza. |
| Carpeta | Dossier | `Folder` | Organización en árbol de los secretos de un casillero. Una carpeta no tiene clave ni derechos. |
| Árbol mostrado | Arbre affiché | `FolderTree` | El árbol de carpetas tal como lo calcula cada equipo a partir del estado fusionado. |
| Secreto | Secret | `Secret` | Una entrada de la bóveda: contraseña, nota, clave SSH, conexión, código TOTP, llave de acceso, archivo. |
| Sellado / desellado | Scellé / descellé | `sealed` / `unsealed` | Estado de un secreto: cifrado en reposo, o descifrado en memoria. |
| Bloqueado / desbloqueado | Verrouillé / ouvert | `locked` / `unlocked` | Estado de la bóveda: su clave no está disponible, o está disponible. |
| Versión | Version | `Version` | Estado completo de un secreto en un momento dado; el historial conserva las versiones anteriores. |
| Acceso temporal | Bail | `Lease` | Acceso a un secreto concedido por un tiempo limitado. |
| Frase de contraseña | Phrase de passe | `Passphrase` | Palabras elegidas al azar de una lista, separadas entre sí; uno de los modos del generador. |
| Patrón | Modèle | `Template` | Esquema que fija la naturaleza de cada posición de un valor generado (letra, cifra, símbolo). |
| Perfil de generación | Profil de génération | `Profile` | Ajustes con nombre del generador, por ejemplo «Site capricieux» (*Sitio caprichoso*). |
| Conexión SSH | Connexion SSH | `SshConnection` | Secreto que describe un acceso SSH: host, puerto, cuenta, contraseña o clave vinculada, host de salto, huella del host. |
| Conexión RDP | Connexion RDP | `RdpConnection` | Secreto que describe un acceso de Escritorio remoto: host, puerto, dominio, cuenta, contraseña, host de salto. |
| Host de salto (bastión) | Rebond | `Jump` | Conexión SSH por la que pasa otra conexión (bastión). |
| Huella del host | Empreinte de l'hôte | `HostKey` | Huella SHA-256 de la clave de un host SSH o del certificado de un servidor RDP. |
| Enlace de secreto | Lien de secret | `SecretLink` | Referencia de un secreto a otro; no otorga ningún derecho y puede romperse. |

## Equipo, núcleo y desbloqueo { #poste-noyau-et-deverrouillage }

| Término | Francés | En el código | Definición |
| --- | --- | --- | --- |
| Núcleo | Noyau | `Core` | El proceso `hirzla-core`, único que posee las claves. La aplicación, la extensión y la línea de comandos se comunican con él sin ver sus claves. |
| Dispositivo | Appareil | `Device` | Un equipo o un teléfono registrado por un miembro. |
| Clave del dispositivo | Clé du poste | `DeviceKey` | Clave que abre la bóveda local. Cada método de desbloqueo (contraseña, Windows Hello, Touch ID, llave FIDO2, kit) la envuelve a su manera. |
| Kit de recuperación | Kit de recouvrement | `RecoveryKit` | Fragmentos de respaldo de una bóveda en modo Self; un número mínimo de fragmentos vuelve a abrir la bóveda e impone una nueva contraseña maestra. |
| Depositario | Dépositaire | `Trustee` | Persona que posee un fragmento de recuperación. |
| Registro de bóvedas | Registre des coffres | `VaultRegistry` | Lista local de las bóvedas de un dispositivo, sin claves ni secretos. |
| Alias de bóveda | Alias de coffre | `VaultAlias` | Nombre local de una bóveda, elegido por el usuario, legible sin desbloquear. |
| Bóveda activa | Coffre actif | `ActiveVault` | En una aplicación, la bóveda a la que se dirigen las órdenes de la pantalla actual. |
| Enrutador de bóvedas | Aiguillage | `VaultRouter` | Parte del cliente que encuentra, inicia y verifica el núcleo de una bóveda. |
| Ranura de núcleo | Emplacement de noyau | `CoreSlot` | En Android, uno de los dieciséis procesos declarados de antemano, que sirve como máximo a una bóveda. |
| Clave del editor | Clé d'éditeur | `PublisherKey` | Clave híbrida del editor; firma el manifiesto de clientes y los paquetes de actualización. |
| Manifiesto de clientes | Manifeste des clients | `ClientManifest` | Lista firmada de las huellas de los ejecutables instalados; el núcleo rechaza un cliente que no figure en ella. |
| Paquete de actualización | Paquet de mise à jour | `UpdatePackage` | Archivo firmado que contiene una nueva versión y se aplica sin red. |

## Modo Servidor, uso compartido y roles { #mode-serveur-partage-et-roles }

| Término | Francés | En el código | Definición |
| --- | --- | --- | --- |
| Miembro | Membre | `Member` | Persona o máquina titular de un rol. |
| Miembro máquina | Membre machine | `MachineMember` | Agente (bastión Hornn, rotación) miembro de un casillero. |
| Clave del miembro | Clé du membre | `MemberKey` | Clave de firma que identifica a un miembro y certifica sus dispositivos. |
| Certificado de dispositivo | Certificat d'appareil | `DeviceCert` | Claves públicas de un dispositivo, firmadas con la clave del miembro. |
| Dispositivo de certificación | Appareil de certification | `CertificationDevice` | Dispositivo que posee la clave privada del miembro; solo él añade o revoca dispositivos. |
| Registro del dispositivo | Enrôlement | `Enrolment` | Incorporación de un dispositivo a un miembro. |
| Revocación de dispositivo | Révocation d'appareil | `DeviceRevocation` | Retirada definitiva de un dispositivo, firmada con la clave del miembro. |
| Aviso de revocación | Avis de révocation | `DeviceRevokedNotice` | Mensaje del servidor que entrega a un dispositivo revocado su propia revocación. |
| Borrado por revocación | Effacement à la révocation | `RevocationErase` | Retirada, por el propio dispositivo, de sus casilleros compartidos una vez verificada su revocación; el casillero personal se conserva. |
| Nombre visible | Nom affiché | `DisplayName` | Nombre que se da un miembro, firmado e inscrito en el registro; no prueba nada. |
| Perfil de miembro | Profil de membre | `MemberProfile` | Objeto firmado con la clave del miembro, que contiene su nombre visible. |
| Concesión | Attribution | `Grant` | Operación firmada que otorga un rol. |
| Antigüedad | Ancienneté | `Seniority` | Rango de un propietario; solo uno más antiguo puede retirarlo. |
| Aprobación | Accord | `Approval` | Firma de un propietario adjunta a una acción que requiere varias. |
| Quórum | Quorum | `Quorum` | Número de propietarios necesario para retirar a un propietario más antiguo. |
| Correo de aprobaciones | Courrier des accords | `ApprovalMail` | Paquete sellado, transportado por el servidor, que contiene una solicitud, una aprobación o un rechazo. |
| Solicitud pendiente | Demande à examiner | `ReceivedRequest` | Solicitud de aprobación recibida, que se conserva hasta la respuesta. |
| Paquete de cobertura | Paquet leurre | `Cover` | Paquete del mismo tamaño enviado al destinatario de una solicitud y descartado por su núcleo, para que el servidor no pueda identificarlo. No debe confundirse con un señuelo. |
| Cuarentena | Quarantaine | `Quarantine` | Operación sospechosa, ni aplicada ni difundida, a la espera de la decisión de un propietario. |
| Huella | Empreinte | `Fingerprint` | Resumen corto de una clave pública, que se compara por otro canal (teléfono, en persona). |
| Huella comparada | Empreinte comparée | `verified` | El usuario ha comparado por otro canal la huella de la clave actual de un miembro. |
| Registro de transparencia | Registre de transparence | `KeyLog` | Registro público y verificable de las claves públicas, en el que solo se añaden entradas; cada equipo lo comprueba antes de compartir. |
| Sello | Sceau | `Seal` | Lo que protege la clave raíz del servidor: un quórum de fragmentos entregados a depositarios. |
| Señuelo | Leurre | `Decoy` | Identificador ficticio destinado a señalar un robo. Previsto, aún no programado. |
| Autorización de sesión | Autorisation de session | `SessionGrant` | Autorización firmada por el bastión Hornn, de un solo uso, antes de que un agente deselle un secreto. |
| Tipo de cuenta | Type de compte | `AccountKind` | Interna, proveedor externo o máquina; firmado por un propietario de la organización. |
| Casillero de política | Casier de politique | `PolicyLocker` | Casillero sin secretos que contiene los tipos de cuenta y la política de la organización. |
| Política de la organización | Politique d'organisation | `OrgPolicy` | Reglas impuestas a las bóvedas vinculadas, por tipo de cuenta. |
| Fecha de vencimiento | Échéance | `NotAfter` | Fecha a partir de la cual una cuenta de proveedor externo o de máquina ya no abre sesión ni su bóveda. |
| Impuesto por la organización | Imposé par l'organisation | `PolicyEnforced` | Ajuste devuelto a la regla de la política, o acción rechazada por ella. |
| Dispositivo de aprobación | Appareil d'approbation | `ApproverDevice` | Dispositivo de un miembro que da su aprobación antes de un desellado. Especificado, aún no programado. |
| Lista de aprobación | Liste d'approbation | `ApproverSet` | Dispositivos de aprobación de un miembro, ordenados y firmados. Especificado, aún no programado. |

## Términos técnicos { #termes-techniques }

| Término | Francés | En el código | Definición |
| --- | --- | --- | --- |
| Operación | Opération | `Operation` | Una modificación cifrada y firmada; la unidad de sincronización. |
| Cabeza | Tête | `Head` | Operación o versión que no está en el pasado de ninguna otra. |
| Época | Époque | `Epoch` | Una clave de casillero, identificada por la operación que la creó; cambia cuando se retira un miembro o un dispositivo. |
| Bifurcación | Bifurcation | `Fork` | Dos operaciones de un mismo dispositivo con el mismo rango: un indicio de anomalía. |
| Resellado | Rescellement | `Reseal` | Nueva versión idéntica de un secreto, sellada bajo la época actual. |
| Compactación | Compaction | `Compaction` | Poda de las versiones innecesarias de un registro. |
| Remanente | Souche | `Stub` | Lo que queda de una operación podada. |
| Archivo de intercambio | Fichier d'échange | `ExchangeFile` | Archivo sellado que transporta operaciones en modo Self. |
| Clave de casillero | Clé de casier | `LockerKey` | Clave simétrica de un casillero. |
| Clave de datos | Clé de donnée | `DataKey` | Clave de una versión de secreto. |
| Sobre | Enveloppe | `KeyEnvelope` | Clave de casillero cifrada para un dispositivo de un miembro. |
| Caja sellada | Boîte scellée | `SealedBox` | Dato cifrado con una clave de datos nueva, que a su vez está envuelta. |
| Identificador de bloque | Identifiant de bloc | `BlockId` | Identificador opaco de un contenido sellado, vinculado a los datos asociados del cifrado. |
| Suite | Suite | `SuiteId` | Identificador de un conjunto de algoritmos (la suite V1 es híbrida). |

## Otros términos que se emplean en este sitio { #autres-termes-employes-sur-ce-site }

| Término | Francés | Definición |
| --- | --- | --- |
| Modo Self | Mode Self | Hirzla solo en un equipo, sin servidor ni cuenta. |
| Modo Servidor | Mode Serveur | Hirzla vinculado a un servidor `hirzlad` que sincroniza los casilleros compartidos y gestiona los derechos, sin poder leer ningún secreto. |
| `hirzlad` | `hirzlad` | El servidor de Hirzla, que se instala en su infraestructura. |
| Host nativo | Hôte natif | El programa `hirzla-native-host`, que conecta la extensión de navegador con el núcleo del equipo. |
| Bóveda vinculada al equipo | Coffre lié au poste | Bóveda que la contraseña maestra por sí sola ya no abre: también se necesita el chip del equipo (macOS, desde la línea de comandos). |
| Híbrido | Hybride | Combinación de un algoritmo clásico y un algoritmo poscuántico; hay que romper ambos. Consulte [Por qué lo poscuántico](../guides/post-quantique.md). |
| ML-KEM-1024, ML-DSA-87 | ML-KEM-1024, ML-DSA-87 | Algoritmos poscuánticos normalizados por el NIST (FIPS 203 y 204), para el intercambio de claves y la firma. |
| Argon2id | Argon2id | Función de derivación lenta y que consume mucha memoria, aplicada a la contraseña maestra. |
