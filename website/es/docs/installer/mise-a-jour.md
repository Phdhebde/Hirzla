---
title: Actualizar Hirzla
description: "Actualice el gestor de contraseñas Hirzla sin Internet: nuevo instalador, brew upgrade, servidor y luego equipos, paquete firmado sin conexión."
---

# Actualizar Hirzla

Hirzla nunca busca actualizaciones en línea ni le avisa de una nueva versión. Para actualizar un
equipo, instale el archivo de la nueva versión sobre la anterior, o ejecute `brew upgrade` en
macOS. Su bóveda se conserva.

Las nuevas versiones se anuncian en la
[página de versiones](https://github.com/Phdhebde/Hirzla/releases) del repositorio. Lea sus
notas: indican si hay que actualizar primero el servidor.

## Actualizar un equipo { #mettre-a-jour-un-poste }

1. Descargue el archivo de la nueva versión y verifíquelo
   ([Descargar](index.md#verifier-le-fichier-telecharge)).
2. Bloquee la bóveda y salga de Hirzla (menú del área de notificación › **Quitter**, *Salir*).
3. Instale la nueva versión:

    | Sistema | Comando o acción |
    | --- | --- |
    | Windows | Haga doble clic en el nuevo MSI (la misma advertencia de SmartScreen que en la instalación) |
    | macOS, paquete | Abra el nuevo `.pkg` (el mismo procedimiento de Gatekeeper que en la instalación) |
    | macOS, Homebrew | `brew upgrade --cask hirzla` |
    | Debian, Ubuntu | `sudo apt install ./Hirzla_<version>_amd64.deb` |
    | Fedora y distribuciones rpm | `sudo dnf install ./Hirzla-<version>-1.x86_64.rpm` |
    | Archivo de la línea de comandos | Sustituya los cuatro archivos a la vez, en la misma carpeta |

4. Vuelva a iniciar Hirzla.

En macOS, el propio paquete detiene el núcleo, la aplicación y el host nativo de la versión
anterior antes de sustituirlos (desde la 1.1.2).

### Todos los ejecutables de un equipo van juntos { #tous-les-executables-dun-poste-vont-ensemble }

La aplicación, la línea de comandos, el host nativo y el núcleo de un mismo equipo deben ser de
la **misma versión**: se entregan en el mismo instalador, y el núcleo solo acepta los
ejecutables de su manifiesto. Actualice también la extensión de navegador con el zip de la misma
versión ([Extensión](extension.md#mettre-a-jour-lextension)).

Si, justo después de una actualización, la aplicación o `hirzla` muestra «Accès refusé : cette
application n'est pas autorisée à parler au noyau» (*Acceso denegado: esta aplicación no está
autorizada a comunicarse con el núcleo*), es que el núcleo de la versión anterior sigue en
ejecución. Cierre su sesión o reinicie el equipo.

!!! warning "Limitación"
    Los instaladores (MSI, `.pkg`, deb, rpm) no impiden instalar una versión más antigua. El
    núcleo solo comprueba que los ejecutables son los de su propia versión.

## Modo Servidor: ¿en qué orden? { #mode-serveur-dans-quel-ordre }

1. **Primero el servidor**, cuando las notas de versión lo indiquen. Fue el caso de la 2.1.0
   (sin un servidor actualizado, un dispositivo revocado no borra nada) y de la 2.2.0 (límites
   de recursos del servidor). Actualice `hirzla-audit-verify` al mismo tiempo que `hirzlad`.
   Consulte [Actualizar el servidor](../administrer/mise-a-jour.md).
2. **Después los equipos**, cada uno a su ritmo.

El protocolo de sincronización no ha cambiado de la 1.0.0 a la 2.2.0: un equipo y un servidor de
versiones distintas siguen sincronizándose. En un casillero compartido que utiliza carpetas,
todos los equipos deben tener al menos la 1.1.0.

## Actualización sin conexión mediante paquete firmado { #mise-a-jour-hors-ligne-par-paquet-signe }

La línea de comandos puede aplicar un paquete de actualización sin conexión (`.hirzla-maj`),
firmado con la clave del editor de Hirzla y transportado, por ejemplo, en una memoria USB
(ADR 0043).

!!! warning "Limitación"
    Hasta la fecha no se ha publicado ningún paquete `.hirzla-maj`: ninguna versión publicada
    lo incluye. Utilice los instaladores indicados más arriba.

Como referencia, cuando se le entregue un paquete de este tipo:

1. Detenga la aplicación y el núcleo: `hirzla stop`.
2. Verifique el paquete:

    ```sh
    hirzla mise-a-jour verifier FICHIER.hirzla-maj
    ```

3. Aplíquelo, con derechos de escritura sobre la carpeta de instalación (`sudo` en Linux,
   terminal de administrador en Windows):

    ```sh
    sudo hirzla mise-a-jour appliquer FICHIER.hirzla-maj
    ```

Un paquete alterado, firmado con otra clave, de otro sistema, o de una versión igual o anterior a
la instalada se rechaza, y no se modifica nada. No existe ninguna opción para forzar una vuelta
atrás. En macOS, el paquete se rechaza dentro de `Hirzla.app`: utilice el `.pkg`. Con deb o rpm,
es preferible el nuevo paquete, para que el gestor de paquetes siga al día. Detalles:
[Actualización sin conexión](../cli/mise-a-jour.md).

## Actualización desde un origen configurado { #mise-a-jour-depuis-une-source-configuree }

!!! warning "Aún no disponible"
    Especificada (ADR 0094), pero todavía no programada en la rama de desarrollo. Está previsto
    que una organización pueda designar un origen de actualización, desactivado por defecto;
    nada de esto existe en la versión 2.2.0.
