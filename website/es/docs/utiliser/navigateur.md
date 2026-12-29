---
title: Rellenar y guardar en el navegador
description: Rellene una contraseña cuando lo pida en Firefox, Chrome o Edge con la extensión de Hirzla, solo en el sitio exacto por https, y guarde un usuario.
---

# Rellenar y guardar en el navegador

La extensión de Hirzla rellena un usuario guardado en su bóveda cuando usted lo pide, y solo en el
sitio exacto, por `https`, para el que se guardó. También permite guardar el usuario que acaba de
escribir en una página y generar una contraseña. No guarda ningún secreto y nunca desbloquea la bóveda: es
el núcleo quien lee y escribe.

Para instalar la extensión y su host nativo, consulte
[Instalar la extensión](../installer/extension.md). Las llaves de acceso (passkeys) tienen su
propia página: [Llaves de acceso](cles-d-acces.md).

## Antes de empezar { #avant-de-commencer }

- Desbloquee la bóveda con la aplicación o con `hirzla unlock`. Con la bóveda bloqueada, la
  ventana de la extensión muestra «Le coffre est verrouillé. Ouvrez-le avec l'application ou
  « hirzla unlock », puis rouvrez Hirzla.» (*La bóveda está bloqueada. Desbloquéela con la
  aplicación o con «hirzla unlock» y vuelva a abrir Hirzla.*) y un botón **Ouvrir Hirzla**
  (*Abrir Hirzla*).
- **Ouvrir Hirzla** trae la ventana de la aplicación al primer plano. No inicia la aplicación: si
  no está en ejecución, la extensión responde «Abra Hirzla en este equipo.»
- El botón del candado en la parte superior de la ventana (**Bloquear la bóveda**, *Bloquear la
  bóveda*) bloquea todas las bóvedas desbloqueadas en este equipo.

## Rellenar un usuario { #remplir-un-identifiant }

1. Vaya a la página de inicio de sesión del sitio.
2. Haga clic en el icono de Hirzla de la barra del navegador, o pulse ++alt+shift+h++ (atajo
   modificable en la configuración del navegador).
3. La ventana muestra el origen exacto de la página y «Sitio verificado: dominio exacto, en https»
   (*Sitio verificado: dominio exacto, por https*). En **Credenciales para este sitio**, haga clic en **Rellenar** junto a la cuenta deseada.

La extensión rellena la contraseña, y el usuario si está visible en el mismo formulario, antes del
campo de la contraseña. No envía el formulario: es usted quien hace clic en el botón de inicio de
sesión. Nunca se rellena nada sin su clic.

Ningún usuario para esa dirección: «No hay ninguna credencial guardada para este sitio exacto.» Lista demasiado larga: «Existen otras credenciales: use la aplicación.»

### Qué se ofrece { #ce-qui-est-propose }

- Los secretos del tipo **Contraseña**, fuera de la papelera, que tienen una
  dirección web.
- Desde la versión 2.2.0, los de los **casilleros compartidos** que usted puede leer (modo
  Servidor). Antes solo se ofrecía el casillero personal.
- Con varias bóvedas desbloqueadas (desde la 2.1.0), los usuarios de cada bóveda desbloqueada,
  cada uno marcado como «Coffre : alias» (*Bóveda: alias*). Una bóveda bloqueada nunca se
  consulta: la extensión lo indica («Coffre verrouillé : …», *Bóveda bloqueada: …*) y no ofrece
  sus usuarios. Consulte [Varias bóvedas](plusieurs-coffres.md).

## Mostrar Hirzla en las páginas de inicio de sesión { #afficher-hirzla-sur-les-pages-de-connexion }

La **señal en las páginas** muestra una etiqueta «Usar Hirzla» junto al campo de inicio de sesión en
el que está. Al hacer clic en ella se abre la ventana de la extensión, donde elige la cuenta. La
señal está **desactivada de forma predeterminada**; existe desde la versión 2.6.0.

1. La primera vez que se abre, la ventana propone «Mostrar Hirzla en las páginas de inicio de
   sesión». Haga clic en **Activar**. Más tarde, use **Señal en las páginas** (++alt+s++).
2. El navegador le pide que autorice la extensión en todos los sitios `https`: acepte. La extensión
   lo necesita para reconocer los campos de inicio de sesión.

- La etiqueta es la misma tenga o no una cuenta, con la bóveda abierta o bloqueada: el sitio no
  puede deducir nada de ella. No se pide nada a la bóveda antes de su clic. En cambio, el sitio
  puede saber que Hirzla está instalado.
- La cruz la oculta hasta la próxima carga de la página. Con el teclado, ++alt+shift+h++ abre la
  misma ventana.
- Abierta por la etiqueta, la ventana espera medio segundo antes de aceptar una elección: un doble
  clic o una tecla que sigue pulsada no rellena nada.
- Si la etiqueta indica «Haga clic en el icono de Hirzla», el navegador no permitió abrir la
  ventana: use el icono de su barra de herramientas.
- Se necesita como mínimo Chrome, Edge o Brave 127, o Firefox 149.

Una página maliciosa puede imitar esta etiqueta. **Hirzla nunca le pedirá su contraseña maestra en
una página web.**

## Las reglas del origen { #les-regles-de-lorigine }

Estas reglas protegen contra el phishing: a un sitio falso no se le ofrece ninguna contraseña.

| Regla | Efecto |
| --- | --- |
| `https` obligatorio | Una página por `http` se rechaza: «Hirzla solo rellena páginas servidas en https.» |
| Host exacto | El host de la página debe ser exactamente uno de los hosts guardados con el secreto. Ni subdominio, ni dominio superior, ni variante con `www.`: `compte.exemple.fr` no rellena `exemple.fr`, y viceversa. Un nombre internacionalizado se compara en su forma ASCII. |
| Puerto | El puerto no se tiene en cuenta: `https://exemple.fr:8443` y `https://exemple.fr` son el mismo sitio. |
| Origen releído | El origen leído al abrir la ventana se vuelve a leer justo antes de rellenar. Si la página ha cambiado entretanto: «La página ha cambiado entretanto. Vuelva a abrir Hirzla en la página deseada.» |
| Documento principal | Solo se rellena el documento principal de la página, nunca un marco (`iframe`) ni un componente cerrado (shadow DOM): «Autorrelleno rechazado: solo se rellena el documento principal de la página.» |
| Campo visible | El campo de la contraseña debe mostrarse, ser suficientemente opaco, medir al menos 8 × 8 píxeles y no estar tapado: si no, «Autorrelleno rechazado: el campo de contraseña está oculto o tapado.» |

Para que un secreto se ofrezca en un sitio, añada la dirección exacta en el campo **Direcciones web (una por línea)** del secreto, en la aplicación. Consulte
[Gestionar sus secretos](secrets.md).

## Guardar un usuario { #enregistrer-un-identifiant }

1. Escriba su usuario y su contraseña en la página, sin enviar todavía.
2. Abra la ventana de la extensión y haga clic en **Guardar la credencial escrita**.
3. El formulario **Nueva credencial** recoge lo escrito en la página.
   Compruebe el **Título** y el **Usuario**. Con varias bóvedas
   desbloqueadas, elija la **Bóveda**. Elija si es necesario el **Casillero** y la **Carpeta**.
4. Haga clic en **Guardar**. La extensión anuncia «Credencial guardada.»
   (*Usuario guardado.*).

El texto del formulario recuerda que la contraseña se guardará únicamente para el origen
mostrado. Las listas **Casillero** y **Carpeta** (con la opción «Raíz del casillero») ofrecen
los casilleros en los que usted puede escribir: el casillero personal, elegido de forma
predeterminada, y en modo Servidor los casilleros compartidos en los que su rol es Editor o
superior. Si no se elige bóveda, la credencial va a la bóveda predeterminada si está
desbloqueada; si no, a la primera bóveda desbloqueada. Con un núcleo 2.2.0 o anterior, las
listas no aparecen y la credencial va al casillero personal, en la raíz.

- Un usuario que ya existe para ese sitio, con el mismo nombre de usuario, nunca se sustituye:
  «Ya existe una credencial con este usuario para este sitio. Modifíquela en la aplicación.»
- Después de la versión 2.6.0, la extensión también puede ofrecerlo por sí misma: véase más abajo.

### Ofrecerlo después de iniciar sesión { #le-proposer-apres-une-connexion }

**Ofrecer guardar** (++alt+p++) está desactivado de forma predeterminada. Una vez activado, cuando
envía un formulario de inicio de sesión, Hirzla lee el usuario y la contraseña. Si no los conoce para
ese sitio, se abre su ventana: haga clic en **Guardar** si ha iniciado sesión correctamente; si no, en
**Ahora no**.

- Nada se guarda sin su clic. La contraseña se olvida tras dos minutos como máximo.
- Un distintivo «+» permanece en el icono mientras la oferta espera.
- No se ofrece nada si la bóveda está bloqueada, en navegación privada o al cambiar una contraseña.
  Algunos sitios no se reconocen: guarde entonces la credencial como se indica arriba.
- El navegador pide acceso a todos los sitios `https`.

## Generar una contraseña { #generer-un-mot-de-passe }

La tarjeta **Generador** de la ventana genera una contraseña a través del núcleo:

1. Ajuste la **Longueur** (*Longitud*; 8 a 128, 20 de forma predeterminada) y la casilla
   **Symboles** (*Símbolos*; marcada de forma predeterminada).
2. Haga clic en **Generar**.
3. En una página de registro o de cambio de contraseña, haga clic en **Usar en esta página**
   (*Usar en esta página*). Se abre el formulario **Nueva credencial** («La contraseña generada
   se guardará y luego se rellenará en la página, solo para …»).
4. Haga clic en **Guardar y rellenar**. La contraseña se guarda en la bóveda antes de rellenarse
   en los campos de nueva contraseña de la página: no se pierde si se cierra la página. La
   extensión anuncia «Credencial guardada y rellenada en la página.»

Este generador no tiene modos ni perfiles. Para una frase de contraseña, un PIN o un perfil, use
el [generador de la aplicación](generateur.md).

## Mensajes de error { #messages-derreur }

| Mensaje | Qué hacer |
| --- | --- |
| «El host de Hirzla no está instalado para este navegador…» | Falta el manifiesto del host nativo: consulte [Instalar la extensión](../installer/extension.md). |
| «El núcleo de Hirzla no está iniciado…» | Desbloquee la bóveda con la aplicación o con `hirzla unlock`. |
| «El proceso a la escucha no es el núcleo de Hirzla esperado: conexión rechazada.» | Otro programa se hace pasar por el núcleo. Detenga Hirzla y vuelva a instalarlo desde una fuente verificada. |
| «No hay ningún campo de contraseña visible en esta página.» | Abra el formulario de inicio de sesión del sitio y vuelva a intentarlo. |
| «Escriba primero una contraseña en la página.» | Para **Guardar la credencial escrita**, la página debe contener la contraseña escrita. |
| «Esta bóveda ya no está registrada en este equipo. Vuelva a abrir Hirzla.» | La bóveda se ha retirado o eliminado entretanto: cierre y vuelva a abrir la ventana. |

## Limitaciones { #limites }

!!! warning "Limitación"
    La extensión no actualiza una contraseña existente: modifíquela en la aplicación. No escribe
    códigos TOTP, no rellena marcos ni páginas por `http` y no memoriza una dirección nueva en el
    momento de rellenar (ADR 0092). No está publicada en ninguna tienda (Firefox Add-ons, Chrome
    Web Store): se instala manualmente.
