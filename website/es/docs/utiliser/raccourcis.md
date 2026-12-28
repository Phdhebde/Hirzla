---
title: Atajos de teclado
description: "Todos los atajos de teclado de Hirzla: paleta Ctrl+K, búsqueda, nuevo secreto, bloqueo, generador, lista y extensión de navegador."
---

# Atajos de teclado

!!! info "Desde la versión 2.6.0"

    La aplicación de escritorio tiene una nueva presentación: una barra lateral muestra los
    casilleros, sus carpetas, la papelera y los ajustes, y la ficha tiene un único botón principal.
    Las capturas y parte de los textos y atajos de esta página muestran todavía la anterior.

Hirzla se maneja con el teclado. Esta página enumera los atajos de la aplicación de escritorio
2.3.0 y el de la extensión de navegador. En macOS, ++cmd++ sustituye a ++ctrl++.

## Bóveda desbloqueada { #coffre-ouvert }

Estos atajos funcionan cuando la bóveda está desbloqueada y no se muestra ningún cuadro de
diálogo.

| Atajo | Efecto |
| --- | --- |
| ++ctrl+k++ | Abre la paleta «Buscar un secreto o una acción» |
| ++ctrl+f++ | Muestra la lista y coloca el cursor en «Filtrar la lista» |
| ++ctrl+n++ | Abre «Nuevo secreto» |
| ++ctrl+l++ | Bloquea la bóveda |
| ++ctrl+g++ | Abre el generador |

## Búsqueda { #recherche }

| Atajo | Efecto |
| --- | --- |
| ++escape++ | Vacía la búsqueda |
| ++arrow-down++ | Pasa de la búsqueda a la lista |

Escribir en la búsqueda desde otra vista muestra la lista filtrada.

## Lista de secretos { #liste-des-secrets }

| Atajo | Efecto |
| --- | --- |
| ++arrow-up++, ++arrow-down++ | Secreto anterior, secreto siguiente |
| ++home++ | Primer secreto |
| ++end++ | Último secreto |
| ++enter++ | Pasa a la ficha del secreto seleccionado |

## Paleta { #palette }

| Atajo | Efecto |
| --- | --- |
| ++arrow-up++, ++arrow-down++ | Elige un resultado |
| ++enter++ | Abre el secreto o ejecuta la acción |
| ++ctrl+enter++ | Copia la contraseña del secreto elegido |
| ++escape++ | Cierra la paleta |

## Ficha, cuadros de diálogo y ajustes { #fiche-dialogues-et-reglages }

| Atajo | Efecto |
| --- | --- |
| ++escape++ (menú **⋯** abierto) | Cierra el menú «Más acciones» |
| ++escape++ (cuadro de diálogo abierto) | Cierra el cuadro de diálogo sin guardar |
| ++arrow-left++, ++arrow-right++ (pestañas de **Ajustes**, *Ajustes*) | Pasa de una pestaña a otra: General, Seguridad, Datos |
| ++tab++ | Pasa al campo o al botón siguiente |

## Extensión de navegador { #extension-de-navigateur }

| Atajo | Efecto |
| --- | --- |
| ++alt+shift+h++ | «Abrir Hirzla en esta página»: abre la ventana de la extensión |

El navegador permite cambiar este atajo: en Firefox, en `about:addons`, menú de la rueda dentada;
en Chrome, Edge y Brave, en `chrome://extensions/shortcuts`.

## Desde otra aplicación { #depuis-une-autre-application }

!!! info "Desde la versión 2.6.0"

    La **búsqueda rápida** abre una pequeña ventana de búsqueda desde cualquier aplicación, con
    ++alt+shift+space++ (++option+shift+space++ en macOS). ++enter++ copia la contraseña, la
    ventana desaparece y usted vuelve a su trabajo; ++escape++ la oculta.

    Debajo de los resultados, unos botones abren el sitio o copian el usuario o el código TOTP.

    **Rellenar** (++ctrl+enter++, ++cmd+enter++ en macOS) escribe el usuario, Tab y la contraseña
    en la ventana en la que estaba, sin pulsar nunca Intro. Coloque antes el cursor en el campo del
    usuario. Consulte [Escritura automática](saisie-automatique.md).

    Si la ventana principal de Hirzla está abierta en otro lugar, se cierra; si está escribiendo
    algo en ella, el atajo le lleva de vuelta.

    Está desactivada de forma predeterminada. Actívela o cambie sus teclas en **Ajustes › General
    › Búsqueda rápida con un atajo del sistema** y púlselas: «Funciona» aparece cuando Hirzla las
    recibe. Hirzla debe estar en ejecución, con la ventana abierta o cerrada. Wayland no permite
    que una aplicación escuche un atajo así.

## Qué no tiene atajo { #ce-qui-na-pas-de-raccourci }

Aparte de la búsqueda rápida, ningún atajo global del sistema abre Hirzla o escribe un secreto desde otra aplicación: use el
icono del área de notificación, o **Escribir en una aplicación…** en la ficha (consulte [Escritura automática](saisie-automatique.md)). Hirzla no añade
menú contextual, salvo en los campos de texto.
