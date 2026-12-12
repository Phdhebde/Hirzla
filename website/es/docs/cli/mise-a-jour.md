---
title: Actualización sin conexión por línea de comandos
description: "Aplique sin red una actualización firmada de Hirzla con hirzla mise-a-jour: firma híbrida poscuántica, contenido verificado, sin vuelta atrás."
---

# Actualización sin conexión

`hirzla mise-a-jour` verifica e instala un paquete de actualización firmado por el editor,
transportado en un soporte extraíble o mediante las herramientas de gestión de su parque. No se
usa ni la red ni el núcleo: es la vía prevista para los equipos en red aislada.

!!! warning "Limitación"
    Hasta la fecha no se ha publicado ningún paquete de actualización sin conexión
    (`.hirzla-maj`): las releases solo contienen los instaladores. Para actualizar, instale la
    nueva versión con su instalador (`.msi`, `.pkg`, `.deb`, `.rpm`): consulte
    [Actualizar](../installer/mise-a-jour.md). Los comandos siguientes sirven para los
    paquetes que el editor pudiera proporcionar por separado.

## Qué se verifica { #ce-qui-est-verifie }

Antes de cualquier instalación, la CLI comprueba:

1. **La firma**: el paquete debe llevar la firma híbrida del editor (ECDSA P-384 y ML-DSA-87;
   ambas deben ser válidas), verificada con la clave del editor compilada en `hirzla`, antes
   incluso de leer el manifiesto.
2. **El contenido**: cada archivo se somete a hash (SHA-384) y se compara con el manifiesto
   firmado; se rechaza un contenido modificado, truncado o seguido de bytes adicionales. Solo
   se permiten los archivos `hirzla`, `hirzla-core`, `hirzla-desktop`, `hirzla-native-host` y
   `hirzla-clients.manifest`.
3. **El manifiesto de clientes** incluido: firmado con la misma clave, de la misma versión y
   del mismo sistema, debe nombrar exactamente los ejecutables del paquete.
4. **El sistema**: el paquete debe corresponder al sistema y a la arquitectura de `hirzla`
   (`linux-x86_64`, `windows-x86_64`, `macos-aarch64`).
5. **La versión**: debe ser estrictamente superior a la versión instalada.

### Sin vuelta atrás { #pas-de-retour-en-arriere }

`appliquer` rechaza una versión igual o anterior a la instalada («retour en arrière refusé»,
*vuelta atrás rechazada*), sin opción para forzarla. La versión instalada es la mayor entre la
de `hirzla` y la del archivo `.hirzla-version` de la carpeta de instalación. Así, un paquete
antiguo pero auténtico no puede reinstalar una versión que contenía una vulnerabilidad
corregida desde entonces.

Los archivos se escriben junto a su destino, se verifican y luego se colocan todos a la vez
mediante cambio de nombre. Un fallo antes de esta etapa no modifica nada.

## `mise-a-jour verifier` { #mise-a-jour-verifier }

Verifica un paquete y muestra su contenido, sin instalar nada.

```text
hirzla mise-a-jour verifier FICHIER [--cle-editeur FICHIER]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--cle-editeur` | archivo | clave compilada | Clave pública del editor que se debe usar. Reservada al desarrollo: las versiones publicadas la rechazan. |

La CLI muestra «Paquet authentique : signature hybride de l'éditeur vérifiée, contenu intact.»
(*paquete auténtico: firma híbrida del editor verificada, contenido intacto*), la versión, el
sistema, cada archivo con su tamaño y su SHA-384, y si puede aplicarse en este equipo.

```sh
hirzla mise-a-jour verifier hirzla-2.3.0-linux-x86_64.hirzla-maj
```

## `mise-a-jour appliquer` { #mise-a-jour-appliquer }

Verifica el paquete y, después, lo instala.

```text
hirzla mise-a-jour appliquer FICHIER [--repertoire DOSSIER] [--cle-editeur FICHIER]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--repertoire` | carpeta | carpeta real de `hirzla` (enlaces simbólicos resueltos) | Carpeta de instalación que se debe actualizar. |
| `--cle-editeur` | archivo | clave compilada | Igual que para `verifier`: solo para desarrollo. |

Procedimiento:

1. Detenga el núcleo y la aplicación: `hirzla stop` y, después, salga de Hirzla.
2. Verifique el paquete con `hirzla mise-a-jour verifier`.
3. Aplíquelo con derechos de escritura sobre la carpeta de instalación.
4. Reinicie la aplicación y desbloquee la bóveda.

```sh
hirzla stop
hirzla mise-a-jour verifier hirzla-2.3.0-linux-x86_64.hirzla-maj
sudo hirzla mise-a-jour appliquer hirzla-2.3.0-linux-x86_64.hirzla-maj
```

Respuesta: «Mise à jour X installée dans D. Redémarrez le noyau et l'application.»
(*actualización X instalada en D; reinicie el núcleo y la aplicación*)

!!! warning "Limitación"
    - En macOS, se rechaza la instalación en `Hirzla.app` (la firma de código de la aplicación
      cubre sus ejecutables): instale el `.pkg` de la nueva versión.
    - Para los paquetes `.deb` y `.rpm`, es preferible usar el gestor de paquetes: sobrescribir
      archivos controlados por `dpkg` o `rpm` lo desincroniza.
    - En Windows, `C:\Program Files\Hirzla\` requiere derechos de administrador.

El nombre `.hirzla-maj` es solo una convención: la CLI juzga el paquete por su contenido y su
firma, no por su extensión.
