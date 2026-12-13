---
title: Implementar en una red aislada
description: "Hirzla en una red aislada sin Internet: ninguna conexión saliente, instalación sin conexión, WebView2, verificación, actualizaciones, hirzlad interno."
---

# Implementar en una red aislada

Hirzla funciona sin acceso a Internet: no envía ninguna telemetría, no carga nada desde un CDN, y
la búsqueda de nuevas versiones de la aplicación está desactivada por defecto. El único
intercambio de red posible es el de un equipo en modo Servidor hacia el servidor `hirzlad` que usted haya vinculado, y el propio `hirzlad` no abre
ninguna conexión saliente. Esta guía describe una implementación completa en una red aislada:
preparación de los archivos, instalación de los equipos, servidor interno, actualizaciones y las
limitaciones actuales.

## Qué se conecta y a qué { #ce-qui-se-connecte-et-a-quoi }

| Componente | Conexiones de red |
| --- | --- |
| Núcleo `hirzla-core` en modo Self | Ninguna. |
| Núcleo en modo Servidor | Solo hacia el servidor vinculado, durante una sincronización o una acción de uso compartido, y nada antes de confirmar su huella. |
| Aplicación de escritorio, CLI, host nativo | Ninguna: se comunican con el núcleo por un canal local (socket Unix o canalización con nombre), nunca por TCP. |
| Extensión de navegador | Ninguna: se comunica con el host nativo del equipo. |
| Servidor `hirzlad` | Escucha en dos puertos (dispositivos y administración) y no abre ninguna conexión saliente. Una prueba del proyecto lo verifica con `strace`. |

No existe ninguna verificación en línea de licencia, de revocación de certificados ni de versión.

## 1. Preparar los archivos en un equipo conectado { #1-preparer-les-fichiers-sur-un-poste-connecte }

1. En un equipo con acceso a Internet, descargue desde la
   [página de la última versión](https://github.com/Phdhebde/Hirzla/releases/latest) los archivos
   que necesite, y siempre `SHA256SUMS`:

    | Archivo | Para |
    | --- | --- |
    | `Hirzla_2.3.0_x64_fr-FR.msi` | equipos con Windows 10 y 11, x64 |
    | `Hirzla_2.3.0_aarch64.pkg` | equipos con macOS 11 y posteriores, Apple Silicon |
    | `Hirzla_2.3.0_amd64.deb`, `Hirzla-2.3.0-1.x86_64.rpm` | equipos Linux x86-64 |
    | `hirzla-cli-2.3.0-linux-x86_64.tar.gz` | CLI, núcleo y host nativo para otra distribución Linux, y plantillas de manifiesto del host nativo |
    | `hirzla-extension-2.3.0.zip` | extensión de navegador |
    | `hirzlad-2.3.0-linux-x86_64.tar.gz` | servidor `hirzlad` y `hirzla-audit-verify` |

2. Verifique las sumas y después, mientras tenga red, la procedencia (consulte
   [Verificar una descarga](../securite/verifier.md)):

    ```sh
    sha256sum -c --ignore-missing SHA256SUMS
    gh attestation verify Hirzla_2.3.0_amd64.deb --repo Phdhebde/Hirzla
    ```

    `sha256sum` funciona sin conexión; `gh attestation verify` necesita acceso a la red.

3. Obtenga también lo que Hirzla no incluye:
    - para Windows, el instalador **independiente** del «WebView2 Runtime Evergreen» de
      Microsoft, si sus equipos aún no lo tienen;
    - para Linux, los paquetes de los que depende Hirzla, desde su réplica interna:
      `libwebkit2gtk-4.1-0`, `libgtk-3-0`, `libayatana-appindicator3-1`, `libudev1` (nombres
      de Debian y Ubuntu).

4. Transfiera todo a la red aislada por su circuito habitual (soporte extraíble controlado,
   estación de tránsito) y vuelva a verificar `SHA256SUMS` a la llegada.

!!! warning "Limitación"
    `SHA256SUMS` solo está firmado con GPG para la versión 1.0.0, y la clave pública GPG todavía
    no se ha publicado. Para una prueba de origen verificable sin conexión, compare el manifiesto
    de los clientes con la clave del editor mediante `hirzla-signer`, que deberá compilar usted
    mismo desde la etiqueta de la versión: consulte [Verificar una descarga](../securite/verifier.md).

## 2. Instalar los equipos { #2-installer-les-postes }

=== "Windows"

    1. Si es necesario, implemente primero el WebView2 Runtime sin conexión, con sus
       herramientas habituales. El instalador de Hirzla no lo incluye ni lo descarga.
    2. Implemente el MSI. Instala Hirzla en `C:\Program Files\Hirzla\`.
    3. El MSI no está firmado con Authenticode: Windows puede mostrar una advertencia de
       SmartScreen. Consulte [Instalar en Windows](../installer/windows.md).

=== "macOS"

    1. Instale el paquete en línea de comandos:
       `sudo installer -pkg Hirzla_2.3.0_aarch64.pkg -target /`.
    2. El paquete no está firmado por Apple: Gatekeeper puede bloquearlo si se abre desde el
       Finder. Consulte [Instalar en macOS](../installer/macos.md).
    3. Homebrew necesita acceso a la red: no es adecuado para una red aislada.

=== "Linux"

    1. Ponga las dependencias a disposición mediante su réplica interna.
    2. Instale el paquete local: `sudo apt install ./Hirzla_2.3.0_amd64.deb` o
       `sudo dnf install ./Hirzla-2.3.0-1.x86_64.rpm`.
    3. Se necesita glibc 2.34 o más reciente (Ubuntu 22.04, Debian 12 o más recientes) y
       WebKitGTK 4.1.

Para la extensión, cargue la carpeta descomprimida de `hirzla-extension-2.3.0.zip` y coloque a
mano el manifiesto del host nativo: ningún instalador lo hace. Consulte
[Instalar la extensión](../installer/extension.md).

!!! warning "Limitación"
    La extensión no está publicada en ninguna tienda y no existe ningún paquete firmado por
    Mozilla. En Firefox, se carga como complemento temporal y desaparece al reiniciar el
    navegador; en Chromium, requiere el modo de desarrollador.

## 3. Comprobar que no sale ninguna conexión { #3-verifier-quaucun-appel-ne-sort }

- Bloquee todo el tráfico saliente de los equipos, salvo hacia el servidor `hirzlad` si lo usa, y
  compruebe que Hirzla funciona: creación de la bóveda, desbloqueo, autorrelleno en el navegador,
  sincronización.
- Observe las conexiones de un equipo con sus herramientas habituales (registro del cortafuegos,
  `ss -tnp` en Linux): solo debe aparecer el núcleo en modo Servidor, hacia la dirección del
  servidor.
- El código es público: la regla «ninguna conexión de red saliente no configurada» forma parte
  de las reglas no negociables del proyecto
  ([Contribuir](../contribuer/index.md#regles-non-negociables)).

## 4. Instalar un servidor `hirzlad` interno { #4-installer-un-serveur-hirzlad-interne }

El servidor es un archivo comprimido para Linux x86-64 sin dependencias de red. Es adecuado tal
cual para una red aislada:

- `hirzlad` escucha en dos direcciones IP literales, una para los dispositivos y otra para la
  administración, con certificados emitidos por **la autoridad de certificación de su
  organización**. No genera ningún certificado.
- Los equipos se vinculan a él mediante un enlace de invitación `hirzla-invitation:…` o mediante
  la dirección `hirzla://HÔTE[:PORT]` (puerto 7443 por defecto del lado del equipo), el
  certificado de la autoridad y la huella del servidor. El nombre de host lo resuelve el DNS
  interno del equipo.
- El registro de auditoría se verifica y se exporta sin conexión con `hirzla-audit-verify`.

El procedimiento completo está en [Instalar e inicializar hirzlad](../administrer/installer.md).

!!! warning "Limitación"
    `hirzlad` no envía por sí mismo su registro a un SIEM: el transporte syslog TLS no está
    programado. `hirzla-audit-verify --export syslog` produce los mensajes en su salida
    estándar, y usted debe encaminarlos con sus propias herramientas. No hay replicación en
    varios nodos ni sello mediante HSM: un solo nodo, sellado por un quórum de depositarios.

## 5. Actualizar sin conexión { #5-mettre-a-jour-hors-ligne }

En una red aislada nada cambia: la búsqueda de nuevas versiones de la aplicación de escritorio
sigue desactivada mientras nadie la active. Para prohibirla en todo el parque, coloque en cada
equipo el archivo `mise-a-jour.conf` con `source = aucune`, o la regla correspondiente de la
política de la organización ([Para un administrador](../installer/mise-a-jour.md#pour-un-administrateur)). La vía real hoy:

1. Lea las notas de la nueva versión. Cuando indiquen «Mettez à jour le serveur» (*Actualice el
   servidor*), actualice `hirzlad` (y `hirzla-audit-verify`) antes que los equipos.
2. Prepare y verifique los nuevos archivos como en el paso 1.
3. Instale el nuevo instalador sobre el anterior: MSI, `.pkg`, o `apt`/`dnf` del nuevo paquete
   local.
4. En cada equipo, la aplicación, la CLI, el host nativo y el núcleo deben ser de la misma
   versión. Si el núcleo anterior sigue en ejecución, la aplicación muestra «Accès refusé :
   cette application n'est pas autorisée à parler au noyau…» (*Acceso denegado: esta aplicación
   no está autorizada a comunicarse con el núcleo…*): cierre la sesión o reinicie el equipo. El
   paquete de macOS detiene por sí mismo el núcleo anterior.

!!! warning "Limitación"
    Hirzla puede aplicar un paquete de actualización sin conexión firmado con la clave del editor
    (`.hirzla-maj`, en línea de comandos: `hirzla mise-a-jour verifier` y después `appliquer`),
    pero **todavía no se ha publicado ningún paquete de este tipo**. Los instaladores MSI, deb,
    rpm y `.pkg` no impiden volver a una versión anterior. Consulte
    [Actualización sin conexión](../cli/mise-a-jour.md).

Desde la versión 2.3.0, la aplicación de escritorio también puede buscar nuevas versiones en un
origen configurado (ADR 0094, en francés), por ejemplo un espejo interno en `https://`. Esta
búsqueda está desactivada de forma predeterminada; sin un espejo accesible desde la red aislada,
las vías anteriores siguen siendo las previstas. Consulte
[Actualizar](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree).

## Consulte también { #voir-aussi }

- [Sistemas compatibles](../decouvrir/plateformes.md)
- [Actualizar](../installer/mise-a-jour.md)
- [Visión general de la administración](../administrer/index.md)
