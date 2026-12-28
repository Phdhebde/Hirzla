---
title: Sistemas compatibles
description: "Sistemas y navegadores compatibles con el gestor de contraseñas Hirzla 2.3.0: Windows x64, macOS Apple Silicon, Linux x86-64, Firefox y Chromium."
---

# Sistemas compatibles

Hirzla 2.3.0 se instala en **Windows 10 y 11 (x64)**, **macOS 11 y posteriores en Apple
Silicon** y **Linux x86-64** (glibc 2.34 o más reciente). La extensión funciona con
**Firefox 128** y los navegadores **Chromium 121** y más recientes. El servidor `hirzlad` se
ejecuta en Linux x86-64.

## Equipos { #postes }

| Sistema | Versión mínima | Arquitectura | Archivo publicado |
| --- | --- | --- | --- |
| Windows | Windows 10, Windows 11 | Solo x64 (no ARM64) | `Hirzla_2.3.0_x64_fr-FR.msi` |
| macOS | macOS 11 Big Sur | Solo Apple Silicon (no Mac Intel) | `Hirzla_2.3.0_aarch64.pkg` |
| Linux, paquete deb | glibc 2.34 o superior, WebKitGTK 4.1 (en la práctica, Ubuntu 22.04, Debian 12 y posteriores) | Solo x86-64 | `Hirzla_2.3.0_amd64.deb` |
| Linux, paquete rpm | glibc 2.34 o superior, WebKitGTK 4.1, `libayatana-appindicator3` | Solo x86-64 | `Hirzla-2.3.0-1.x86_64.rpm` |
| Linux, solo línea de comandos | glibc 2.34 o superior | Solo x86-64 | `hirzla-cli-2.3.0-linux-x86_64.tar.gz` |

!!! warning "Limitación"
    No existe AppImage, ni paquete para Linux ARM, ni aplicación para Mac Intel, ni archivo
    comprimido de la línea de comandos sola para Windows o macOS. En RHEL y openSUSE no se ha
    comprobado la disponibilidad de WebKitGTK 4.1 ni de `ayatana-appindicator`.

## Navegadores { #navigateurs }

| Navegador | Versión mínima | Observación |
| --- | --- | --- |
| Firefox | 128 | Cargada como complemento temporal: hay que volver a cargarla después de cada reinicio |
| Chrome, Chromium, Edge, Brave | 121 | Cargada en modo desarrollador |

Los navegadores instalados mediante Snap o Flatpak están aislados: Chromium no puede iniciar en
ellos el host nativo, y Firefox en Snap solo lo consigue según la versión. Es preferible un
navegador instalado con el paquete del sistema. Consulte
[Extensión de navegador](../installer/extension.md).

## Funciones que dependen del sistema { #fonctions-qui-dependent-du-systeme }

| Función | Windows | macOS | Linux |
| --- | --- | --- | --- |
| Windows Hello | Sí (hay que autorizarlo) | | |
| Touch ID | | Sí (hay que autorizarlo) | |
| Llave de seguridad FIDO2 | Sí | Sí | Sí (paquete `libudev`) |
| Bóveda vinculada al equipo | | Sí, en línea de comandos | |
| Chip TPM | No | | No |
| Escritura automática en una aplicación | Sí | Próxima versión | Solo en X11, no en Wayland puro |
| Área de notificación | Sí | Sí | Según el escritorio (GNOME requiere una extensión) |
| Memoria del núcleo bloqueada (fuera del archivo de intercambio) | No | No | Sí, si el límite `memlock` de la cuenta lo permite |
| Bloqueo al entrar en suspensión | Sí | Sí | Solo cuando la aplicación está en ejecución |

Consulte [Bloquear y desbloquear](../utiliser/deverrouillage.md) y
[Modelo de amenazas y límites](../securite/modele-de-menace.md).

## Servidor { #serveur }

| Elemento | Compatibilidad |
| --- | --- |
| `hirzlad` y `hirzla-audit-verify` | Linux x86-64, archivo `hirzlad-2.3.0-linux-x86_64.tar.gz` |
| Otros sistemas | Ningún archivo publicado |

Consulte [Visión general y requisitos](../administrer/index.md).

## Teléfonos { #telephones }

!!! note "En desarrollo"
    Fuera de los archivos publicados: las aplicaciones para Android (Android 14 o superior,
    arm64) e iOS (iOS 18 o superior) existen en el código, pero no están en las tiendas ni en
    las versiones publicadas. Consulte [Hirzla en un teléfono](../installer/telephones.md).

## Red { #reseau }

Ningún sistema necesita Internet. En modo Self, Hirzla no abre ninguna conexión. En modo
Servidor, solo se conecta al servidor que usted haya vinculado (puerto 7443 por defecto del
lado del equipo). El instalador de Windows no descarga nada, ni siquiera WebView2. La búsqueda de nuevas versiones de la aplicación de escritorio,
desactivada por defecto, solo contacta con su origen (GitHub o un espejo interno) si usted la
activa.
