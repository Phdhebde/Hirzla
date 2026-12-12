---
title: Varias bóvedas en un equipo
description: "Tenga hasta 16 bóvedas de contraseñas Hirzla en un equipo: una pestaña por bóveda en la aplicación, creación y gestión en la línea de comandos."
---

# Varias bóvedas en un equipo

Un equipo puede tener hasta **16 bóvedas** de Hirzla, cada una con su archivo, su contraseña
maestra, sus métodos de desbloqueo y su propio núcleo. Una bóveda funciona sola (modo Self) o
conectada a **un** servidor: varias bóvedas permiten, por tanto, separar una bóveda personal de una
bóveda por organización o por cliente. Disponible desde la versión 2.1.0 (ADR 0085; anunciado en
las notas de la 2.0.0, que no se publicó).

La aplicación muestra y desbloquea las bóvedas registradas. Registrarlas, cambiarles el nombre o
retirarlas de la lista se hace en la línea de comandos.

## Qué hace la aplicación { #ce-que-fait-lapplication }

En cuanto hay dos bóvedas registradas, aparece una barra de pestañas **Coffres** (*Bóvedas*) en la
parte superior de la ventana, con una pestaña por bóveda, nombrada por su alias. Una forma indica
el estado de cada bóveda: desbloqueada, bloqueada, por crear, no disponible.

![Barra de pestañas de tres bóvedas encima de la aplicación](/assets/captures/plusieurs-coffres-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Barra de pestañas de tres bóvedas encima de la aplicación](/assets/captures/plusieurs-coffres-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

| Acción | En la aplicación |
| --- | --- |
| Pasar de una bóveda a otra | Haga clic en su pestaña. Cambiar de pestaña no desbloquea ni bloquea nada: la vista se borra y luego se muestra el estado de la bóveda elegida. |
| Desbloquear o bloquear una bóveda | En su pestaña, como una bóveda única: cada bóveda tiene su contraseña y su plazo de bloqueo. |
| Crear el archivo de una bóveda registrada «por crear» | Su pestaña muestra el recorrido de creación. |
| Buscar en todas las bóvedas desbloqueadas | ++ctrl+k++: la paleta agrupa los resultados de las demás bóvedas desbloqueadas bajo «Coffre « alias »» (*Bóveda «alias»*). Elegir un resultado cambia a la pestaña de esa bóveda. |
| Bloquear todo | Menú del área de notificación › **Tout verrouiller** (*Bloquear todo*). El menú también enumera cada bóveda y su estado. |
| Eliminar la bóveda mostrada | **Réglages › Données › Supprimer ce coffre…** (*Configuración › Datos › Eliminar esta bóveda…*; desde la 2.2.0). Consulte [Eliminar una bóveda](supprimer-un-coffre.md). |

![Paleta Ctrl+K: resultados de la bóveda mostrada y de otra bóveda desbloqueada](/assets/captures/recherche-commune-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Paleta Ctrl+K: resultados de la bóveda mostrada y de otra bóveda desbloqueada](/assets/captures/recherche-commune-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La extensión de navegador consulta cada bóveda desbloqueada y marca cada usuario como «Coffre :
alias» (*Bóveda: alias*). Una bóveda bloqueada nunca se consulta. Consulte
[Rellenar y guardar en el navegador](navigateur.md).

## Qué pasa por la línea de comandos { #ce-qui-passe-par-la-ligne-de-commande }

Registrar una bóveda más, cambiarle el nombre, cambiar la bóveda predeterminada o retirarla de la
lista no se hace en la aplicación 2.2.0:

| Comando | Efecto |
| --- | --- |
| `hirzla coffres` | Enumera las bóvedas registradas, su estado, su modo (Self o Servidor) y su ruta. |
| `hirzla coffres creer ALIAS [FICHIER]` | Crea una bóveda nueva y la registra. Sin archivo, se coloca junto a la bóveda predeterminada. Permanece bloqueada. |
| `hirzla coffres ajouter ALIAS FICHIER` | Registra un archivo de bóveda existente (copiado de otro equipo, restaurado de una copia de seguridad). |
| `hirzla coffres rejoindre ALIAS LIEN` | Crea una bóveda conectada directamente al servidor del enlace de invitación, para una cuenta nueva. |
| `hirzla coffres enroler ALIAS LIEN` | Crea una bóveda como dispositivo nuevo de su cuenta en un servidor. Consulte [Sus dispositivos](../equipe/appareils.md). |
| `hirzla coffres renommer ALIAS NOUVEL_ALIAS` | Cambia el alias. |
| `hirzla coffres defaut ALIAS` | Elige la bóveda de los comandos ejecutados sin `--coffre`. |
| `hirzla coffres retirer ALIAS` | Detiene su núcleo y la retira de la lista. El archivo se conserva. |
| `hirzla coffres supprimer ALIAS` | Borra la bóveda de este equipo (desde la 2.2.0). |

Las opciones `--defaut` de `creer`, `ajouter`, `rejoindre` y `enroler` la convierten en la bóveda
predeterminada. Cualquier otro comando apunta a una bóveda con `--coffre ALIAS` o con la variable
`HIRZLA_COFFRE`:

```sh
hirzla coffres creer client-mairie
hirzla --coffre client-mairie unlock
hirzla --coffre client-mairie ls
```

La aplicación ve la nueva bóveda en cuanto se registra. Consulte
[Bóvedas, desbloqueo, recuperación](../cli/coffre.md) para el detalle de los comandos.

## Dónde están las bóvedas { #ou-sont-les-coffres }

El alias de cada bóveda se puede leer sin desbloquearla: elija un nombre que no revele nada
sensible.

| Sistema | Lista de bóvedas | Bóveda predeterminada |
| --- | --- | --- |
| Windows | `%APPDATA%\Hirzla\coffres` | `%APPDATA%\Hirzla\coffre.hirzla` |
| macOS | `~/Library/Application Support/Hirzla/coffres` | `~/Library/Application Support/Hirzla/coffre.hirzla` |
| Linux | `~/.config/hirzla/coffres` | `~/.local/share/hirzla/coffre.hirzla` |

## Limitaciones { #limites }

!!! warning "Limitación"
    - No se puede copiar ni mover un secreto de una bóveda a otra. Use una
      [exportación de casillero](exporter-un-casier.md), que crea un casillero nuevo en la bóveda
      de destino.
    - Una bóveda está conectada a un solo servidor. Para dos organizaciones, tenga dos bóvedas.
    - Registrar, cambiar el nombre, elegir la bóveda predeterminada y retirar de la lista: solo en
      la línea de comandos.
