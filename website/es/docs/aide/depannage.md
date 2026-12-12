---
title: Solución de problemas
description: "Solución de problemas de Hirzla: SmartScreen, Gatekeeper, acceso denegado por el núcleo, host nativo no encontrado, Touch ID, FIDO2, servidor inaccesible."
---

# Solución de problemas

Esta página le ayuda a resolver los problemas habituales de Hirzla 2.2.0 a partir del mensaje
exacto que aparece en pantalla. La aplicación está en francés: busque el mensaje francés con
++ctrl+f++ en su navegador; cada mensaje va acompañado de su traducción. Los mensajes de la línea
de comandos son los mismos, con minúscula inicial y el prefijo `hirzla :`.

## Instalación { #installation }

### Windows: «Windows protegió su PC» { #windows-windows-a-protege-votre-ordinateur }

Los instaladores no están firmados con Authenticode: Windows SmartScreen muestra una advertencia
la primera vez que se ejecuta el MSI.

1. Compruebe primero el archivo ([Verificar una descarga](../securite/verifier.md)).
2. Haga clic en **Más información** y, a continuación, en **Ejecutar de todas formas**.

Después, el propio núcleo controla la autenticidad de los ejecutables instalados mediante el
manifiesto de clientes firmado con la clave del editor.

### macOS: Gatekeeper bloquea el paquete { #macos-le-paquet-est-bloque-par-gatekeeper }

El paquete `.pkg` no está firmado por Apple. Si macOS se niega a abrirlo:

1. Haga clic en **OK** en la advertencia.
2. Abra Ajustes del Sistema › Privacidad y seguridad y haga clic en **Abrir igualmente** junto al
   paquete de Hirzla.
3. Vuelva a abrir el paquete.

También puede instalarlo desde la línea de comandos:
`sudo installer -pkg Hirzla_2.2.0_aarch64.pkg -target /`. Según la versión de macOS, es posible
que el clic derecho › **Abrir** ya no baste. Consulte [Instalar en macOS](../installer/macos.md).

!!! warning "Limitación"
    No instale Hirzla arrastrando `Hirzla.app` a otra ubicación: el paquete también coloca el
    manifiesto de clientes en `/Library/Application Support/Hirzla/`, sin el cual el núcleo se
    niega a arrancar. Solo se admiten los Mac con chip de Apple.

### Linux: faltan dependencias { #linux-dependances-manquantes }

El paquete deb requiere `libudev1`, `libayatana-appindicator3-1`, `libwebkit2gtk-4.1-0` y
`libgtk-3-0`, además de glibc 2.34 o posterior. Instale el archivo con
`sudo apt install ./Hirzla_2.2.0_amd64.deb` (o `dnf install` para el rpm), que resuelve las
dependencias. En una distribución demasiado antigua, utilice el archivo comprimido de la línea de
comandos. Consulte [Instalar en Linux](../installer/linux.md).

## Arranque y núcleo { #demarrage-et-noyau }

| Mensaje | Causa | Qué hacer |
| --- | --- | --- |
| « Accès refusé : cette application n'est pas autorisée à parler au noyau. Si Hirzla vient d'être mis à jour, le noyau de la version précédente tourne encore : fermez votre session ou redémarrez le poste. Sinon, réinstallez Hirzla. » (*Acceso denegado: esta aplicación no está autorizada a comunicarse con el núcleo. Si Hirzla se acaba de actualizar, el núcleo de la versión anterior sigue en ejecución: cierre la sesión o reinicie el equipo. Si no, reinstale Hirzla.*) | Justo después de una actualización, el núcleo antiguo sigue en ejecución; o bien un ejecutable se ha movido, sustituido o mezclado con otra versión | Cierre la sesión o reinicie. Si el mensaje persiste, reinstale Hirzla desde un archivo verificado. |
| « Le noyau Hirzla ne répond pas et n'a pas pu être démarré. » (*El núcleo de Hirzla no responde y no se ha podido iniciar.*) (pantalla « Le noyau ne répond pas », *El núcleo no responde*) | `hirzla-core` no está presente o fue rechazado al arrancar | Haga clic en **Réessayer** (*Reintentar*). Si no funciona, reinstale: el núcleo debe estar en la misma carpeta que la aplicación. |
| « Le processus à l'écoute n'est pas le noyau Hirzla attendu, ou son point de connexion n'est pas réservé à votre compte. Rien ne lui a été envoyé. » (*El proceso a la escucha no es el núcleo de Hirzla esperado, o su punto de conexión no está reservado a su cuenta. No se le ha enviado nada.*) | El núcleo no coincide con el manifiesto de clientes, u otro proceso ocupa su punto de conexión | Reinstale desde un archivo verificado. Si el problema se repite, trátelo como un incidente de seguridad. |
| `hirzla : la signature du noyau n'est pas reconnue (éditeur différent ou manifeste des clients non conforme) : connexion refusée, rien n'a été envoyé.` (*la firma del núcleo no se reconoce: conexión rechazada, no se ha enviado nada*) | El núcleo contiguo no está firmado con la misma clave del editor | No mezcle ejecutables de versiones u orígenes distintos. Reinstale. |
| « Le noyau ne prend pas en charge cette version de l'application. » (*El núcleo no admite esta versión de la aplicación.*) | Aplicación y núcleo de versiones distintas | Reinstale la misma versión de todos los componentes. |
| « La connexion au noyau a été perdue. Redémarrez l'application pour la rétablir. » (*Se ha perdido la conexión con el núcleo. Reinicie la aplicación para restablecerla.*) | El núcleo se ha detenido | Vuelva a abrir la aplicación. |
| « Le fichier de ce coffre est introuvable à l'emplacement inscrit. » (*No se encuentra el archivo de esta bóveda en la ubicación registrada.*) | El archivo de la bóveda se ha movido o eliminado | Vuelva a colocar el archivo en su sitio o restaure una copia de seguridad. |

## Abrir la bóveda { #ouvrir-le-coffre }

| Mensaje | Qué hacer |
| --- | --- |
| « Déverrouillage refusé : mot de passe incorrect, ou coffre altéré. » (*Desbloqueo denegado: contraseña incorrecta o bóveda alterada.*) | Compruebe la distribución del teclado y la advertencia « Verrouillage des majuscules activé. » (*Bloqueo de mayúsculas activado.*). |
| « Trop d'essais. Réessayez dans N s. » (*Demasiados intentos. Vuelva a intentarlo dentro de N s.*) | Tras tres fallos, el núcleo impone una espera creciente, de hasta 300 segundos. El botón **Ouvrir** (*Abrir*) muestra la cuenta atrás. |
| « Le coffre a été verrouillé : inactivité, mise en veille ou verrouillage de la session. » (*La bóveda se ha bloqueado: inactividad, suspensión o bloqueo de la sesión.*) | Comportamiento normal; ajuste los plazos en Réglages › Sécurité › Coffre (*Ajustes › Seguridad › Bóveda*). |
| « Le coffre est corrompu ou a été modifié. » (*La bóveda está dañada o ha sido modificada.*) | No modifique el archivo; restaure una copia de seguridad. |

Contraseña olvidada: solo el [kit de recuperación](../utiliser/recouvrement.md) vuelve a abrir la
bóveda, mediante el enlace **Mot de passe perdu ? Ouvrir avec le kit de recouvrement**
(*¿Ha perdido la contraseña? Abrir con el kit de recuperación*). Sin kit, nadie puede volver a
abrir la bóveda.

## Windows Hello, Touch ID, llave FIDO2 { #windows-hello-touch-id-cle-fido2 }

| Mensaje o síntoma | Qué hacer |
| --- | --- |
| « Windows Hello et Touch ID sont désactivés par défaut. Autorisez-les dans Réglages › Déverrouillage, après avoir lu l'avertissement. » (*Windows Hello y Touch ID están desactivados de forma predeterminada. Autorícelos en Ajustes › Desbloqueo, después de leer la advertencia.*) | Abra Réglages › Sécurité › Déverrouillage (*Ajustes › Seguridad › Desbloqueo*), marque **Autoriser Windows Hello / Touch ID** (*Autorizar Windows Hello / Touch ID*), lea la advertencia poscuántica y confirme. |
| Touch ID siempre rechazado, sin solicitud de huella | Defecto de la versión 1.1.0, corregido en la 1.1.1. Actualice; los métodos ya añadidos siguen siendo válidos. |
| En Windows 11, al añadir una llave FIDO2 falla con «Se produjo un problema al conectar con tu llave de acceso» | Defecto de las versiones 1.1.0 y 1.1.1, corregido en la 1.1.2. Actualice. |
| « Cette méthode n'est pas disponible sur ce poste : matériel absent, système trop ancien ou prise en charge non incluse. » (*Este método no está disponible en este equipo: falta el hardware, el sistema es demasiado antiguo o la compatibilidad no está incluida.*) | No se detecta el hardware. Una llave FIDO2 debe admitir la extensión `hmac-secret`. |
| « La clé matérielle n'existe plus ou ne correspond plus (réinitialisée, empreintes modifiées, autre clé présentée). Ouvrez le coffre avec le mot de passe maître, retirez cette méthode puis ajoutez-la de nouveau. » (*La llave de hardware ya no existe o ya no coincide (restablecida, huellas modificadas, otra llave presentada). Abra la bóveda con la contraseña maestra, quite este método y vuelva a añadirlo.*) | Siga el mensaje. Modificar sus huellas de Touch ID o restablecer Windows Hello invalida el método. |
| « Code PIN de la clé de sécurité requis ou incorrect. » (*PIN de la llave de seguridad necesario o incorrecto.*) | Introduzca el PIN de la llave en **Code PIN de la clé de sécurité** (*PIN de la llave de seguridad*). |
| « La clé de sécurité est bloquée après trop de codes PIN erronés. Ouvrez le coffre avec le mot de passe maître. » (*La llave de seguridad está bloqueada tras demasiados PIN erróneos. Abra la bóveda con la contraseña maestra.*) | Abra con la contraseña; desbloquee o restablezca la llave con la herramienta de su fabricante y vuelva a añadirla. |
| Al abrir solo se ofrece un método de hardware | La pantalla ofrece el primer método utilizable en este equipo. Los demás siguen siendo válidos. |
| Una bóveda vinculada al equipo aparece como « Méthode inconnue » (*Método desconocido*) en Réglages › Sécurité › Déverrouillage | Limitación de la aplicación 2.2.0: la bóveda vinculada se gestiona desde la línea de comandos (`hirzla methods`). Se abre con normalidad con la contraseña maestra. Corregido en la próxima versión. |

En todos los casos, la contraseña maestra siempre abre la bóveda.

## Extensión de navegador { #extension-de-navigateur }

| Mensaje | Qué hacer |
| --- | --- |
| « L'hôte Hirzla n'est pas installé pour ce navigateur. Voir la notice d'installation de l'extension. » (*El host de Hirzla no está instalado para este navegador. Consulte las instrucciones de instalación de la extensión.*) | Falta el manifiesto del host nativo o es incorrecto. Vea más abajo. |
| « Le noyau Hirzla n'est pas démarré. Ouvrez le coffre avec l'application ou « hirzla unlock ». » (*El núcleo de Hirzla no está iniciado. Abra la bóveda con la aplicación o con «hirzla unlock».*) | Abra su bóveda. |
| « Le coffre est verrouillé. Ouvrez-le avec l'application ou « hirzla unlock », puis rouvrez Hirzla. » (*La bóveda está bloqueada. Ábrala con la aplicación o con «hirzla unlock» y vuelva a abrir Hirzla.*) | La extensión nunca abre la bóveda: ábrala en la aplicación y vuelva a abrir la extensión. |
| « Ouvrez Hirzla sur ce poste. » (*Abra Hirzla en este equipo.*) | El botón **Ouvrir Hirzla** (*Abrir Hirzla*) trae al frente la ventana de la aplicación, pero no la inicia. Inicie la aplicación. |
| « Aucun identifiant enregistré pour ce site exact. » (*No hay ningún inicio de sesión guardado para este sitio exacto.*) | La dirección guardada debe tener exactamente el mismo nombre de host que la página: ni subdominio, ni dominio principal, ni «www.» de más o de menos. Corrija las direcciones del secreto. |
| « Hirzla ne remplit que les pages servies en https. » (*Hirzla solo rellena páginas servidas por https.*) | Comportamiento intencionado: no se rellena ninguna página en `http`. |
| « Remplissage refusé : le champ de mot de passe est masqué ou recouvert. » (*Autorrelleno denegado: el campo de contraseña está oculto o tapado.*) | El campo debe estar visible; desplácese por la página o cierre la ventana que lo tapa. |
| « Remplissage refusé : seul le document principal de la page est rempli. » (*Autorrelleno denegado: solo se rellena el documento principal de la página.*) | El formulario está en un marco integrado: Hirzla no lo rellena. Copie la contraseña desde la aplicación. |
| « Le processus à l'écoute n'est pas le noyau Hirzla attendu : connexion refusée. » (*El proceso a la escucha no es el núcleo de Hirzla esperado: conexión rechazada.*) | Consulte la sección Arranque y núcleo. |
| « Un identifiant avec ce nom existe déjà pour ce site. Modifiez-le dans l'application. » (*Ya existe un inicio de sesión con este nombre para este sitio. Modifíquelo en la aplicación.*) | La extensión nunca sustituye un inicio de sesión existente. |
| La extensión ha desaparecido al reiniciar Firefox | Se carga como complemento temporal: vuelva a cargarla desde `about:debugging`. Todavía no existe ningún paquete firmado por Mozilla. |

### No se encuentra el host nativo { #lhote-natif-est-introuvable }

Ningún instalador coloca el manifiesto del host nativo: hay que hacerlo a mano. Compruebe:

1. El archivo se llama `hirzla.native_host.json` y está en la carpeta del navegador
   correspondiente (en Windows, la clave del registro
   `HKCU\Software\…\NativeMessagingHosts\hirzla.native_host` apunta a él).
2. Su campo `path` es la ruta absoluta de `hirzla-native-host`: `C:\Program Files\Hirzla\hirzla-native-host.exe`,
   `/usr/bin/hirzla-native-host` o `/Applications/Hirzla.app/Contents/MacOS/hirzla-native-host`.
3. Para Chromium, Chrome, Edge o Brave, `allowed_origins` contiene el identificador actual de la
   extensión (`chrome://extensions`). Este identificador depende de la carpeta desde la que se
   cargó la extensión: si ha cambiado, actualice el manifiesto.
4. Para Firefox, `allowed_extensions` contiene `extension@hirzla.invalid`.
5. Un navegador instalado como Snap o Flatpak no suele poder iniciar el host nativo: utilice un
   paquete deb, rpm o el del editor del navegador.
6. `hirzla-native-host` debe permanecer en la misma carpeta que `hirzla-core`.

Las carpetas exactas de cada navegador figuran en [Instalar la extensión](../installer/extension.md).

## Modo Servidor { #mode-serveur }

| Mensaje | Causa | Qué hacer |
| --- | --- | --- |
| « Serveur injoignable, ou connexion sécurisée impossible. Vérifiez l'adresse et le réseau, puis réessayez. Vos secrets restent disponibles sur ce poste. » (*Servidor inaccesible o conexión segura imposible. Compruebe la dirección y la red y vuelva a intentarlo. Sus secretos siguen disponibles en este equipo.*) | Dirección o puerto incorrectos (7443 por defecto), cortafuegos, certificado del servidor que no cubre el nombre utilizado, autoridad de certificación equivocada o servidor detenido | Compruebe la dirección y la red. Un servidor reiniciado permanece sellado mientras sus depositarios no lo hayan desellado: avise al administrador si la situación se prolonga. |
| « L'empreinte du serveur n'est pas encore confirmée : rien n'est envoyé au serveur avant. Comparez-la avec celle que vous a transmise l'administrateur, puis confirmez-la. » (*La huella del servidor aún no está confirmada: no se envía nada al servidor antes de ello. Compárela con la que le ha transmitido el administrador y confírmela.*) | Paso normal de la vinculación | Copie la huella que le ha transmitido el administrador por un canal distinto de la red. |
| « Empreinte inattendue : elle ne correspond pas à la clé présentée. Rien n'a été enregistré ni envoyé. Vérifiez l'empreinte auprès de son détenteur par un autre canal ; si elle est exacte, quelqu'un s'interpose peut-être entre vous et le serveur. » (*Huella inesperada: no coincide con la clave presentada. No se ha guardado ni enviado nada. Compruebe la huella con su titular por otro canal; si es correcta, puede que alguien se esté interponiendo entre usted y el servidor.*) | Error de escritura o interceptación | Vuelva a comprobar la huella de viva voz. Si es correcta, no continúe y avise a su equipo de seguridad. |
| « Lien d'invitation non valide ou altéré. Demandez-le à nouveau à l'administrateur du serveur, ou saisissez l'adresse, l'autorité et l'empreinte séparément. » (*Enlace de invitación no válido o alterado. Vuelva a pedírselo al administrador del servidor, o introduzca la dirección, la autoridad y la huella por separado.*) | Enlace truncado o modificado | Siga el mensaje. |
| « Le serveur refuse ce poste. Si votre compte n'existe pas encore, transmettez votre identité à son administrateur, puis synchronisez. Si ce poste a été révoqué depuis un autre de vos appareils, c'est définitif : il ne recevra plus rien. » (*El servidor rechaza este equipo. Si su cuenta aún no existe, transmita su identidad a su administrador y sincronice. Si este equipo se revocó desde otro de sus dispositivos, es definitivo: ya no recibirá nada.*) | Cuenta aún no creada, o equipo revocado | Transmita su identidad al administrador, o añada este equipo como nuevo dispositivo. |
| « Ce poste a été révoqué depuis un autre de vos appareils. Les casiers partagés en ont été effacés ; votre casier personnel est gardé. Pour les retrouver, ajoutez ce poste à votre compte comme un nouvel appareil. » (*Este equipo se revocó desde otro de sus dispositivos. Los casilleros compartidos se han borrado de él; su casillero personal se conserva. Para recuperarlos, añada este equipo a su cuenta como nuevo dispositivo.*) | Revocación recibida y verificada | Consulte [Sus dispositivos](../equipe/appareils.md). |
| « Accès perdu : le serveur ne vous sert plus ce casier. Demandez l'accès à son propriétaire. » (*Acceso perdido: el servidor ya no le entrega este casillero. Solicite acceso a su propietario.*) | Le han retirado del casillero | Solicite acceso al propietario. |
| « Registre des clés suspect : la clé de ce membre n'est pas prouvée par le registre de transparence, ou le serveur présente un registre incohérent. Le partage est suspendu. Prévenez votre administrateur de sécurité. » (*Registro de claves sospechoso: la clave de este miembro no está probada por el registro de transparencia, o el servidor presenta un registro incoherente. El uso compartido queda suspendido. Avise a su administrador de seguridad.*) (banda « Registre suspect : partage suspendu », *Registro sospechoso: uso compartido suspendido*) | El registro de transparencia que presenta el servidor es incoherente, o una clave no está probada en él | Sus casilleros siguen siendo legibles y modificables, pero no es posible compartir nada nuevo. El estado no vuelve a ser correcto por sí solo: avise a su administrador de seguridad. |
| « Écritures gelées dans ce casier : une révocation annoncée par le registre des clés n'a pas été reçue depuis plus d'une heure. Synchronisez ; si le gel persiste, prévenez votre administrateur de sécurité. La lecture reste possible. » (*Escrituras congeladas en este casillero: una revocación anunciada por el registro de claves no se ha recibido desde hace más de una hora. Sincronice; si la congelación persiste, avise a su administrador de seguridad. La lectura sigue siendo posible.*) | Falta una revocación anunciada | Sincronice. La congelación se levanta sola cuando llega la revocación. |
| « Accès refusé : votre rôle dans ce casier ne permet pas cette action, ou elle exige l'accord de plusieurs propriétaires. » (*Acceso denegado: su rol en este casillero no permite esta acción, o esta exige la aprobación de varios propietarios.*) | Rol insuficiente, o quórum necesario | Consulte [Aprobaciones y quórum](../equipe/accords.md). |
| « Quota du serveur dépassé. Prévenez son administrateur. » (*Cuota del servidor superada. Avise a su administrador.*) | Se ha alcanzado el límite de almacenamiento del casillero | Avise al administrador. |

Las alertas del registro de transparencia se detallan en
[Cuarentena, congelación, registro sospechoso](../equipe/alertes.md).

## Linux { #linux }

- **La bóveda no se bloquea al suspender el equipo**: en Linux, la suspensión y el bloqueo de
  sesión los detecta la aplicación de escritorio. Debe estar en ejecución.
- **Cerrar la ventana detiene Hirzla**: sin área de notificación (GNOME sin extensión), cerrar la
  ventana bloquea la bóveda y sale de la aplicación. Es intencionado.
- **« Attention : la mémoire du noyau n'est pas verrouillée ; des secrets peuvent être écrits dans
  le fichier d'échange. »** (*Atención: la memoria del núcleo no está bloqueada; pueden escribirse
  secretos en el archivo de intercambio.*, mostrado por `hirzla status`): inicie el núcleo con un
  límite de memoria bloqueada ilimitado (`LimitMEMLOCK=infinity` en una unidad systemd) o cifre el
  archivo de intercambio.
- **`hirzla : presse-papiers indisponible. Utilisez --stdout pour écrire le secret sur la sortie
  standard.`** (*portapapeles no disponible; use --stdout para escribir el secreto en la salida
  estándar*): la CLI no gestiona el portapapeles en Wayland puro, solo en X11 o XWayland.
- **No aparece el botón « Saisir dans une application… »** (*Escribir en una aplicación…*): la
  escritura automática requiere X11; no existe en Wayland puro ni en macOS.

## Importación { #import }

Los mensajes de importación se explican en [Importar por CSV](../guides/migrer-csv.md#format-du-fichier)
y [Pasar de KeePass a Hirzla](../guides/quitter-keepass.md#bases-acceptees).

## Informar de un problema { #signaler-un-probleme }

- Un fallo de funcionamiento: abra una [incidencia en GitHub](https://github.com/Phdhebde/Hirzla/issues/new/choose)
  con la versión (`hirzla --version`, o Réglages › Sécurité › Coffre), el sistema y el mensaje
  exacto, sin ningún secreto.
- Una vulnerabilidad: **no** abra una incidencia pública; consulte
  [Informar de una vulnerabilidad](../securite/signaler.md).
