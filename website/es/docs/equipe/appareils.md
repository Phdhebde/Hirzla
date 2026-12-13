---
title: Sus dispositivos
description: Añada un equipo a su cuenta Hirzla en modo Servidor, revoque un dispositivo perdido o robado y sepa qué contraseñas cambiar tras la revocación.
---

# Sus dispositivos

En modo Servidor, su cuenta puede tener varios dispositivos: cada uno recibe sus casilleros
compartidos, con su propia bóveda y su propia contraseña maestra. La tarjeta **Serveur › Vos
appareils** (*Servidor › Sus dispositivos*) los lista y permite revocar un dispositivo perdido,
robado o eliminado. Estas funciones están disponibles desde la versión 2.1.0, al igual que el
registro de un dispositivo (ADR 0081, en francés, anunciado en las notas de la 2.0.0, que no
llegó a publicarse).

## Dispositivo de certificación { #appareil-de-certification }

El equipo que se unió primero al servidor posee su **clave de miembro**: es un **dispositivo de
certificación**. Solo él puede añadir un dispositivo a su cuenta y revocar un dispositivo. Un
dispositivo añadido después **nunca** es dispositivo de certificación: lee y escribe en sus
casilleros compartidos, pero no puede registrar ni revocar.

## La lista de sus dispositivos { #la-liste-de-vos-appareils }

**Serveur › Vos appareils** muestra los dispositivos inscritos a su nombre, tal como este
equipo los conoce desde la última sincronización:

- «Ce poste» (*este equipo*) en primer lugar y, después, «Appareil» (*dispositivo*) seguido del
  comienzo de su identificador;
- el **código** que mostraba el dispositivo cuando se unió a su cuenta (20 caracteres en grupos
  de cinco): es lo que le permite reconocer un teléfono o un equipo;
- la fecha de inscripción y, después, el número de casilleros que lee, o «révoqué»
  (*revocado*);
- un botón **Révoquer** (*Revocar*) para cada uno de los demás dispositivos activos.

![Tarjeta Vos appareils: este equipo y, después, otro dispositivo activo](/assets/captures/vos-appareils-clair.webp){ .capture width="1296" height="732" loading="lazy" }

Por línea de comandos: `hirzla appareil liste`.

## Añadir un dispositivo { #ajouter-un-appareil }

En la versión 2.2.0, el dispositivo que se añade es un **equipo** en el que usted usa la
**línea de comandos**. La aplicación de escritorio sabe certificar un nuevo dispositivo, pero no
puede ser ella misma el nuevo dispositivo: su primer inicio solo ofrece crear una bóveda.

Necesita: el enlace de invitación del servidor (el mismo que para unirse), su dispositivo de
certificación a mano y al menos **un casillero compartido** en su cuenta.

**En el nuevo equipo** (N):

1. Ejecute `hirzla coffres enroler ALIAS LIEN` en un terminal (ALIAS es el nombre local de la
   nueva bóveda; LIEN, el enlace `hirzla-invitation:…` o `@archivo`).
2. El comando muestra un **código de control** de 20 caracteres y espera 10 minutos como
   máximo.

**En el dispositivo de certificación** (E), en la aplicación:

3. Abra **Serveur › Ajouter un appareil** (*Servidor › Añadir un dispositivo*).
4. Introduzca el código en **Code affiché par l'appareil** (*Código mostrado por el
   dispositivo*) y haga clic en **Chercher l'appareil** (*Buscar el dispositivo*).
5. La aplicación muestra la **Empreinte de votre clé de membre** (*Huella de su clave de
   miembro*). Compárela, carácter por carácter, con la que muestra el nuevo equipo. Si son
   idénticas, haga clic en **Les empreintes sont identiques : ajouter** (*Las huellas son
   idénticas: añadir*); si no, en **Annuler** (*Cancelar*): alguien se interpone.
6. La aplicación muestra «Appareil certifié. Terminez sur l'appareil (mot de passe maître) ;
   ce poste attend…» (*dispositivo certificado; termine en el dispositivo, con la contraseña
   maestra; este equipo espera…*).

**De nuevo en el nuevo equipo**:

7. Escriba `oui` si las huellas son idénticas.
8. Elija la **contraseña maestra** de esta nueva bóveda (dos veces). Es propia de este
   dispositivo.
9. El comando responde «Appareil enrôlé : le coffre est rattaché à votre compte et
   synchronisé.» (*dispositivo registrado: la bóveda está vinculada a su cuenta y sincronizada*).
   El dispositivo de certificación indica «Appareil ajouté à N casier(s) partagé(s).»
   (*dispositivo añadido a N casilleros compartidos*).

Por línea de comandos, el dispositivo de certificación realiza los pasos 3 a 6 con
`hirzla appareil ajouter CODE`, y `hirzla serveur invitation` muestra el enlace (con un código
QR en un terminal). El botón **Afficher le lien d'invitation en code QR** (*Mostrar el enlace de
invitación como código QR*) de la aplicación hace lo mismo.

!!! warning "Limitación"
    - El nuevo dispositivo recibe sus **casilleros compartidos**, no el casillero personal del
      dispositivo de certificación: cada dispositivo tiene el suyo.
    - La cita dura **10 minutos**. Pasado ese plazo: «L'appareil ne s'est pas présenté en
      10 minutes : recommencez.» (*el dispositivo no se ha presentado en 10 minutos: vuelva a
      empezar*).
    - Sin casillero compartido en su cuenta, la adición se rechaza. Cree primero un casillero
      compartido (consulte [Casilleros compartidos y roles](casiers-partages.md)).
    - Un servidor en versión 1.x rechaza el registro del dispositivo: «Ce serveur ne permet pas encore
      l'enrôlement» (*este servidor aún no permite el registro del dispositivo*).

!!! note "En desarrollo"
    Fuera de los archivos publicados: las aplicaciones Android e iOS, cuya pantalla «Rejoindre
    mon compte» (*Unirme a mi cuenta*) desempeña el papel del nuevo dispositivo. La tarjeta
    **Ajouter un appareil** ya menciona un teléfono; en la versión 2.2.0, solo un equipo con la
    línea de comandos puede unirse a su cuenta. Consulte [Teléfonos](../installer/telephones.md).

## Revocar un dispositivo { #revoquer-un-appareil }

1. Desde un **dispositivo de certificación**, abra **Serveur › Vos appareils** y sincronice.
2. Reconozca el dispositivo por su código y haga clic en **Révoquer** en su línea.
3. Lea la confirmación **Révoquer cet appareil ?** (*¿Revocar este dispositivo?*) y haga clic
   en **Révoquer**.
4. La aplicación indica «Appareil révoqué dans N casier(s). Leur clé a tourné.» (*dispositivo
   revocado en N casilleros; su clave ha rotado*) y muestra la lista de **secrets à changer**
   (*secretos que cambiar*).

![Vos appareils tras una revocación: dispositivos revocados y lista de secretos que cambiar](/assets/captures/appareil-revoque-clair.webp){ .capture width="1296" height="1308" loading="lazy" }

Qué hace la revocación:

- se firma con su clave de miembro y se publica en cada casillero en el que figura el
  dispositivo;
- la clave de cada uno de esos casilleros **rota**: el dispositivo ya no lee las nuevas
  versiones;
- se inscribe en el registro de transparencia de claves, aunque el dispositivo no figure en
  ningún casillero;
- es **definitiva**: un dispositivo revocado no vuelve. Para reutilizarlo, añádalo como un
  dispositivo nuevo.

Desde un dispositivo que no es de certificación: «Ce poste ne détient pas votre clé de membre.
Révoquez l'appareil depuis un appareil de certification.» (*este equipo no posee su clave de
miembro; revoque el dispositivo desde un dispositivo de certificación*).

Por línea de comandos: `hirzla appareil revoquer APPAREIL` (confirmación con `oui`, o `--oui`
fuera de un terminal).

### Los secretos que cambiar { #les-secrets-a-changer }

Tras la revocación, el recuadro lista los secretos de los casilleros que el dispositivo podía
leer: «L'appareil révoqué ne recevra plus rien. Ce qu'il lisait déjà, il a pu le copier :
changez ces mots de passe sur leurs sites ou leurs machines, puis mettez-les à jour ici.» (*el
dispositivo revocado ya no recibirá nada; lo que ya leía pudo copiarlo: cambie estas
contraseñas en sus sitios o máquinas y actualícelas aquí*). Cámbielas empezando por las más
sensibles.

## Borrado al revocar { #effacement-a-la-revocation }

En su siguiente conexión al servidor, un dispositivo revocado verifica su revocación firmada y,
después, **borra sus casilleros compartidos** y su vinculación al servidor. Su casillero
personal y su bóveda se conservan; vuelve al modo Self. La aplicación muestra en él: «Ce poste a
été révoqué depuis un autre de vos appareils. Les casiers partagés en ont été effacés ; votre
casier personnel est gardé. Pour les retrouver, ajoutez ce poste à votre compte comme un nouvel
appareil.» (*este equipo ha sido revocado desde otro de sus dispositivos; se han borrado de él
los casilleros compartidos y se conserva su casillero personal; para recuperarlos, añada este
equipo a su cuenta como un dispositivo nuevo*).

!!! warning "Limitación"
    El borrado es **cooperativo**: requiere un servidor en versión 2.1.0 o posterior, y un
    dispositivo que se vuelva a conectar con una versión honesta de Hirzla. Un dispositivo que
    permanece sin conexión, o cuyo software ha sido modificado, conserva su copia. Lo que leyó
    antes pudo copiarlo: solo el cambio de contraseñas y la rotación de claves le protegen.

## Dispositivo perdido o robado { #appareil-perdu-ou-vole }

1. Desde otro dispositivo de certificación, **revóquelo** de inmediato (véase más arriba). La
   bóveda del dispositivo perdido sigue cifrada con su contraseña maestra, pero la revocación le
   impide leer lo que se escriba después.
2. **Cambie los secretos** de la lista mostrada tras la revocación, en sus sitios y sus
   máquinas, y después en Hirzla.
3. Avise al responsable de seguridad de su organización.

Si el dispositivo perdido era su **único** dispositivo de certificación, ya no puede revocar ni
añadir dispositivos por sí mismo. Pida a los propietarios de sus casilleros compartidos que le
retiren de cada uno de ellos (la clave rota) y acuerde con el administrador qué hacer con su
cuenta. El [kit de recuperación](../utiliser/recouvrement.md) solo desbloquea la bóveda si aún
conserva una copia de su archivo.

!!! warning "Aún no disponible"
    Especificada (ADR 0084, en francés) pero todavía no programada: la aprobación de otro de sus
    dispositivos antes de cada apertura de un casillero compartido, que protegería también un
    dispositivo robado junto con su contraseña. La recuperación de una cuenta mediante
    depositarios (`roles.md`, en francés) está programada en una biblioteca, pero no está
    expuesta ni en la aplicación ni en la línea de comandos.

## Si aparece un dispositivo desconocido { #si-un-appareil-inconnu-apparait }

El registro de transparencia de claves indica «Appareil inconnu inscrit à votre nom»
(*dispositivo desconocido inscrito a su nombre*) cuando un dispositivo que usted no ha registrado
figura con su identidad. La alerta incluye un botón **Révoquer cet appareil** (*Revocar este
dispositivo*). Revóquelo si no lo reconoce y avise a su responsable de seguridad. Consulte
[Alertas del modo Servidor](alertes.md).
