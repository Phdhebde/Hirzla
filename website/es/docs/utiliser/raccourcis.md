---
title: Atajos de teclado
description: "Todos los atajos de teclado de Hirzla: búsqueda, copia, carpetas, bóvedas, ajustes, extensión de navegador y cómo cambiarlos."
---

# Atajos de teclado

Hirzla se maneja por completo con el teclado. Esta página recoge los atajos originales de la
aplicación de escritorio 2.6.0 y el de la extensión de navegador. En macOS, ++cmd++ sustituye a
++ctrl++ y ++option++ sustituye a ++alt++.

La lista actual, con sus propias teclas, está en **Ajustes › Atajos de teclado**
(++ctrl+shift+k++). Todos estos atajos se pueden cambiar: consulte [Cambiar un
atajo](#changer-un-raccourci).

![Página Atajos de teclado de los ajustes: búsqueda, atajos personales y atajos por grupo](/assets/captures/raccourcis-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Página Atajos de teclado de los ajustes: búsqueda, atajos personales y atajos por grupo](/assets/captures/raccourcis-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Lo esencial { #les-essentiels }

| Atajo | Efecto |
| --- | --- |
| Escribir texto | Busca en todos los secretos |
| ++enter++ | Copia la contraseña del secreto elegido; la segunda vez, su código TOTP si lo tiene |
| ++ctrl+k++ | Muestra todo lo que se puede hacer con el secreto o la carpeta elegidos |
| ++escape++ | Vacía la búsqueda, cierra la ventana mostrada o sube un nivel |
| ++ctrl+l++ | Bloquea la bóveda |

## Moverse por la lista { #se-deplacer-dans-la-liste }

| Atajo | Efecto |
| --- | --- |
| ++arrow-down++ | Línea siguiente |
| ++arrow-up++ | Línea anterior |
| ++arrow-right++ | Entrar en la carpeta |
| ++arrow-left++ | Subir un nivel |
| ++ctrl+arrow-up++ | Primera línea |
| ++ctrl+arrow-down++ | Última línea |
| ++alt+arrow-left++ | Ubicación anterior |
| ++alt+arrow-right++ | Ubicación siguiente |

Estas teclas también funcionan desde el campo de búsqueda. ++arrow-right++ entra en una carpeta,
++arrow-left++ sale de ella.

## Ir a una página { #aller-a-une-page }

| Atajo | Efecto |
| --- | --- |
| ++ctrl+f++ | Buscar |
| ++alt+c++ | Casilleros |
| ++alt+f++ | Favoritos |
| ++alt+t++ | Todos los secretos |
| ++alt+b++ | Papelera |
| ++ctrl+g++ | Generador |
| ++alt+s++ | Servidor |
| ++alt+o++ | Organización |
| ++alt+i++ | Importar secretos |
| ++ctrl+comma++ | Ajustes |
| ++ctrl+shift+k++ | Atajos de teclado |

## Bóvedas { #coffres }

| Atajo | Efecto |
| --- | --- |
| De ++alt+1++ a ++alt+9++ | Muestra la primera bóveda, la segunda y así sucesivamente, cuando el equipo tiene varias |
| ++ctrl+l++ | Bloquear la bóveda |

## Actuar sobre el secreto elegido { #agir-sur-le-secret-choisi }

| Atajo | Efecto |
| --- | --- |
| ++ctrl+c++ | Copiar la contraseña |
| ++ctrl+i++ | Copiar el usuario |
| ++ctrl+shift+o++ | Copiar el código TOTP |
| ++ctrl+shift+v++ | Mostrar u ocultar |
| ++ctrl+o++ | Abrir el sitio |
| ++ctrl+shift+h++ | Historial de versiones |

## Ordenar { #ranger }

| Atajo | Efecto |
| --- | --- |
| ++ctrl+e++ | Modificar o cambiar nombre |
| ++ctrl+shift+m++ | Mover… |
| ++ctrl+d++ | Añadir o quitar de favoritos |
| ++ctrl+shift+a++ | Seleccionar varios secretos |
| ++ctrl+z++ | Deshacer el envío a la papelera |
| Ninguno de forma predeterminada | Restaurar |
| ++ctrl+backspace++, ++ctrl+delete++ | Mover a la papelera, eliminar |

## Crear { #creer }

| Atajo | Efecto |
| --- | --- |
| ++ctrl+n++ | Nuevo secreto |
| ++ctrl+shift+n++, ++alt+d++ | Nueva carpeta |
| Ninguno de forma predeterminada | Nuevo casillero compartido… |

## Interfaz { #interface }

| Atajo | Efecto |
| --- | --- |
| ++ctrl+k++ | Acciones sobre el secreto o la carpeta |
| ++alt+v++ | Mostrar u ocultar la vista previa |
| ++ctrl+shift+s++ | Sincronizar |
| Ninguno de forma predeterminada | Tema claro u oscuro |

En los ajustes, el historial y las demás páginas con secciones, ++arrow-up++ y ++arrow-down++
cambian de sección y ++escape++ sale de la página.

## Cambiar un atajo { #changer-un-raccourci }

1. Abra **Ajustes › Atajos de teclado**.
2. Haga clic en las teclas mostradas a la derecha de un comando, o en **Añadir** si no tiene
   ninguna.
3. Pulse las teclas deseadas. Si ya se usan, Hirzla indica para qué y ofrece **Sustituir**.

**Restablecer** recupera los atajos originales.

Un secreto, un casillero o una carpeta también puede tener su atajo: elíjalo en la lista, pulse
++ctrl+k++ y elija **Asignar un atajo…**. Aparece entonces en «Sus atajos». Estas elecciones se
guardan en este equipo.

## Extensión de navegador { #extension-de-navigateur }

| Atajo | Efecto |
| --- | --- |
| ++alt+shift+h++ | «Abrir Hirzla en esta página»: abre la ventana de la extensión |
| ++alt+shift+f++ | «Rellenar la credencial de esta página»: la rellena si solo hay una guardada para este sitio; si no, abre la ventana para elegir |
| ++alt+shift+g++ | «Generar una contraseña»: abre la ventana en el generador |

Los dos últimos están disponibles después de la versión 2.6.0.

El navegador permite cambiar estos atajos: en Firefox, en `about:addons`, menú de la rueda dentada;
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

Aparte de la búsqueda rápida, ningún atajo global del sistema abre Hirzla ni escribe un secreto
desde otra aplicación: use el icono del área de notificación, o **Escribir en una aplicación…** en
el menú **Más** de la ficha (consulte [Escritura automática](saisie-automatique.md)).
