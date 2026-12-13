---
title: Descargar Hirzla
description: "Descargue el gestor de contraseñas Hirzla 2.3.0 para Windows, macOS y Linux: archivos publicados, arquitecturas compatibles y verificación."
---

# Descargar Hirzla

Hirzla se descarga desde la página de versiones del repositorio de GitHub, sin cuenta ni
registro. La versión actual es la **2.3.0**, publicada el 13 de diciembre de 2026. Elija el
archivo de su sistema, verifíquelo y después siga la página de instalación correspondiente.

[Abrir la página de la última versión](https://github.com/Phdhebde/Hirzla/releases/latest){ .md-button .md-button--primary }

## Elegir el archivo { #choisir-le-fichier }

| Sistema | Archivo | Arquitectura | Instalación |
| --- | --- | --- | --- |
| Windows 10 y 11 | `Hirzla_2.3.0_x64_fr-FR.msi` | x64 | [Windows](windows.md) |
| macOS 11 y posteriores | `Hirzla_2.3.0_aarch64.pkg` | Apple Silicon (M1 y posteriores) | [macOS](macos.md) |
| Debian, Ubuntu | `Hirzla_2.3.0_amd64.deb` | x86-64 | [Linux](linux.md) |
| Fedora y otras distribuciones rpm | `Hirzla-2.3.0-1.x86_64.rpm` | x86-64 | [Linux](linux.md) |
| Linux, solo línea de comandos | `hirzla-cli-2.3.0-linux-x86_64.tar.gz` | x86-64 | [Linux](linux.md#archive-de-la-ligne-de-commande) |
| Extensión para Firefox y Chromium | `hirzla-extension-2.3.0.zip` | todas | [Extensión](extension.md) |
| Servidor `hirzlad` | `hirzlad-2.3.0-linux-x86_64.tar.gz` | Linux x86-64 | [Administrar](../administrer/installer.md) |

!!! warning "Limitación"
    No existe AppImage, ni versión para Mac Intel, ni versión para Windows ARM64, ni paquete
    para Linux ARM. Las aplicaciones Android e iOS no forman parte de los archivos publicados
    (consulte [Hirzla en un teléfono](telephones.md)).

En macOS, Hirzla también se instala con Homebrew: consulte [macOS](macos.md#avec-homebrew).

## Los demás archivos de la versión { #les-autres-fichiers-de-la-version }

Cada versión publica además archivos que sirven para verificarla:

| Archivo | Función |
| --- | --- |
| `SHA256SUMS` | Suma SHA-256 de cada uno de los demás archivos de la versión |
| `hirzla-clients-windows-x86_64.manifest`, `-macos-aarch64`, `-linux-x86_64` | Manifiesto de los ejecutables, firmado con la clave del editor de Hirzla. Se instala una copia con Hirzla, y el núcleo se niega a arrancar si no coincide |
| `*.cdx.json` (16 archivos) | Listas de componentes CycloneDX: los componentes de cada ejecutable |

Los archivos van acompañados también de una atestación de procedencia Sigstore, que se consulta
en GitHub (consulte [Verificar una descarga](../securite/verifier.md)).

## Verificar el archivo descargado { #verifier-le-fichier-telecharge }

Verifique al menos la suma antes de instalar. Descargue `SHA256SUMS` en la misma carpeta que su
archivo y después:

=== "Linux"

    ```sh
    sha256sum -c --ignore-missing SHA256SUMS
    ```

    La línea de su archivo debe terminar en `OK`.

=== "macOS"

    ```sh
    shasum -a 256 Hirzla_2.3.0_aarch64.pkg
    grep Hirzla_2.3.0_aarch64.pkg SHA256SUMS
    ```

    Las dos sumas deben ser idénticas.

=== "Windows"

    ```powershell
    Get-FileHash .\Hirzla_2.3.0_x64_fr-FR.msi -Algorithm SHA256
    Select-String Hirzla_2.3.0_x64_fr-FR.msi .\SHA256SUMS
    ```

    Las dos sumas deben ser idénticas (PowerShell las muestra en mayúsculas).

!!! warning "Limitación"
    Desde la 1.1.0, `SHA256SUMS` ya no va acompañado de una firma GPG (`SHA256SUMS.asc`), y la
    clave GPG de publicación no se ha publicado. La suma demuestra que el archivo no se ha
    dañado; para ir más allá (procedencia Sigstore, manifiesto firmado, compilación
    reproducible), siga [Verificar una descarga](../securite/verifier.md).

## Qué contiene la instalación { #ce-que-contient-linstallation }

Los instaladores (MSI, `.pkg`, deb, rpm) instalan cuatro ejecutables y el manifiesto:

| Ejecutable | Función |
| --- | --- |
| `hirzla-desktop` | La aplicación de escritorio |
| `hirzla-core` | El núcleo, único proceso que posee las claves; lo inicia la aplicación |
| `hirzla` | La línea de comandos |
| `hirzla-native-host` | El intermediario entre la extensión de navegador y el núcleo |
| `hirzla-clients.manifest` | La lista firmada de estos ejecutables, que el núcleo verifica |

El archivo comprimido de la línea de comandos contiene los mismos archivos, salvo
`hirzla-desktop`. Mantenga estos archivos juntos: el núcleo solo acepta clientes situados junto
a él.

## Y después { #et-ensuite }

1. Instale Hirzla: [Windows](windows.md), [macOS](macos.md) o [Linux](linux.md).
2. Cree su bóveda: [Primeros pasos](../utiliser/index.md).
3. Si lo desea, añada la [extensión de navegador](extension.md).
