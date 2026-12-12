---
title: Hirzla en un teléfono
description: "Aplicaciones Android e iOS del gestor de contraseñas Hirzla: en desarrollo, fuera de las versiones publicadas, y procedimiento para desarrolladores."
---

# Hirzla en un teléfono

Todavía no existe ninguna aplicación de Hirzla publicada para teléfono: ni en la App Store, ni en
Google Play, ni entre los archivos de las versiones. Las aplicaciones Android e iOS están en
desarrollo en el repositorio. Un desarrollador puede compilarlas e instalarlas en su propio
teléfono, según el procedimiento que se resume a continuación.

!!! note "En desarrollo"
    Fuera de los archivos publicados: las aplicaciones Android (ADR 0080) e iOS (ADR 0090) no
    forman parte de ninguna versión publicada, incluida la 2.2.0. Quedan fuera de la
    configuración prevista para una evaluación CSPN.

## Lo que hacen hoy las aplicaciones { #ce-que-font-les-applications-aujourdhui }

Según las notas de versión 2.0.0 a 2.2.0, ambas aplicaciones pueden crear y desbloquear una
bóveda, listar, revelar y copiar los secretos, mostrar los códigos TOTP, modificar un secreto,
gestionar varias bóvedas, unirse a su cuenta en modo Servidor y sincronizar. Android ofrece
además el autocompletado en las demás aplicaciones; iOS se desbloquea con Face ID.

!!! warning "Limitación"
    Una compilación de publicación del núcleo de Android se niega a arrancar mientras no esté
    escrita la comprobación del certificado de la aplicación, y la clave de firma del APK
    todavía no se ha elegido (ADR 0083, en estado «propuesto»). En el iPhone, con una cuenta de
    Apple gratuita, la aplicación deja de abrirse al cabo de 7 días si no se vuelve a instalar.

## Procedimiento para desarrolladores, en resumen { #procedure-de-developpeur-en-resume }

Este procedimiento está dirigido a desarrolladores. Compila la aplicación desde el código fuente
en un equipo y después la instala en el teléfono conectado por USB. La versión completa está en
[`docs/installer-sur-un-telephone.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/installer-sur-un-telephone.md)
(en francés).

| | iPhone | Android |
| --- | --- | --- |
| Equipo | Mac con Xcode | Mac o Linux |
| Teléfono | iOS 18 o superior | Android 14 o superior, arm64 |
| Herramientas | Rust, repositorio clonado, Xcode, `xcodegen`, Apple ID (equipo personal gratuito) | Rust, repositorio clonado, SDK y NDK de Android 27.1.12297006, `cargo-ndk`, `tauri-cli` 2, JDK 17 o superior |
| Preparar el teléfono | «Confiar» en el equipo y después Modo de desarrollador | Opciones para desarrolladores y después «Depuración por USB» |
| Comando | `HIRZLA_TEAM=ABCDE12345 apps/ios/scripts/install-iphone.sh` | `apps/mobile/scripts/install-android.sh` |
| Firma | Cuenta de Apple gratuita: hay que repetirla cada 7 días | Clave de depuración del equipo |

Cada script comprueba primero el equipo y el teléfono, e indica lo que falta. Después de la
primera instalación en un iPhone, apruebe su cuenta de desarrollador en
**Ajustes › General › VPN y gestión de dispositivos**. En Android, active el autocompletado
desde Hirzla › Réglages (*Ajustes*) › **Choisir Hirzla dans les réglages d'Android** (*Elegir
Hirzla en los ajustes de Android*).

### Actualizar { #mettre-a-jour }

Vuelva a ejecutar el mismo comando: las bóvedas se conservan. En Android, el APK debe estar
firmado con la misma clave que la versión instalada.

### Lo que borra la bóveda del teléfono { #ce-qui-efface-le-coffre-du-telephone }

La bóveda vive en el almacenamiento privado de la aplicación, excluido de las copias de
seguridad del teléfono. Se elimina cuando:

- elimina o desinstala la aplicación;
- cambia el identificador de la aplicación de iPhone (`HIRZLA_BUNDLE_ID`);
- pasa de un APK de desarrollo a un APK firmado con otra clave: Android exige desinstalar
  primero.

Antes de cualquiera de estas operaciones, conserve una forma de recuperar sus secretos: otro
dispositivo vinculado a la misma cuenta (modo Servidor), una
[exportación de casillero](../utiliser/exporter-un-casier.md) o el
[kit de recuperación](../utiliser/recouvrement.md).

## Mientras tanto { #en-attendant }

En un teléfono no puede usar Hirzla con una versión publicada. Para seguir el avance, consulte
[Estado de las funciones](../decouvrir/fonctions.md) y [El proyecto](../aide/projet.md).
