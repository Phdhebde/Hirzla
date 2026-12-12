---
title: Instalar Hirzla en Linux
description: "Instale el gestor de contraseñas Hirzla en Linux x86-64: paquete deb o rpm, WebKitGTK 4.1, glibc 2.34, archivo de la línea de comandos."
---

# Instalar Hirzla en Linux

Hirzla se instala en Linux **x86-64** mediante un paquete deb (Debian, Ubuntu) o rpm (Fedora y
distribuciones rpm). Los ejecutables requieren la **glibc 2.34** o más reciente y
**WebKitGTK 4.1**: en la práctica, Ubuntu 22.04, Debian 12 y sus sucesoras. Para un equipo sin
interfaz gráfica, un archivo comprimido contiene únicamente la línea de comandos.

!!! warning "Limitación"
    No se publica ninguna AppImage, y no existe paquete para procesadores ARM. Los paquetes no
    están firmados con GPG ni se distribuyen mediante un repositorio de paquetes: verifique el
    archivo descargado ([Descargar](index.md#verifier-le-fichier-telecharge)).

## Dependencias { #dependances }

Los paquetes declaran estas dependencias, que el gestor de paquetes instala desde los
repositorios de la distribución (o desde su réplica interna):

| Paquete deb | Biblioteca rpm | Función |
| --- | --- | --- |
| `libwebkit2gtk-4.1-0` | `libwebkit2gtk-4.1.so.0` | Motor de renderizado de la aplicación |
| `libgtk-3-0` | `libgtk-3.so.0` | Ventanas |
| `libayatana-appindicator3-1` | `libayatana-appindicator3.so.1` | Icono en el área de notificación |
| `libudev1` | `libudev.so.1` | Llaves de seguridad FIDO2 por USB |

En RHEL y openSUSE no se ha comprobado la disponibilidad de WebKitGTK 4.1 ni de
`ayatana-appindicator`.

## Instalar el paquete { #installer-le-paquet }

=== "Debian, Ubuntu"

    ```sh
    sudo apt install ./Hirzla_2.2.0_amd64.deb
    ```

    El `./` es necesario: indica a `apt` que se trata de un archivo local.

=== "Fedora y distribuciones rpm"

    ```sh
    sudo dnf install ./Hirzla-2.2.0-1.x86_64.rpm
    ```

    En openSUSE: `sudo zypper install ./Hirzla-2.2.0-1.x86_64.rpm`. El paquete no está
    firmado con GPG: `rpm -K` solo informa de sumas de comprobación, no de una firma.

El paquete se llama `hirzla`. Instala:

| Elemento | Ubicación |
| --- | --- |
| Ejecutables `hirzla-desktop`, `hirzla-core`, `hirzla`, `hirzla-native-host` | `/usr/bin/` |
| Manifiesto de los ejecutables | `/usr/bin/hirzla-clients.manifest` |
| Acceso directo de la aplicación | `/usr/share/applications/Hirzla.desktop` |

El paquete no ejecuta ningún script durante la instalación, no declara el host nativo de la
extensión y no instala ningún servicio.

Inicie **Hirzla** desde el menú de aplicaciones, o `hirzla-desktop` en un terminal. Aparece la
pantalla **Bienvenue dans Hirzla** (*Bienvenido a Hirzla*): haga clic en **Créer mon coffre**
(*Crear mi bóveda*) y siga [Primeros pasos](../utiliser/index.md).

![Pantalla «Bienvenue dans Hirzla» en el primer inicio, con el botón «Créer mon coffre»](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Pantalla «Bienvenue dans Hirzla» en el primer inicio, con el botón «Créer mon coffre»](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La bóveda se crea en `~/.local/share/hirzla/coffre.hirzla` (o
`$XDG_DATA_HOME/hirzla/coffre.hirzla` si esta variable está definida).

## Archivo de la línea de comandos { #archive-de-la-ligne-de-commande }

Para un servidor, un equipo sin interfaz gráfica o una distribución sin paquete adecuado,
`hirzla-cli-2.2.0-linux-x86_64.tar.gz` contiene:

| Archivo | Función |
| --- | --- |
| `hirzla` | La línea de comandos |
| `hirzla-core` | El núcleo |
| `hirzla-native-host` | El host nativo de la extensión |
| `hirzla-clients.manifest` | El manifiesto firmado de los ejecutables |
| `native-host-manifests/chromium.json`, `firefox.json` | Plantillas de declaración del host nativo |
| `LICENSE`, `NOTICE` | Licencia y avisos |

1. Descomprima el archivo en una carpeta que solo usted (o root) pueda modificar, por
   ejemplo:

    ```sh
    sudo mkdir -p /opt/hirzla
    sudo tar -xzf hirzla-cli-2.2.0-linux-x86_64.tar.gz -C /opt/hirzla --strip-components=1
    ```

2. Mantenga `hirzla`, `hirzla-core`, `hirzla-native-host` y `hirzla-clients.manifest` **en la
   misma carpeta**: el núcleo solo arranca con su manifiesto al lado, y solo acepta clientes
   situados junto a él.
3. Cree la bóveda: `/opt/hirzla/hirzla init`. Consulte [Línea de comandos](../cli/index.md).

El archivo no contiene la aplicación de escritorio. La glibc 2.34 sigue siendo necesaria.

## Área de notificación { #zone-de-notification }

El icono de Hirzla aparece en el área de notificación si el escritorio tiene una. GNOME no la
tiene sin una extensión (por ejemplo, «AppIndicator»): en ese caso, al cerrar la ventana se
bloquea la bóveda y se detiene la aplicación, algo que Hirzla le indica.

## Bloquear la memoria del núcleo { #verrouiller-la-memoire-du-noyau }

Para que ningún secreto pueda escribirse en el archivo de intercambio (swap), el núcleo bloquea
su memoria cuando el límite `memlock` de su cuenta lo permite. Aumente este límite (por ejemplo,
`DefaultLimitMEMLOCK=infinity` en `/etc/systemd/user.conf`, o una línea `memlock` en
`/etc/security/limits.conf`), vuelva a abrir su sesión, desbloquee la bóveda y compruebe:

```sh
hirzla status
```

Resultado esperado: «Mémoire verrouillée : appliqué» (*Memoria bloqueada: aplicado*). En Windows
y macOS, la memoria del núcleo no se bloquea (consulte
[Modelo de amenazas y límites](../securite/modele-de-menace.md)).

## Llave de seguridad FIDO2 { #cle-de-securite-fido2 }

Una llave de seguridad FIDO2 compatible con la extensión `hmac-secret` puede desbloquear la
bóveda (**Réglages › Sécurité › Déverrouillage**, *Ajustes › Seguridad › Desbloqueo*). Según la
distribución, el acceso a una llave USB puede requerir una regla udev de la distribución o del
fabricante. El chip TPM no se utiliza. Consulte
[Bloquear y desbloquear](../utiliser/deverrouillage.md).

## Escritura automática { #saisie-automatique }

La escritura automática en otra aplicación funciona en X11. En Wayland sin un servidor X accesible, el
botón **Saisir dans une application…** (*Escribir en una aplicación…*) no aparece.

## Desinstalar { #desinstaller }

`sudo apt remove hirzla` o `sudo dnf remove hirzla`. Su bóveda no se elimina: consulte
[Desinstalar Hirzla](desinstaller.md).
