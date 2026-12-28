---
title: Casilleros y carpetas
description: "Organice sus contraseñas en Hirzla: el casillero, unidad de cifrado y de uso compartido, y las carpetas, un árbol para clasificar los secretos."
---

# Casilleros y carpetas

Hirzla organiza los secretos en dos niveles. El **casillero** es la unidad de cifrado y de uso
compartido: tiene su propia clave y, en modo Servidor, sus miembros y sus roles. La **carpeta** es
solo una forma de ordenar dentro de un casillero: no tiene clave ni permisos. Las carpetas existen
desde la versión 1.1.0.

| | Casillero | Carpeta |
| --- | --- | --- |
| Clave de cifrado | Una por casillero | Ninguna (la del casillero) |
| Permisos, miembros | Sí, en modo Servidor | No |
| Anidamiento | No | Hasta 32 niveles |
| Nombre sellado | Sí | Sí, como el resto del casillero |

## Los casilleros de su bóveda { #les-casiers-de-votre-coffre }

La sección «Casilleros» del panel izquierdo enumera los casilleros de la bóveda:

- el **casillero personal**, creado junto con la bóveda. Las importaciones CSV y KeePass van a él;
- un **casillero importado** mediante exportación cifrada: cada importación de una exportación de
  casillero crea un casillero nuevo (consulte [Exportar un casillero](exporter-un-casier.md));
- en modo Servidor, los **casilleros compartidos** de los que usted es miembro.

Al hacer clic en un casillero se muestran los secretos guardados **en su raíz**; los de las
carpetas se muestran al abrir la carpeta. **Todos los secretos** lo muestra
todo, sea cual sea su ubicación.

### Casilleros compartidos { #casiers-partages }

En modo Servidor, **Nuevo casillero compartido…**, debajo de la lista
de casilleros, crea un casillero que puede abrir a otros miembros. La cabecera de un casillero
compartido recuerda su rol («Casillero compartido · su rol: …»)
y ofrece **Miembros y roles**. Consulte
[Casilleros compartidos y roles](../equipe/casiers-partages.md).

!!! warning "Limitación"
    La aplicación no crea casilleros no compartidos ni cambia el nombre de un casillero. Un secreto
    no pasa de un casillero a otro: hay que volver a crearlo en el casillero deseado.

## Crear y gestionar carpetas { #creer-et-gerer-des-dossiers }

![Carpeta «Finances» abierta, con los botones Nouveau dossier, Renommer, Déplacer… y Supprimer…](/assets/captures/dossier-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Carpeta «Finances» abierta, con los botones Nouveau dossier, Renommer, Déplacer… y Supprimer…](/assets/captures/dossier-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Elija un casillero o una carpeta en el panel izquierdo. Encima de la lista aparecen la ruta (por
ejemplo, «Personnel / Finances») y cuatro botones.

### Crear una carpeta { #creer-un-dossier }

1. Elija el casillero (para una carpeta en la raíz) o la carpeta principal.
2. Haga clic en **Nueva carpeta**.
3. Escriba el «Nombre de la carpeta», de 255 bytes como máximo, y haga clic en
   **Crear la carpeta**.

La carpeta aparece debajo de su carpeta principal, en el panel izquierdo; los botones **Expandir** y **Contraer** abren o cierran el árbol. Dos carpetas del mismo nivel
pueden tener el mismo nombre.

### Cambiar el nombre de una carpeta { #renommer-un-dossier }

Elija la carpeta, haga clic en **Cambiar nombre**, escriba el nuevo nombre y, luego,
**Cambiar nombre**.

### Mover una carpeta { #deplacer-un-dossier }

1. Elija la carpeta y, luego, **Mover…**.
2. En «Destino», elija otra carpeta del mismo casillero o **Raíz del casillero**
   (*Raíz del casillero*).
3. Haga clic en **Mover**.

La carpeta se mueve con sus subcarpetas y sus secretos. No puede colocarse dentro de sí misma ni
dentro de una de sus descendientes, ni en otro casillero.

![Cuadro de diálogo «Déplacer “ Finances ”» con el destino Racine du casier](/assets/captures/deplacer-un-dossier-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Cuadro de diálogo «Déplacer “ Finances ”» con el destino Racine du casier](/assets/captures/deplacer-un-dossier-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Eliminar una carpeta { #supprimer-un-dossier }

Elija la carpeta y, luego, **Eliminar…**. La confirmación «¿Eliminar la carpeta?» indica las subcarpetas que se eliminarán con ella y si habrá secretos que
vayan a la papelera. Tras confirmar, la aplicación anuncia, por ejemplo, «Carpeta eliminada; 3 secretos movidos a la papelera.»

Los secretos no se borran: están en la **Papelera**, desde donde puede restaurarlos.
Un secreto restaurado cuya carpeta ya no existe aparece en la carpeta principal más cercana o en
la raíz.

## Guardar un secreto en una carpeta { #ranger-un-secret }

- **Al crearlo**: un secreto creado mientras se muestra una carpeta se guarda en ella.
- **Después**: en la ficha, menú **⋯** › **Mover…**, elija el destino y, luego, **Mover**.
  «El secreto permanece en su casillero: solo cambia su ubicación.» Este menú solo aparece si el casillero tiene al menos
  una carpeta.

## Carpetas en modo Servidor { #dossiers-en-mode-serveur }

Las carpetas de un casillero compartido se sincronizan con él. Crear, renombrar, mover o eliminar
una carpeta requiere el permiso de escritura en el casillero (rol Editor o superior). Si dos
miembros mueven carpetas al mismo tiempo y forman un bucle (A dentro de B, B dentro de A), cada
equipo vuelve a colgar de la raíz la última carpeta movida: no se pierde nada y puede volver a
colocarla.

Un casillero admite como máximo 2048 carpetas, incluidas las eliminadas.

## Mover un secreto a otro casillero { #deplacer-vers-un-autre-casier }

Desde 2.6.0. En Android, abra el secreto y pulse **Mover…**: los demás casilleros y sus carpetas
figuran debajo de los del casillero actual. En la línea de comandos: `hirzla mv NOM --casier CASIER`.

- **Debe poder escribir** en ambos casilleros (rol Editor o superior en un casillero compartido).
- **Se avisa de que se comparte.** Antes de aceptar, ve a los miembros que podrán leer el secreto.
- **El original va a la papelera** de su casillero, con su historial. Los miembros que ya lo leyeron
  lo siguen conociendo: al sacar un secreto de un casillero compartido, cámbielo después en el sitio.
- **Un archivo adjunto** no puede entrar en un casillero compartido ni salir de él: el secreto se
  queda en su sitio.
- **Su organización** puede prohibir sacar un secreto de un casillero compartido (regla de exportación).
- Hacia un casillero compartido, el servidor debe ser accesible. Si la copia no se confirma, el
  original se queda en su sitio.

## En la línea de comandos { #en-ligne-de-commande }

```sh
hirzla dossier liste                          # árbol del casillero personal
hirzla dossier creer "Finances/Comptes"       # crea también las carpetas principales que falten
hirzla dossier renommer Finances Banque
hirzla dossier deplacer "Banque/Comptes" /    # / designa la raíz
hirzla dossier supprimer Banque               # pide «oui»; --oui fuera de un terminal
hirzla mv "Impots.gouv.fr" Banque             # guarda un secreto en una carpeta
hirzla mv "Impots.gouv.fr" --casier Famille
```

La opción `--casier CASIER` apunta a un casillero distinto del casillero personal. Consulte
[Secretos, TOTP, conexiones, generador](../cli/secrets.md). El diseño de las carpetas se describe
en el [ADR 0076](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0076-dossiers-dans-les-casiers.md)
(en francés).
