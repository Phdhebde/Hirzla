---
title: Preguntas frecuentes
description: "Preguntas frecuentes sobre Hirzla, gestor de contraseñas de código abierto: precio, licencia, sin conexión, KeePass, passkeys, TOTP, servidor, ANSSI."
---

# Preguntas frecuentes

Respuestas breves a las preguntas más habituales sobre Hirzla, versión 2.3.0. Cada respuesta
remite a la página que trata el tema en detalle.

## Generalidades { #generalites }

### ¿Qué es Hirzla? { #quest-ce-que-hirzla }

Hirzla es una bóveda de contraseñas libre y gratuita para Windows, macOS y Linux. Cifra sus
contraseñas, notas, claves SSH, códigos TOTP y llaves de acceso en su equipo, con una
criptografía híbrida clásica y poscuántica. Funciona de forma autónoma en un equipo (modo Self) o
vinculado a un servidor `hirzlad` que usted aloja y que no puede leer ningún secreto (modo
Servidor). Consulte [Presentación](../decouvrir/index.md).

### ¿Hirzla es gratuito? { #hirzla-est-il-gratuit }

Sí. Hirzla es gratuito, sin suscripción, sin cuenta y sin versión de pago, tanto para
particulares como para empresas y administraciones públicas. Desde diciembre de 2026 ya no existe
ninguna oferta de licencia comercial.

### ¿Hirzla es de código abierto? { #hirzla-est-il-open-source }

Sí. Todo el código (aplicación, núcleo, línea de comandos, extensión, servidor) está publicado en
[GitHub](https://github.com/Phdhebde/Hirzla) bajo licencia AGPL-3.0-or-later, junto con las
especificaciones del formato de la bóveda y del protocolo de sincronización. Consulte
[Licencia](licence.md).

### ¿En qué sistemas funciona Hirzla? { #sur-quels-systemes-hirzla-fonctionne-t-il }

Windows 10 y 11 en x64, macOS 11 y posteriores con chip de Apple (no en los Mac con Intel) y Linux
x86-64 con los paquetes deb y rpm, o un archivo comprimido para la línea de comandos. La extensión
funciona con Firefox 128 y posteriores y con los navegadores Chromium 121 y posteriores (Chrome,
Edge, Brave). El servidor `hirzlad` funciona en Linux x86-64. Consulte
[Sistemas compatibles](../decouvrir/plateformes.md).

### ¿Existe una aplicación para el teléfono? { #existe-t-il-une-application-pour-telephone }

No en las versiones publicadas. En el repositorio hay aplicaciones Android e iOS en desarrollo:
no están en la App Store ni en Google Play, y solo se instalan mediante un procedimiento para
desarrolladores. Consulte [Hirzla en un teléfono](../installer/telephones.md).

### ¿Hirzla necesita Internet? { #hirzla-a-t-il-besoin-dinternet }

No. Hirzla se instala y se utiliza sin red; no envía telemetría. En modo Servidor, el núcleo solo
se conecta al servidor al que usted lo ha vinculado. La aplicación de escritorio puede buscar
nuevas versiones, pero esta función está desactivada por defecto: nada sale del equipo hasta que
usted, o su organización, la activa
([Actualizar Hirzla](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree)).
Consulte [Desplegar en una red aislada](../guides/reseau-isole.md).

### ¿Hay que crear una cuenta? { #faut-il-creer-un-compte }

No. En modo Self no hay cuenta ni servidor: su bóveda es un archivo en su equipo. En modo
Servidor, el administrador de su organización crea su cuenta en su propio servidor a partir de su
clave pública.

## Uso { #utilisation }

### ¿Cómo importo mis contraseñas desde KeePass? { #comment-importer-mes-mots-de-passe-depuis-keepass }

En la aplicación, abra Réglages › Données (*Ajustes › Datos*) › **Importar desde KeePass (KDBX)…** y elija su base de datos. Se aceptan las bases
KDBX 3.1 y 4, con contraseña, archivo de clave o ambos; los grupos se convierten en carpetas y se
conservan los archivos adjuntos. Consulte [Pasar de KeePass a Hirzla](../guides/quitter-keepass.md).

### ¿Cómo importo desde Chrome, Firefox, Bitwarden o 1Password? { #comment-importer-depuis-chrome-firefox-bitwarden-ou-1password }

Exporte sus inicios de sesión en formato CSV y utilice Réglages › Données ›
**Importar un archivo CSV…**. Hirzla reconoce las columnas por su
encabezado (título, usuario, contraseña, dirección, notas, grupo). Los códigos TOTP de un CSV no
se importan. Elimine después el archivo CSV: contiene sus contraseñas en claro. Consulte
[Importar por CSV](../guides/migrer-csv.md).

### ¿Hirzla rellena las contraseñas en el navegador? { #hirzla-remplit-il-les-mots-de-passe-dans-le-navigateur }

Sí, con la extensión, cuando usted hace clic y únicamente en un sitio https cuya dirección
coincide exactamente con la guardada con el secreto. Nunca rellena automáticamente, ni dentro de
un marco integrado en la página. La extensión se instala a mano, porque no está publicada en
ninguna tienda. Consulte [Rellenar y guardar en el navegador](../utiliser/navigateur.md).

### ¿Hirzla gestiona los códigos de doble autenticación (TOTP)? { #hirzla-gere-t-il-les-codes-de-double-authentification-totp }

Sí, desde la versión 1.1.0. El núcleo calcula los códigos TOTP, solos o asociados a una
contraseña, a partir de un enlace `otpauth://` o de una clave. La extensión todavía no rellena
los códigos en las páginas. Consulte [Códigos TOTP](../utiliser/totp.md).

### ¿Hirzla gestiona las llaves de acceso (passkeys)? { #hirzla-gere-t-il-les-cles-dacces-passkeys }

Sí, desde la versión 1.2.0, mediante la extensión de navegador. La función está desactivada de
forma predeterminada: usted la activa en la extensión. Una llave de acceso guardada en la bóveda
está menos protegida que una llave de seguridad física, algo que Hirzla le recuerda al crearla.
Consulte [Llaves de acceso](../utiliser/cles-d-acces.md).

### ¿Puedo abrir mi bóveda con Windows Hello, Touch ID o una llave FIDO2? { #puis-je-ouvrir-mon-coffre-avec-windows-hello-touch-id-ou-une-cle-fido2 }

Sí, desde la versión 1.1.0, en Réglages › Sécurité › Déverrouillage (*Ajustes › Seguridad ›
Desbloqueo*). Una llave FIDO2 debe admitir la extensión `hmac-secret`. Windows Hello y Touch ID
están desactivados de forma predeterminada porque se basan en algoritmos clásicos: usted los
autoriza tras una advertencia. La contraseña maestra sigue siendo válida en todo momento.
Consulte [Bloquear y desbloquear](../utiliser/deverrouillage.md).

### ¿Qué ocurre si olvido mi contraseña maestra? { #que-se-passe-t-il-si-joublie-mon-mot-de-passe-maitre }

Nadie puede restablecerla: no está almacenada en ninguna parte. Su único recurso es el kit de
recuperación, unos fragmentos de respaldo de los que un número mínimo vuelve a abrir la bóveda e
impone una nueva contraseña. Sin kit, la bóveda se pierde. Créelo en cuanto cree la bóveda.
Consulte [Kit de recuperación](../utiliser/recouvrement.md).

### ¿Cómo elijo una buena contraseña maestra? { #comment-choisir-un-bon-mot-de-passe-maitre }

Utilice una frase de contraseña de al menos seis palabras elegidas al azar, por ejemplo con el
modo **Frase de contraseña** del generador de Hirzla, y no la reutilice en
ningún otro sitio. La aplicación exige al menos 12 caracteres. Consulte
[Elegir una contraseña maestra](../guides/mot-de-passe-maitre.md).

### ¿Mis contraseñas se sincronizan entre mis dispositivos? { #mes-mots-de-passe-sont-ils-synchronises-entre-mes-appareils }

Solo los casilleros compartidos, en modo Servidor. El casillero personal de cada dispositivo nunca
se sincroniza: para disponer de secretos en otro equipo, guárdelos en un casillero compartido o
transfiera una exportación cifrada del casillero. En modo Self no hay sincronización. Consulte
[Modo Self y modo Servidor](../decouvrir/modes.md).

### ¿Puedo tener varias bóvedas? { #puis-je-avoir-plusieurs-coffres }

Sí, desde la versión 2.1.0: hasta 16 bóvedas por dispositivo, cada una con su contraseña, su
servidor y sus reglas. La aplicación las muestra en pestañas; crear, renombrar o quitar una
bóveda todavía se hace desde la línea de comandos. Consulte
[Varias bóvedas](../utiliser/plusieurs-coffres.md).

### ¿Cómo hago una copia de seguridad de mi bóveda? { #comment-sauvegarder-mon-coffre }

La bóveda es un archivo cifrado (`coffre.hirzla`): cópielo con regularidad en un soporte seguro,
preferiblemente después de salir de Hirzla. Una copia solo se abre con su contraseña maestra, una
llave FIDO2 registrada o el kit de recuperación; la de una bóveda vinculada al equipo solo se abre
en ese equipo, o con el kit. Para entregar secretos a alguien, utilice la exportación cifrada de
un casillero. Consulte
[Kit de recuperación y contraseña maestra](../utiliser/recouvrement.md).

## Seguridad { #securite }

### ¿Qué significa «poscuántico» para un gestor de contraseñas? { #que-signifie-post-quantique-pour-un-gestionnaire-de-mots-de-passe }

Significa que el cifrado también debe resistir a un futuro ordenador cuántico, que rompería RSA y
las curvas elípticas. Un atacante puede guardar hoy datos cifrados para descifrarlos más tarde.
Hirzla combina un algoritmo clásico y un algoritmo normalizado por el NIST: ML-KEM-1024 y
ML-DSA-87, con P-384. Consulte [Por qué lo poscuántico](../guides/post-quantique.md).

### ¿Todo es poscuántico en Hirzla? { #tout-est-il-post-quantique-dans-hirzla }

No. Windows Hello, Touch ID, las llaves de acceso y los códigos TOTP utilizan algoritmos clásicos
impuestos por terceros, y el canal TLS hacia el servidor utiliza X25519 con ML-KEM-768. Sus
secretos, en cambio, están cifrados de extremo a extremo en modo híbrido con ML-KEM-1024 para el
uso compartido, y con AES-256 en reposo. Consulte
[Criptografía poscuántica](../securite/cryptographie.md).

### ¿Puede el servidor leer mis contraseñas? { #le-serveur-peut-il-lire-mes-mots-de-passe }

No. `hirzlad` solo recibe operaciones cifradas y firmadas en los equipos; no posee ninguna clave
de casillero. En cambio, sí ve metadatos: identificadores de los casilleros y de los miembros,
tamaños, horas de conexión. Consulte
[Servidor ciego y transparencia de claves](../securite/serveur-aveugle.md).

### ¿Qué protege Hirzla y qué no protege? { #que-protege-hirzla-et-que-ne-protege-t-il-pas }

Protege sus secretos frente al robo del archivo de la bóveda, un servidor comprometido, la red y
un sitio de suplantación de identidad (phishing). No protege un equipo ya comprometido: un
programa malicioso activo mientras la bóveda está desbloqueada lee lo que usted lee. En un SSD, la
eliminación no garantiza el borrado físico. Consulte
[Modelo de amenazas y limitaciones](../securite/modele-de-menace.md).

### ¿Hirzla ha sido auditado? { #hirzla-a-t-il-ete-audite }

No por un tercero independiente. El proyecto ha realizado revisiones de seguridad internas,
publicadas en el repositorio, prueba sus primitivas con los vectores oficiales del NIST y hace
fuzzing. No es una auditoría externa. Consulte
[Pruebas, revisión y evaluación](../securite/evaluation.md).

### ¿Cómo compruebo que un archivo descargado es auténtico? { #comment-verifier-quun-fichier-telecharge-est-authentique }

Compare su suma con el archivo `SHA256SUMS` de la versión (`sha256sum -c`) y compruebe su
procedencia con `gh attestation verify`. El manifiesto de clientes, firmado con la clave híbrida
del editor, se verifica con la herramienta `hirzla-signer`. Consulte
[Verificar una descarga](../securite/verifier.md).

### ¿Por qué Windows o macOS muestran una advertencia durante la instalación? { #pourquoi-windows-ou-macos-affichent-ils-un-avertissement-a-linstallation }

Los instaladores no están firmados con un certificado Authenticode ni por Apple: por eso Windows
SmartScreen y macOS Gatekeeper muestran una advertencia. La autenticidad se basa en la clave del
editor de Hirzla, que el núcleo verifica en cada arranque. Consulte
[Solución de problemas](depannage.md).

### ¿Cómo informo de una vulnerabilidad de seguridad? { #comment-signaler-une-faille-de-securite }

No abra una incidencia pública. Utilice el
[aviso privado de GitHub](https://github.com/Phdhebde/Hirzla/security/advisories/new) o escriba a
contact@hirzla.fr con «Sécurité» en el asunto. El acuse de recibo llega en un plazo de 3 días
hábiles. Consulte [Informar de una vulnerabilidad](../securite/signaler.md).

## Equipos y administradores { #equipes-et-administrateurs }

### ¿Cómo comparto contraseñas en equipo? { #comment-partager-des-mots-de-passe-en-equipe }

Con el modo Servidor: usted instala `hirzlad` en su infraestructura, cada miembro vincula a él su
bóveda y, a continuación, un propietario crea casilleros compartidos y asigna roles (propietario,
gestor, editor, lector, usuario sin divulgación, auditor). Consulte
[Casilleros compartidos y roles](../equipe/casiers-partages.md).

### ¿Hirzla se puede autoalojar? { #hirzla-peut-il-etre-auto-heberge }

Sí, es el único modo de servidor: no existe ningún servicio en línea de Hirzla. `hirzlad` es un
archivo comprimido para Linux x86-64, sin dependencias de red, que arranca sellado y espera un
quórum de fragmentos entregados a depositarios. Consulte
[Visión general de la administración](../administrer/index.md).

### ¿Qué ocurre si un colaborador se marcha o pierde su ordenador? { #que-se-passe-t-il-si-un-collaborateur-part-ou-perd-son-ordinateur }

Retire al miembro de sus casilleros: la clave del casillero rota y las nuevas versiones le
resultan ilegibles. Un dispositivo perdido se revoca desde otro dispositivo del mismo miembro; el
dispositivo revocado borra sus casilleros compartidos cuando vuelve a conectarse. Lo que una
persona ya haya leído sigue siendo legible para ella: cambie los secretos afectados. Consulte
[Sus dispositivos](../equipe/appareils.md).

### ¿Puede el registro de auditoría ir a nuestro SIEM? { #le-journal-daudit-peut-il-aller-dans-notre-siem }

El registro de `hirzlad` está encadenado, firmado y es verificable sin conexión con
`hirzla-audit-verify`, que lo exporta en JSON, CEF o syslog por su salida estándar. `hirzlad` no
envía por sí mismo el registro a un SIEM: el transporte corre a cargo de sus herramientas.
Consulte [Registro de auditoría y SIEM](../administrer/audit.md).

### ¿El servidor es redundante? { #le-serveur-est-il-redondant }

No, todavía no: `hirzlad` funciona en un solo nodo. La replicación en tres nodos está decidida,
pero no programada. Una caída del servidor no detiene a nadie: cada equipo conserva sus
casilleros y sigue siendo utilizable, y después se sincroniza cuando el servidor vuelve. Consulte
[Copia de seguridad y restauración](../administrer/sauvegarde.md).

## Licencia y proyecto { #licence-et-projet }

### ¿Puedo usar Hirzla en mi empresa? { #puis-je-utiliser-hirzla-dans-mon-entreprise }

Sí, gratuitamente y sin trámites mientras no modifique el software. Si modifica `hirzlad` y hay
usuarios que lo utilizan a través de la red, la AGPL le exige ofrecerles el código fuente de su
versión. Consulte [Licencia](licence.md).

### ¿Está Hirzla certificado por la ANSSI? { #hirzla-est-il-certifie-par-lanssi }

No. Hirzla está diseñado según las recomendaciones de la ANSSI (la agencia nacional de
ciberseguridad de Francia), pero a día de hoy no está certificado ni cualificado. Se está
preparando un expediente de evaluación CSPN; la evaluación se ha aplazado. Consulte
[El proyecto](projet.md#evaluation-et-certification).

### ¿Qué diferencia hay con KeePass o Bitwarden? { #quelle-difference-avec-keepass-ou-bitwarden }

Como KeePass, Hirzla guarda una bóveda cifrada local, sin cuenta. Como Bitwarden, permite el uso
compartido cifrado de extremo a extremo en equipo; Hirzla solo existe en autoalojamiento, sin
servicio en línea. Se distingue por el cifrado híbrido poscuántico, el núcleo aislado, único
poseedor de las claves, y el registro de transparencia de claves. En cambio, todavía no tiene una aplicación móvil publicada.

### ¿Cómo contribuyo o contacto con el proyecto? { #comment-contribuer-ou-contacter-le-projet }

El código está abierto a contribuciones en GitHub, bajo condiciones (DCO y acuerdo de
contribución). Para cualquier otra pregunta: contact@hirzla.fr. Consulte
[Contribuir](../contribuer/index.md) y [El proyecto](projet.md).
