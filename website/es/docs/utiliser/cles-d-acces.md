---
title: Llaves de acceso (passkeys)
description: "Cree y use llaves de acceso (passkeys) guardadas en la bóveda de Hirzla desde la extensión: activación, inicio de sesión, phishing y limitaciones."
---

# Llaves de acceso (passkeys)

Hirzla puede crear y guardar sus llaves de acceso (passkeys, norma WebAuthn) en la bóveda y luego
usarlas para iniciar sesión en los sitios. Todo pasa por la extensión de navegador, y el modo está
**desactivado de forma predeterminada**. La clave privada nunca sale del núcleo: es él quien firma
para el sitio, después de su clic. Disponible desde la versión 1.2.0.

Necesita la extensión de Hirzla y su host nativo instalados: consulte
[Instalar la extensión](../installer/extension.md).

## Activar el modo Llaves de acceso { #activer-le-mode-cles-dacces }

1. Abra la ventana de la extensión (icono de Hirzla o ++alt+shift+h++).
2. En la tarjeta **Clés d'accès** (*Llaves de acceso*), que indica «Désactivées : Hirzla ne lit
   aucune page.» (*Desactivadas: Hirzla no lee ninguna página.*), haga clic en **Activer**
   (*Activar*).
3. El navegador le pide que autorice la extensión en todos los sitios `https`: acepte.
4. La tarjeta indica «Activées : Hirzla propose ses clés d'accès sur les sites en https.»
   (*Activadas: Hirzla ofrece sus llaves de acceso en los sitios https.*).

Para ver las solicitudes de inicio de sesión de los sitios, la extensión debe colocar un pequeño
script en cada página `https` (solo en el marco principal). Por eso el modo está desactivado de
forma predeterminada: mientras lo esté, Hirzla no lee ninguna página. **Désactiver**
(*Desactivar*) retira esos scripts y devuelve el permiso al navegador.

!!! warning "Limitación"
    En la versión 2.2.0, la solicitud de permiso del navegador suele cerrar la ventana de la
    extensión antes de que termine la activación. Si la tarjeta sigue indicando «Désactivées»
    cuando vuelve a abrirla, haga clic de nuevo en **Activer**: el permiso ya está concedido y no
    se vuelve a preguntar nada. Después, vuelva a cargar las pestañas que ya estaban abiertas.

!!! info "Próxima versión"
    Disponible en la rama de desarrollo, todavía no en una versión publicada (2.2.0). La extensión
    activa el modo aunque la solicitud del navegador cierre su ventana, y lo extiende a las
    pestañas `https` ya abiertas.

## Crear una llave de acceso { #creer-une-cle-dacces }

1. Con la bóveda desbloqueada, en el sitio, elija crear una llave de acceso (a menudo en la
   configuración de seguridad de su cuenta).
2. Se abre una ventana «Nouvelle clé d'accès» (*Nueva llave de acceso*) de Hirzla: «Créer une clé
   d'accès Hirzla pour ce site :» (*Crear una llave de acceso de Hirzla para este sitio:*), con el
   nombre del sitio y de la cuenta.
3. Compruebe el sitio que aparece arriba y haga clic en **Créer la clé d'accès** (*Crear la llave
   de acceso*).

La llave se guarda en el casillero personal de su bóveda (con varias bóvedas desbloqueadas: la
bóveda predeterminada si está desbloqueada; si no, la primera bóveda desbloqueada). Como todo el
casillero personal, permanece en este dispositivo: no se envía al servidor en modo Servidor.

!!! info "Próxima versión"
    Disponible en la rama de desarrollo, todavía no en una versión publicada (2.2.0). La ventana
    de creación ofrece las listas «Casier» (*Casillero*) y «Dossier» (*Carpeta*) para elegir dónde
    guardar la llave.

## Iniciar sesión con una llave de acceso { #se-connecter-avec-une-cle-dacces }

1. En el sitio, elija iniciar sesión con una llave de acceso.
2. La ventana «Connexion par clé d'accès» (*Inicio de sesión con llave de acceso*) enumera sus
   cuentas para ese sitio: «Se connecter avec :» (*Iniciar sesión con:*). Con varias bóvedas, cada
   cuenta indica «Coffre : alias» (*Bóveda: alias*).
3. Haga clic en **Utiliser** (*Usar*) junto a la cuenta deseada.

Otros botones:

| Botón | Efecto |
| --- | --- |
| **Utiliser un autre appareil** (*Usar otro dispositivo*) | Devuelve el control al navegador, que ofrece su propio autenticador (teléfono, llave de seguridad, sistema). |
| **Annuler** (*Cancelar*) | Rechaza la solicitud; el sitio recibe un rechazo. |
| **Réessayer** (*Reintentar*) | Tras un mensaje de error, por ejemplo una vez desbloqueada la bóveda. |

Hirzla deja que el navegador responda por sí solo, sin abrir su ventana, cuando el modo está
desactivado, cuando el núcleo no responde, cuando no hay bóveda o cuando la bóveda está
desbloqueada pero no existe ninguna cuenta de Hirzla para ese sitio. Si la bóveda está bloqueada,
la ventana se abre y le invita a desbloquearla.

### Mensajes frecuentes { #messages-frequents }

| Mensaje | Qué hacer |
| --- | --- |
| «Le coffre est verrouillé. Ouvrez-le dans Hirzla, puis cliquez sur Réessayer.» (*La bóveda está bloqueada. Desbloquéela en Hirzla y haga clic en Reintentar.*) | Desbloquee la bóveda en la aplicación y, luego, **Réessayer**. |
| «Ce site demande une vérification récente…» (*Este sitio pide una verificación reciente…*) | El sitio exige que haya demostrado su identidad recientemente. Bloquee y vuelva a desbloquear la bóveda en Hirzla y, luego, **Réessayer**. |
| «Une clé d'accès Hirzla existe déjà pour ce compte sur ce site.» (*Ya existe una llave de acceso de Hirzla para esta cuenta en este sitio.*) | Use la llave existente. |
| «Ce site demande un algorithme que Hirzla ne prend pas en charge.» (*Este sitio pide un algoritmo que Hirzla no admite.*) | Use otro dispositivo. |
| «Hirzla ne répond pas. Ouvrez l'application Hirzla, puis cliquez sur Réessayer.» (*Hirzla no responde. Abra la aplicación Hirzla y haga clic en Reintentar.*) | Inicie la aplicación. |

Hirzla solo declara al sitio una verificación del usuario si la bóveda se desbloqueó hace menos de
5 minutos, con la contraseña maestra o con un método de hardware.

## Protección contra el phishing { #protection-contre-lhameconnage }

Una llave de acceso está vinculada a un dominio. Antes de cualquier firma, el **núcleo** comprueba:

- que la página se sirve por `https`;
- que el dominio de la llave es el propio sitio o un dominio superior (`exemple.fr` para
  `compte.exemple.fr`);
- que ese dominio no es un sufijo público (`fr`, `co.uk`, `github.io`…), según una lista fijada
  en cada versión de Hirzla, sin ninguna llamada de red.

El origen es el que indica el navegador, nunca el que afirma la página. Por tanto, un sitio falso
con otro nombre de dominio no puede hacer firmar una llave del sitio auténtico, aunque la extensión
o el host nativo estuvieran comprometidos. La ventana de Hirzla muestra el sitio visto por el
navegador («Site vu par le navigateur, en https», *Sitio visto por el navegador, por https*) o el
dominio de la llave; la página no puede dibujar en esa ventana ni hacer clic en ella.

## En la aplicación { #dans-lapplication }

Una llave de acceso aparece en la lista con el tipo «Clé d'accès» (con el filtro **Tout**,
*Todo*). Su ficha muestra el «Site» (*Sitio*), el «Identifiant» (*Usuario*) y el «Nom affiché»
(*Nombre visible*), y recuerda:

- «Clé privée» (*Clave privada*): guardada en la bóveda, nunca se muestra ni se copia; firma solo
  para ese sitio, desde la extensión de Hirzla;
- «Protection» (*Protección*): una llave de acceso guardada en una bóveda está menos protegida que
  una llave de seguridad de hardware: está tan expuesta como un archivo de su equipo.

Puede marcarla como favorita, enviarla a la papelera o eliminarla como cualquier secreto. No se
puede modificar, y la aplicación no puede crearlas. La línea de comandos la enumera (`hirzla ls`),
pero nunca firma.

## Limitaciones { #limites }

!!! warning "Limitación"
    - Una llave de acceso en una bóveda de software está menos protegida que una llave de
      seguridad de hardware: un software malicioso que controle su sesión mientras la bóveda está
      desbloqueada puede usarla.
    - Solo se atiende el marco principal de la página: un inicio de sesión con llave de acceso en
      un marco integrado pasa por el navegador.
    - Activar el modo coloca un script en cada página `https`, y una página puede saber que el
      modo está activado.
    - Solo los algoritmos ES256 y Ed25519. No se pueden importar ni exportar llaves de acceso
      hacia otro gestor.
    - Hirzla no está registrado como proveedor de llaves de acceso del sistema (Windows, macOS):
      solo funciona en el navegador donde está instalada la extensión.
    - El modo Llaves de acceso queda fuera de la configuración prevista para la evaluación CSPN.

El funcionamiento detallado se describe en el
[ADR 0079](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0079-cles-d-acces-passkeys.md)
(en francés).
