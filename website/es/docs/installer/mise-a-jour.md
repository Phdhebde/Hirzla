---
title: Actualizar Hirzla
description: "Actualice el gestor de contraseñas Hirzla sin Internet: nuevo instalador, brew upgrade, servidor y luego equipos, paquete firmado sin conexión."
---

# Actualizar Hirzla

Por defecto, Hirzla no busca actualizaciones en línea ni le avisa de una nueva versión. Para
actualizar un equipo, instale el archivo de la nueva versión sobre la anterior, o ejecute
`brew upgrade` en macOS. En Windows y macOS, también puede activar la
[actualización desde la aplicación](#mise-a-jour-depuis-une-source-configuree). Su bóveda se
conserva.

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

Si, justo después de una actualización, la aplicación o `hirzla` muestra «Acceso denegado: este programa no está autorizado a comunicarse con el núcleo», es que el núcleo de la versión anterior sigue en
ejecución. Cierre su sesión o reinicie el equipo.

!!! warning "Limitación"
    Los instaladores (MSI, `.pkg`, deb, rpm) no impiden instalar una versión más antigua. El
    núcleo solo comprueba que los ejecutables son los de su propia versión.

!!! danger "2.6.0: actualice todos sus dispositivos"
    El formato de la bóveda pasa a la **versión 7** al añadir el primer usuario adicional a un
    secreto o al crear el primer perfil. Este cambio **no tiene vuelta atrás**: una versión 2.5.0 o
    anterior ya no abre esa bóveda. En un casillero sincronizado, deja de recibir los cambios de
    esos secretos, contraseña incluida. Sin ninguno de los dos, nada cambia.

    Haga una copia de seguridad y actualice los equipos, el teléfono y la extensión antes de
    utilizarlos.

!!! danger "2.5.0: actualice todos los equipos de un casillero compartido"
    El formato de la bóveda pasa a la **versión 6** con el primer archivo adjunto importado, y a la
    versión 5 con la primera aplicación guardada para un secreto (aplicación Android, fuera de los
    archivos publicados). Este cambio **no tiene vuelta atrás**: una versión 2.3.0 o anterior ya no
    abre esa bóveda. Una bóveda sin ninguno de los dos conserva su versión.

    En un casillero compartido, un equipo más antiguo no ve las modificaciones de un secreto que
    lleva un archivo adjunto o una aplicación de ese tipo. Actualice todos los equipos antes de
    importar en él archivos adjuntos.

## Modo Servidor: ¿en qué orden? { #mode-serveur-dans-quel-ordre }

1. **Primero el servidor**, cuando las notas de versión lo indiquen. Fue el caso de la 2.1.0
   (sin un servidor actualizado, un dispositivo revocado no borra nada) y de la 2.2.0 (límites
   de recursos del servidor). Para la 2.3.0, haga una copia de seguridad del directorio de datos
   del servidor antes de actualizarlo: puede pasar a la versión 6, sin vuelta atrás. Actualice
   `hirzla-audit-verify` al mismo tiempo que `hirzlad`.
   Consulte [Actualizar el servidor](../administrer/mise-a-jour.md).
2. **Después los equipos**, cada uno a su ritmo. Antes de establecer la regla 11 (clave
   `source_maj`) en una política de la organización, actualice todos los equipos: un equipo
   2.2.0 o anterior se niega a abrir una bóveda cuya política contiene esa regla.

El protocolo de sincronización sigue en la versión 1 de la 1.0.0 a la 2.3.0 (la 2.3.0 solo le
añade elementos compatibles): un equipo y un servidor de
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

En **Ajustes › General › Actualización**, marque **Buscar nuevas versiones**. La dirección
propuesta es la de las versiones publicadas en GitHub. Puede sustituirla por un espejo de su
organización: una dirección `https://` que termine en `/`.

- Mientras la casilla esté desmarcada, Hirzla no contacta con ningún servidor.
- Marcada, Hirzla lee el **aviso de versión** del origen al iniciarse y después una vez al
  día. No envía ni identificador de equipo ni identificador de bóveda.
- El aviso está firmado con la clave del editor de Hirzla, con una firma híbrida clásica y
  poscuántica. Un aviso sin firmar, modificado, caducado o más antiguo que uno ya recibido se
  ignora.
- Cuando existe una versión más reciente, **Ajustes** lo indica. **Instalar Hirzla … y
  reiniciar** descarga el instalador, compara su tamaño y su huella con el aviso firmado,
  bloquea sus bóvedas y ejecuta el instalador del sistema: `msiexec` en Windows (con la
  solicitud de administrador habitual), Installer en macOS.
- En Linux, la aplicación indica la versión: instálela con su gestor de paquetes.

Un origen que deja de responder durante 30 días, o cuyo aviso ha caducado, se señala como
«mudo»: compruébelo, puede haber sido cortado o desviado.

### Para un administrador { #pour-un-administrateur }

El origen puede imponerse o prohibirse, por encima del ajuste del usuario:

- **mediante la política de la organización**, en modo Servidor: clave `source_maj` del
  archivo de `hirzla organisation proposer` (`aucune` o una dirección). Actualice primero
  todos los equipos: una versión anterior no sabe leer esta regla y se niega a abrir la
  bóveda;
- **mediante el archivo `mise-a-jour.conf`** del equipo, una sola línea
  `source = <dirección>` o `source = aucune`:

    | Sistema | Ubicación |
    | --- | --- |
    | Windows | carpeta de instalación de Hirzla (Program Files) |
    | macOS | `/Library/Application Support/Hirzla/` (archivo de root) |
    | Linux | `/etc/hirzla/` (archivo de root) |

    Un archivo mal formado equivale a `aucune`.
