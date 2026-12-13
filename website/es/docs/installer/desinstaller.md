---
title: Desinstalar Hirzla
description: "Desinstale el gestor de contraseñas Hirzla en Windows, macOS y Linux, y sepa qué queda: bóveda, preferencias, host nativo."
---

# Desinstalar Hirzla

Al desinstalar Hirzla se retiran los ejecutables, pero **nunca su bóveda**: el archivo cifrado
permanece en el equipo, junto con sus preferencias. Esta página indica cómo desinstalar en cada
sistema y, después, qué queda y dónde.

## Antes de desinstalar { #avant-de-desinstaller }

- **¿Quiere conservar sus secretos?** Haga una copia de seguridad del archivo de la bóveda
  (consulte la tabla más abajo) y conserve su contraseña maestra o su kit de recuperación. Ese
  archivo se puede volver a abrir con una nueva instalación de Hirzla.
- **¿Quiere borrar la bóveda de este equipo?** Elimínela primero desde la aplicación,
  **Réglages › Données › Supprimer ce coffre…** (*Ajustes › Datos › Eliminar esta bóveda…*) (o
  `hirzla coffres supprimer ALIAS`). Esta eliminación retira también las claves de hardware de
  sus métodos de desbloqueo (Windows Hello, Touch ID), algo que no hace una simple eliminación
  del archivo. Consulte [Eliminar una bóveda](../utiliser/supprimer-un-coffre.md).
- **¿Su bóveda está vinculada a un servidor?** El dispositivo sigue registrado en el servidor y
  en los casilleros compartidos. Revóquelo desde otro de sus dispositivos (**Serveur › Vos
  appareils**, *Servidor › Sus dispositivos*) para que los casilleros cambien de clave. Consulte
  [Sus dispositivos](../equipe/appareils.md).

!!! warning "Limitación"
    La eliminación de una bóveda no sobrescribe el archivo: no garantiza el borrado físico en un
    SSD ni en un sistema de archivos con registro en diario.

## Desinstalar { #desinstaller }

=== "Windows"

    1. Salga de Hirzla (área de notificación › **Quitter**, *Salir*).
    2. Abra **Configuración › Aplicaciones › Aplicaciones instaladas**, elija **Hirzla** y
       después **Desinstalar**.

    La carpeta `C:\Program Files\Hirzla\` se elimina.

=== "macOS"

    Con Homebrew:

    ```sh
    brew uninstall --cask hirzla
    ```

    Sin Homebrew, no se proporciona ningún desinstalador. Elimine la aplicación, el manifiesto y
    los recibos del paquete:

    ```sh
    sudo rm -rf /Applications/Hirzla.app
    sudo rm "/Library/Application Support/Hirzla/hirzla-clients.manifest"
    sudo rmdir "/Library/Application Support/Hirzla"
    sudo pkgutil --forget app.hirzla.desktop.app
    sudo pkgutil --forget app.hirzla.desktop.manifest
    ```

    Si creó un enlace `/usr/local/bin/hirzla`, elimínelo también.

=== "Linux"

    ```sh
    sudo apt remove hirzla      # Debian, Ubuntu
    sudo dnf remove hirzla      # Fedora y distribuciones rpm
    ```

    Para el archivo de la línea de comandos, elimine la carpeta donde lo descomprimió.

## Lo que queda en el equipo { #ce-qui-reste-sur-le-poste }

Estos archivos pertenecen a su cuenta. Ningún instalador los elimina.

| Elemento | Windows | macOS | Linux |
| --- | --- | --- | --- |
| Bóveda predeterminada | `%APPDATA%\Hirzla\coffre.hirzla` | `~/Library/Application Support/Hirzla/coffre.hirzla` | `~/.local/share/hirzla/coffre.hirzla` |
| Bóvedas adicionales (`coffre-….hirzla`) | Misma carpeta que la bóveda predeterminada, salvo ubicación elegida | Ídem | Ídem |
| Anexo del modo Servidor (`….hirzla.serveur`) | Junto a cada bóveda vinculada a un servidor | Ídem | Ídem |
| Registro de bóvedas (archivo `coffres`, sin secretos) | `%APPDATA%\Hirzla\coffres` | `~/Library/Application Support/Hirzla/coffres` | `~/.config/hirzla/coffres` |
| Preferencias de la aplicación (`preferences.json`) | `%APPDATA%\app.hirzla.desktop\` | `~/Library/Application Support/app.hirzla.desktop/` | `~/.config/app.hirzla.desktop/` |
| Manifiesto del host nativo, si se colocó | Archivo elegido y clave del registro `…\NativeMessagingHosts\hirzla.native_host` | Carpeta `NativeMessagingHosts` del navegador | Carpeta `NativeMessagingHosts` o `native-messaging-hosts` del navegador |

En Linux, `$XDG_DATA_HOME` y `$XDG_CONFIG_HOME` sustituyen a `~/.local/share` y `~/.config`
cuando estas variables están definidas. El motor de renderizado de la aplicación también
conserva sus propios datos (tema, tiempo de visualización de un secreto revelado), en una carpeta
con el nombre `app.hirzla.desktop`, sin secretos.

Los fragmentos de un kit de recuperación y los archivos de exportación de casillero
(`.hirzla-export`) están donde usted los guardó.

## Borrarlo todo { #tout-effacer }

Para no dejar nada, después de la desinstalación:

1. Si no lo ha hecho, borre la bóveda desde la aplicación **antes** de desinstalar (consulte más
   arriba), para retirar las claves de Windows Hello o de Touch ID.
2. Elimine las carpetas de la tabla: `%APPDATA%\Hirzla` y `%APPDATA%\app.hirzla.desktop` en
   Windows; `~/Library/Application Support/Hirzla` y
   `~/Library/Application Support/app.hirzla.desktop` en macOS; `~/.local/share/hirzla`,
   `~/.config/hirzla` y `~/.config/app.hirzla.desktop` en Linux.
3. Elimine el manifiesto del host nativo y, en Windows, su clave del registro.
4. Retire la extensión desde la página de extensiones del navegador.
