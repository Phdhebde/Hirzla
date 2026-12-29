---
title: Bloquear y desbloquear la bóveda
description: Desbloquee la bóveda de Hirzla con la contraseña maestra, Windows Hello, Touch ID o una llave FIDO2, y ajuste el bloqueo automático y la suspensión.
---

# Bloquear y desbloquear

La bóveda de Hirzla está o bien **bloqueada**, o bien **desbloqueada**. Siempre se desbloquea con
la contraseña maestra; puede añadir Windows Hello, Touch ID o una llave de seguridad FIDO2. Se
bloquea sola tras 5 minutos de inactividad, al suspender el equipo y al bloquear su sesión, salvo
que lo configure de otro modo.

## Desbloquear con la contraseña maestra { #ouvrir-avec-le-mot-de-passe-maitre }

La pantalla «Abrir la bóveda» muestra «La bóveda está bloqueada.»

1. Escriba su contraseña en «Contraseña maestra». El botón con forma de
   ojo muestra u oculta lo que escribe; «Bloqueo de mayúsculas activado.» le avisa si la tecla está activada.
2. Haga clic en **Abrir**.

Tras varios fallos, el núcleo impone una espera: el botón muestra entonces «Ouvrir (N s)». Tras un
bloqueo automático, la pantalla lo indica: «La bóveda se ha bloqueado: inactividad, suspensión o bloqueo de la sesión.»

![Pantalla Ouvrir le coffre, con el mensaje de rechazo tras una contraseña incorrecta](/assets/captures/deverrouillage-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Pantalla Ouvrir le coffre, con el mensaje de rechazo tras una contraseña incorrecta](/assets/captures/deverrouillage-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Contraseña olvidada { #mot-de-passe-oublie }

Si existe un kit de recuperación, el enlace **¿Ha perdido la contraseña? Abrir con el kit de recuperación** aparece debajo del
botón. Reúna el número de fragmentos necesario, elija una nueva contraseña maestra y haga clic en
**Abrir la bóveda**. Consulte
[Kit de recuperación y contraseña maestra](recouvrement.md).

### Cambiar la contraseña maestra { #changer-le-mot-de-passe-maitre }

En **Ajustes › Seguridad › Contraseña maestra**, escriba la contraseña actual y, luego, la nueva (12 caracteres como mínimo) y su
confirmación, y haga clic en **Cambiar la contraseña**. El núcleo
vuelve a sellar la clave de la bóveda con la nueva contraseña; sus secretos no se vuelven a cifrar.
La contraseña anterior ya no desbloquea la bóveda.

## Desbloquear con un gesto: Windows Hello, Touch ID, llave FIDO2 { #ouvrir-dun-geste-windows-hello-touch-id-cle-fido2 }

Disponible desde la versión 1.1.0.

| Método | Sistema | Qué se pide | Predeterminado |
| --- | --- | --- | --- |
| Llave de seguridad FIDO2 | Windows, macOS, Linux | La llave conectada, su PIN si lo tiene, un toque | Ofrecida |
| Windows Hello | Windows 10 y 11 | Rostro, huella dactilar o PIN de Windows Hello | Desactivado |
| Touch ID | Mac con Touch ID | Huella dactilar | Desactivado |

**La contraseña maestra sigue siendo siempre válida.** Se vuelve a pedir para añadir un método, y
desbloquea la bóveda si el método falla (dispositivo ausente, huellas modificadas, llave
restablecida). Una bóveda admite como máximo ocho métodos, contraseña incluida.

### Por qué Windows Hello y Touch ID están desactivados de forma predeterminada { #pourquoi-windows-hello-et-touch-id-sont-desactives-par-defaut }

El archivo de la bóveda sigue siendo tan robusto como su contraseña maestra, sea cual sea el
método añadido. Pero Windows Hello y Touch ID se basan en criptografía clásica (RSA y curva
P-256): alguien que hubiera leído la clave pública del método en su sesión abierta y que más
adelante dispusiera de un ordenador cuántico podría recuperar el secreto de ese método y
desbloquear una copia de la bóveda tomada ese día, sin la contraseña maestra. Las llaves FIDO2,
que usan un secreto simétrico (`hmac-secret`), no presentan ese riesgo.

Para permitirlos en este equipo:

1. Abra **Ajustes › Seguridad**, tarjeta **Desbloqueo**.
2. Marque **Permitir Windows Hello / Touch ID**.
3. Lea la advertencia «¿Permitir Windows Hello y Touch ID?», marque «He entendido este riesgo y permito estos métodos en este equipo.» y haga clic en **Autoriser**
   (*Permitir*).

Esta elección se guarda en este equipo. Desmarcar la casilla no retira un método ya añadido:
sigue desbloqueando la bóveda hasta que usted lo retire.

![Cuadro de diálogo «¿Permitir Windows Hello y Touch ID?» y su casilla de confirmación](/assets/captures/autoriser-windows-hello-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Cuadro de diálogo «¿Permitir Windows Hello y Touch ID?» y su casilla de confirmación](/assets/captures/autoriser-windows-hello-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Añadir un método { #ajouter-une-methode }

1. Con la bóveda desbloqueada, vaya a **Ajustes › Seguridad › Desbloqueo**.
2. Haga clic en **Añadir Llave de seguridad FIDO2…**,
   **Añadir Windows Hello…** o **Añadir Touch ID…**. Solo se ofrecen los métodos posibles en este equipo, y Windows Hello o Touch ID solo
   una vez permitidos.
3. Escriba su «Contraseña maestra» (y el «PIN de la llave de seguridad», *PIN de la llave de
   seguridad*, si la llave lo pide), haga clic en **Añadir** y siga la solicitud del
   sistema. Para una llave FIDO2: conéctela y tóquela cuando parpadee.

La llave de seguridad debe admitir la extensión `hmac-secret`; una llave que no la admita se
rechaza. Una misma llave desbloquea la bóveda en todos los sistemas, y también desbloquea una
copia del archivo en otro equipo: es intencionado. Si lo desea, registre una segunda como llave de
reserva.

La lista indica el estado de cada método: «Toujours valable» (*Siempre válido*; contraseña
maestra), «Activa», «Lista en este equipo», «Lista en este equipo, con su PIN» o «No disponible en este equipo». Sin ningún método de hardware, resume: «Solo la contraseña maestra abre esta bóveda en este equipo.»

![Ajustes, tarjeta Déverrouillage: contraseña maestra, casilla Autoriser Windows Hello / Touch ID, adición de una llave FIDO2](/assets/captures/reglages-deverrouillage-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Ajustes, tarjeta Déverrouillage: contraseña maestra, casilla Autoriser Windows Hello / Touch ID, adición de una llave FIDO2](/assets/captures/reglages-deverrouillage-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Desbloquear con el método { #ouvrir-avec-la-methode }

La pantalla de desbloqueo ofrece el método encima de la contraseña: **Abrir con Windows Hello**, **Abrir con Touch ID** u
**Abrir con la llave de seguridad** y, luego, «o con la contraseña maestra». Solo se ofrece el primer método utilizable
en este equipo.

Hirzla nunca lanza la solicitud por sí mismo: no aparece nada hasta que usted hace clic. Durante
el gesto, el botón muestra «Siga la solicitud del sistema…» Si
falla, el mensaje recuerda que la contraseña maestra siempre desbloquea la bóveda.

### Retirar un método { #retirer-une-methode }

En **Ajustes › Seguridad › Desbloqueo**, haga clic en **Quitar** junto al último
método de la lista. Solo se puede retirar el último: para retirar otro, retire primero los que lo
siguen. Una clave de Windows Hello retirada también se elimina de Windows.

### Cuando el método ya no desbloquea la bóveda { #quand-la-methode-nouvre-plus-le-coffre }

El mensaje «La clave de hardware ya no existe o ya no corresponde» aparece tras restablecer Windows Hello, añadir o quitar una huella de
Touch ID o restablecer la llave de seguridad. Desbloquee la bóveda con la contraseña maestra,
retire el método y vuelva a añadirlo. Tras demasiados PIN erróneos, la llave de seguridad se
bloquea: desbloquee entonces la bóveda con la contraseña maestra.

!!! warning "Limitación"
    El desbloqueo por hardware todavía no se ha probado en todos los equipos reales, y sigue
    fuera de la configuración prevista para la evaluación CSPN. No se ofrece el TPM: existe como
    prototipo, fuera de los archivos publicados.

## Bóveda vinculada al equipo (macOS, línea de comandos) { #coffre-lie-au-poste-macos-ligne-de-commande }

Una bóveda **vinculada al equipo** solo se desbloquea con su contraseña maestra **y** una clave
guardada por el Secure Enclave de este Mac: una copia del archivo llevada a otro lugar ya no se
desbloquea solo con la contraseña. Este modo existe desde la versión 2.1.0, solo en macOS y
**solo en la línea de comandos**:

```sh
hirzla methods bind            # vincula la bóveda a este Mac (pide la contraseña maestra)
hirzla methods bind --sans-kit # acepta perder la bóveda con el Mac si no hay kit
hirzla methods unbind          # desvincula la bóveda
```

Una vez vinculada, usted la desbloquea en la aplicación con la contraseña maestra, como antes; no
se pide ningún gesto. Si el Mac se pierde o se sustituye, solo el kit de recuperación vuelve a
desbloquear la bóveda. Consulte [Bóvedas, desbloqueo, recuperación](../cli/coffre.md).

!!! warning "Limitación"
    La aplicación no tiene pantalla para vincular o desvincular una bóveda. En **Ajustes ›
    Seguridad › Desbloqueo**, una bóveda vinculada aparece como «Bóveda vinculada al equipo»
    («Método desconocido» en la 2.2.0 y anteriores). Ni Windows ni Linux ofrecen este modo.

## Bloqueo automático { #verrouillage-automatique }

Las reglas se encuentran en **Ajustes › Seguridad**, tarjeta **Bóveda**:

| Ajuste | Opciones | Predeterminado |
| --- | --- | --- |
| Bloqueo automático tras inactividad | 1, 2, 5, 10, 15 o 30 minutos, 1, 4 u 8 horas | 5 minutos |
| Bloquear también la bóveda «al suspender el equipo» | Marcado o no | Marcado |
| Bloquear también la bóveda «al bloquear su sesión» | Marcado o no | Marcado |

Haga clic en **Guardar los ajustes**. Estos ajustes se guardan en
la bóveda. La bóveda también se bloquea cuando sale de Hirzla, y el portapapeles se borra entonces
si todavía contiene un secreto copiado. Mostrar un código TOTP no retrasa el bloqueo automático.

En la parte superior de la ventana, el estado «Desbloqueada» recuerda que la bóveda está
desbloqueada. El botón **Bloquear**, o ++ctrl+l++ (++cmd+l++ en macOS), la
bloquea de inmediato.

En la línea de comandos, `hirzla settings --verrouillage S` admite de 30 segundos a 24 horas; un
valor fijado así aparece tal cual en la lista de la aplicación.

!!! warning "Limitación"
    En Linux, la suspensión y el bloqueo de sesión los detecta la aplicación de escritorio: debe
    estar en ejecución (aunque tenga la ventana cerrada, en el área de notificación). En Windows y
    macOS, estas notificaciones todavía no se han probado en equipos reales. El plazo de
    inactividad, en cambio, lo aplica el núcleo.

## Área de notificación { #zone-de-notification }

De forma predeterminada, cerrar la ventana de Hirzla la **oculta sin bloquear** la bóveda: sigue
desbloqueada hasta que se cumpla el plazo de inactividad, se suspenda el equipo, se bloquee su
sesión o pulse **Bloquear**.

El menú del icono solo contiene **Abrir Hirzla**, **Bloquear** y **Salir**; en él no aparece ningún título de secreto. Con varias bóvedas, enumera cada bóveda y su
estado, y **Bloquear** pasa a ser **Bloquear todo**. La información sobre
herramientas indica «Hirzla: bóveda desbloqueada» o «Hirzla: bóveda bloqueada», y el icono se vuelve gris cuando no hay ninguna bóveda
desbloqueada.

**Salir** bloquea la bóveda y cierra Hirzla. Para que cerrar la ventana haga lo mismo, desmarque
**Mantener Hirzla en el área de notificación** en
**Ajustes › General › En este equipo**. En un
escritorio sin área de notificación (GNOME sin extensión, por ejemplo), cerrar la ventana bloquea
la bóveda y cierra Hirzla siempre.

!!! info "Desde la versión 2.6.0"

    Con la [búsqueda rápida](raccourcis.md#depuis-une-autre-application), ocultar la ventana
    pequeña conserva la contraseña copiada hasta que termine su plazo, para que pueda pegarla.
    Cerrar la ventana grande la sigue borrando al instante. En macOS, una vez activado este atajo,
    Hirzla sale del Dock al cerrar su ventana: su icono permanece en la barra de menús.

## Ventana de desbloqueo { #fenetre-de-deverrouillage }

La bóveda se desbloquea en la ventana principal de Hirzla, en la pantalla «Abrir la bóveda». Con
varias bóvedas, una barra de pestañas en la parte superior de la ventana le permite elegir cuál
desbloquear: cambiar de pestaña no desbloquea ni bloquea nada. Consulte
[Varias bóvedas](plusieurs-coffres.md).

Cuando la extensión de navegador encuentra la bóveda bloqueada, su botón **Abrir Hirzla** trae esa
ventana al primer plano si la aplicación está en ejecución. La extensión nunca desbloquea la bóveda
por sí misma.

!!! warning "Aún no disponible"
    Especificada (ADR 0071) pero todavía no programada: una ventana de desbloqueo de tamaño
    reducido.

## En la línea de comandos { #en-ligne-de-commande }

```sh
hirzla unlock                      # desbloquea con la contraseña maestra
hirzla unlock --materiel           # con el primer método utilizable en este equipo
hirzla unlock --materiel 2         # con el método de la posición 2
hirzla lock                        # bloquea
hirzla methods                     # métodos de la bóveda y métodos que se pueden añadir
hirzla methods add fido2           # bóveda desbloqueada
hirzla methods add hello --accepter-risque-classique   # o touchid
hirzla methods remove 2            # solo el último método
hirzla settings --verrouillage 600 --veille oui --session oui
```

El detalle de los comandos está en [Bóvedas, desbloqueo, recuperación](../cli/coffre.md). El diseño
del desbloqueo por hardware se describe en el
[ADR 0075](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0075-deverrouillage-par-windows-hello-touch-id-et-fido2.md)
(en francés).
