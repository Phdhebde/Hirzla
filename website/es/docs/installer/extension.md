---
title: Instalar la extensión de navegador
description: Instale la extensión del gestor de contraseñas Hirzla en Firefox, Chrome, Edge o Brave, y declare manualmente el host nativo que la conecta a la bóveda.
---

# Instalar la extensión de navegador

La extensión de Hirzla rellena sus credenciales y le ofrece sus llaves de acceso en Firefox (128
y posteriores) y en los navegadores Chromium (Chrome, Chromium, Edge, Brave, versión 121 y
posteriores). No está publicada en ninguna tienda: usted la carga desde el archivo
`hirzla-extension-2.2.0.zip` y después declara manualmente el **host nativo**, el pequeño
programa `hirzla-native-host` que la conecta al núcleo.

La instalación se hace en tres pasos: cargar la extensión, declarar el host nativo y comprobar.
Hirzla ya debe estar instalado en el equipo ([Windows](windows.md), [macOS](macos.md) o
[Linux](linux.md)).

!!! warning "Limitación"
    Ningún instalador (MSI, `.pkg`, deb, rpm) declara el host nativo, no existe un paquete de
    Firefox firmado por Mozilla, y la extensión no está en la Chrome Web Store ni en
    addons.mozilla.org. En Firefox, la extensión es un complemento temporal que hay que volver
    a cargar después de cada reinicio del navegador.

## 1. Cargar la extensión { #1-charger-lextension }

Descomprima `hirzla-extension-2.2.0.zip` en una carpeta que vaya a conservar (por ejemplo,
`~/hirzla-extension`). El archivo `manifest.json` está en la raíz de esa carpeta.

=== "Firefox"

    1. Abra `about:debugging` y después **Este Firefox**.
    2. Haga clic en **Cargar complemento temporal…** y elija el archivo `manifest.json` de la
       carpeta.

    El identificador de la extensión es fijo: `extension@hirzla.invalid`. El complemento
    desaparece al cerrar Firefox: repita estos dos pasos en cada reinicio.

=== "Chrome, Chromium, Edge, Brave"

    1. Abra `chrome://extensions` (`edge://extensions` en Edge, `brave://extensions` en Brave)
       y active el **Modo de desarrollador**.
    2. Haga clic en **Cargar descomprimida** (**Cargar desempaquetada** en Edge) y elija la
       carpeta.
    3. Anote el **identificador** que aparece bajo el nombre de la extensión (32 letras): se usa
       en el paso siguiente.

    El identificador depende de la ubicación de la carpeta. Si mueve la carpeta, o si instala la
    extensión en otro equipo, el identificador cambia: repita el paso 2 con el nuevo
    identificador. Chrome indica una clave `browser_specific_settings` desconocida: es propia
    de Firefox y no tiene ningún efecto.

## 2. Declarar el host nativo { #2-declarer-lhote-natif }

El navegador inicia `hirzla-native-host` a partir de un pequeño archivo JSON, el **manifiesto
del host**, que debe llamarse `hirzla.native_host.json`.

### Escribir el manifiesto { #ecrire-le-manifeste }

Parta de la plantilla que corresponda a su navegador. Las plantillas están en la carpeta
`native-host-manifests/` del archivo de la línea de comandos para Linux, y en el repositorio:
[`firefox.json`](https://github.com/Phdhebde/Hirzla/blob/main/apps/extension/native-host-manifests/firefox.json),
[`chromium.json`](https://github.com/Phdhebde/Hirzla/blob/main/apps/extension/native-host-manifests/chromium.json).

1. Sustituya `path` por la ruta absoluta del host nativo:

    | Instalación | Ruta de `hirzla-native-host` |
    | --- | --- |
    | Windows (MSI) | `C:\\Program Files\\Hirzla\\hirzla-native-host.exe` (barras invertidas duplicadas en el JSON) |
    | macOS (`.pkg` o Homebrew) | `/Applications/Hirzla.app/Contents/MacOS/hirzla-native-host` |
    | Linux (deb, rpm) | `/usr/bin/hirzla-native-host` |
    | Linux (archivo comprimido) | La carpeta donde lo descomprimió, por ejemplo `/opt/hirzla/hirzla-native-host` |

2. Para un navegador Chromium, sustituya `IDENTIFIANT_DE_L_EXTENSION` por el identificador
   anotado en el paso 1.
3. No cambie el nombre `hirzla.native_host`: es el que invoca la extensión.

Ejemplo para Chrome en Linux:

```json
{
  "name": "hirzla.native_host",
  "description": "Hirzla : hôte de messagerie native de l'extension",
  "path": "/usr/bin/hirzla-native-host",
  "type": "stdio",
  "allowed_origins": ["chrome-extension://abcdefghijklmnopabcdefghijklmnop/"]
}
```

Ejemplo para Firefox en Windows:

```json
{
  "name": "hirzla.native_host",
  "description": "Hirzla : hôte de messagerie native de l'extension",
  "path": "C:\\Program Files\\Hirzla\\hirzla-native-host.exe",
  "type": "stdio",
  "allowed_extensions": ["extension@hirzla.invalid"]
}
```

El host nativo debe permanecer en la misma carpeta que `hirzla-core`: el núcleo solo lo acepta
junto a él. No lo copie en otro lugar.

### Colocar el manifiesto { #placer-le-manifeste }

=== "Linux"

    Copie `hirzla.native_host.json` en la carpeta de su navegador. La carpeta «para todo el
    equipo» requiere derechos de administrador.

    | Navegador | Para su cuenta | Para todo el equipo |
    | --- | --- | --- |
    | Firefox | `~/.mozilla/native-messaging-hosts/` | `/usr/lib/mozilla/native-messaging-hosts/` o `/usr/lib64/mozilla/native-messaging-hosts/` |
    | Chrome | `~/.config/google-chrome/NativeMessagingHosts/` | `/etc/opt/chrome/native-messaging-hosts/` |
    | Chromium | `~/.config/chromium/NativeMessagingHosts/` | `/etc/chromium/native-messaging-hosts/` |
    | Edge | `~/.config/microsoft-edge/NativeMessagingHosts/` | `/etc/opt/edge/native-messaging-hosts/` |
    | Brave | `~/.config/BraveSoftware/Brave-Browser/NativeMessagingHosts/` | |

    Por ejemplo, para Firefox:

    ```sh
    mkdir -p ~/.mozilla/native-messaging-hosts
    cp hirzla.native_host.json ~/.mozilla/native-messaging-hosts/
    ```

    Un navegador instalado mediante **Snap** o **Flatpak** está aislado: Chromium no puede
    iniciar en él el host nativo, y Firefox en Snap solo lo consigue según la versión, a través
    del portal del escritorio. Es preferible un navegador instalado con el paquete del sistema.

=== "macOS"

    Copie `hirzla.native_host.json` en la carpeta de su navegador:

    | Navegador | Para su cuenta | Para todo el equipo |
    | --- | --- | --- |
    | Firefox | `~/Library/Application Support/Mozilla/NativeMessagingHosts/` | `/Library/Application Support/Mozilla/NativeMessagingHosts/` |
    | Chrome | `~/Library/Application Support/Google/Chrome/NativeMessagingHosts/` | `/Library/Google/Chrome/NativeMessagingHosts/` |
    | Chromium | `~/Library/Application Support/Chromium/NativeMessagingHosts/` | `/Library/Application Support/Chromium/NativeMessagingHosts/` |
    | Edge | `~/Library/Application Support/Microsoft Edge/NativeMessagingHosts/` | `/Library/Microsoft/Edge/NativeMessagingHosts/` |
    | Brave | `~/Library/Application Support/BraveSoftware/Brave-Browser/NativeMessagingHosts/` | |

    Por ejemplo, para Chrome:

    ```sh
    mkdir -p ~/Library/Application\ Support/Google/Chrome/NativeMessagingHosts
    cp hirzla.native_host.json ~/Library/Application\ Support/Google/Chrome/NativeMessagingHosts/
    ```

=== "Windows"

    En Windows, el navegador encuentra el manifiesto mediante una clave del registro.

    1. Guarde `hirzla.native_host.json` en una carpeta que le pertenezca, por ejemplo
       `%LOCALAPPDATA%\Hirzla\`.
    2. Cree la clave del registro de su navegador. Su **valor predeterminado** es la ruta
       completa del manifiesto. En `HKEY_CURRENT_USER` (`HKCU`) para su cuenta, en
       `HKEY_LOCAL_MACHINE` (`HKLM`) para todo el equipo.

    | Navegador | Clave |
    | --- | --- |
    | Firefox | `HKCU\Software\Mozilla\NativeMessagingHosts\hirzla.native_host` |
    | Chrome | `HKCU\Software\Google\Chrome\NativeMessagingHosts\hirzla.native_host` |
    | Chromium | `HKCU\Software\Chromium\NativeMessagingHosts\hirzla.native_host` |
    | Edge | `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\hirzla.native_host` |
    | Brave | `HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\hirzla.native_host` |

    Por ejemplo, para Chrome, en un símbolo del sistema:

    ```bat
    reg add "HKCU\Software\Google\Chrome\NativeMessagingHosts\hirzla.native_host" /ve /t REG_SZ /d "%LOCALAPPDATA%\Hirzla\hirzla.native_host.json" /f
    ```

    Basta con una clave en una de las dos vistas del registro (64 o 32 bits).

Reinicie el navegador después de colocar el manifiesto. En Firefox, vuelva a cargar después el
complemento temporal (paso 1).

## 3. Comprobar { #3-verifier }

1. Desbloquee la bóveda con la aplicación (o con `hirzla unlock`). La extensión nunca desbloquea
   la bóveda por sí misma.
2. Vaya a una página `https` cuyas credenciales estén guardadas en Hirzla con su dirección
   exacta.
3. Haga clic en el icono de Hirzla de la barra de herramientas, o pulse ++alt+shift+h++. La
   ventana de la extensión indica «Ouvert» (*Desbloqueado*) y ofrece un botón **Remplir**
   (*Rellenar*) para cada credencial.

| Mensaje | Causa y solución |
| --- | --- |
| «L'hôte Hirzla n'est pas installé pour ce navigateur…» (*El host de Hirzla no está instalado para este navegador…*) | No se encuentra el manifiesto, su nombre no es `hirzla.native_host.json`, o el identificador de la extensión no coincide (Chromium). Repita el paso 2 |
| «Le noyau Hirzla n'est pas démarré…» (*El núcleo de Hirzla no está iniciado…*) | Abra Hirzla o ejecute `hirzla unlock` |
| «Le coffre est verrouillé…» (*La bóveda está bloqueada…*) | Desbloquee la bóveda en la aplicación y vuelva a abrir la ventana de la extensión |
| «Hirzla ne remplit que les pages servies en https.» (*Hirzla solo rellena las páginas servidas por https.*) | La página está en `http`: Hirzla se niega a rellenarla |
| «Aucun identifiant enregistré pour ce site exact.» (*No hay credenciales guardadas para este sitio exacto.*) | La dirección guardada difiere de la página (subdominio, `www.`): corrija las direcciones web del secreto en la aplicación |

El uso se describe en [Rellenar y guardar en el navegador](../utiliser/navigateur.md), y las
llaves de acceso en [Llaves de acceso](../utiliser/cles-d-acces.md).

## Actualizar la extensión { #mettre-a-jour-lextension }

Con cada nueva versión de Hirzla, descargue el nuevo zip, sustituya el contenido de la carpeta
de la extensión y vuelva a cargarla (botón de recarga en `chrome://extensions`, o nueva carga
temporal en Firefox). Conserve la misma carpeta para que el identificador de Chromium no cambie.
El manifiesto del host sigue siendo válido mientras no cambie la ruta de `hirzla-native-host`.

## Retirar la extensión { #retirer-lextension }

Retírela desde la página de extensiones del navegador y después elimine el archivo
`hirzla.native_host.json` (o la clave del registro en Windows). La desinstalación de Hirzla no
los elimina.
