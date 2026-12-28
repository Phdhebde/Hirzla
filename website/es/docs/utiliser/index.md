---
title: Primeros pasos con Hirzla
description: "Cree su bóveda de contraseñas Hirzla en cuatro pasos: contraseña maestra, kit de recuperación, pantalla de inicio y primera entrada."
---

# Primeros pasos

!!! info "Desde la versión 2.6.0"

    La aplicación de escritorio tiene una nueva presentación: una barra lateral muestra los
    casilleros, sus carpetas, la papelera y los ajustes, y la ficha tiene un único botón principal.
    Las capturas y parte de los textos y atajos de esta página muestran todavía la anterior.

En el primer inicio, Hirzla le guía en cuatro pasos: bienvenida, contraseña maestra, kit de
recuperación y primeros secretos. Obtiene una bóveda local en modo Self, cifrada en su equipo, que
funciona sin servidor y sin conexión. Este recorrido corresponde a la versión 2.3.0.

Primero hay que [instalar](../installer/index.md) Hirzla. Al iniciarse, la aplicación muestra
«Conectando con el núcleo…» mientras arranca el núcleo, el único proceso
que tiene las claves. Si el núcleo no responde, la pantalla «El núcleo no responde» ofrece **Reintentar**.

## Paso 1: Bienvenida { #etape-1-bienvenue }

La pantalla «Le damos la bienvenida a Hirzla» recuerda los tres principios de la
bóveda: cifrada en este equipo, una sola clave (su contraseña maestra), y nada sale de este equipo
mientras no se configure ningún servidor.

Haga clic en **Crear mi bóveda**.

![Pantalla «Le damos la bienvenida a Hirzla» con el botón Créer mon coffre](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Pantalla «Le damos la bienvenida a Hirzla» con el botón Créer mon coffre](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Paso 2: Elegir la contraseña maestra { #etape-2-choisir-le-mot-de-passe-maitre }

1. Escriba su contraseña maestra en «Contraseña maestra» y de nuevo en
   «Confirmación».
2. Los dos criterios se marcan a medida que escribe: «Al menos 12 caracteres» y «Las dos entradas coinciden».
3. Haga clic en **Crear la bóveda**. El botón muestra «Creando la bóveda…»
   (*Creando la bóveda…*): la creación calibra el cifrado en este equipo; cuente unos segundos.

El enlace **Volver** lleva a la pantalla anterior.

![Pantalla «Elija su contraseña maestra» con sus dos criterios](/assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Pantalla «Elija su contraseña maestra» con sus dos criterios](/assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

!!! warning "La contraseña maestra no se puede recuperar"
    No se almacena en ninguna parte y nadie puede restablecerla, ni siquiera el editor. Sin ella,
    solo un kit de recuperación vuelve a desbloquear la bóveda. Una frase de varias palabras es
    más fácil de recordar y más difícil de adivinar: consulte
    [Elegir una contraseña maestra](../guides/mot-de-passe-maitre.md).

## Paso 3: Crear el kit de recuperación { #etape-3-creer-le-kit-de-recouvrement }

La bóveda está creada y desbloqueada («Bóveda creada. Está desbloqueada.»). La pantalla «Prevea el olvido de la contraseña maestra» le ofrece de inmediato un kit de recuperación.

1. Haga clic en **Crear el kit de recuperación…**.
2. Elija la carpeta donde escribir los fragmentos.
3. Hirzla escribe tres archivos `.hirzla-part` y muestra «Kit … creado: 2 fragmentos de 3 vuelven a abrir la bóveda.», con la lista de
   archivos.
4. Haga clic en **Continuar**.

En este paso, el kit tiene siempre 3 fragmentos, de los que bastan 2. Entregue cada fragmento a una
persona de confianza distinta (memoria USB, caja fuerte de papel…) y luego bórrelos de la carpeta:
un fragmento por sí solo no revela nada.

El enlace **Más tarde, desde los ajustes** omite el paso.
Podrá crear el kit, o elegir su número de fragmentos, en **Ajustes › Seguridad › Kit de recuperación**: consulte
[Kit de recuperación y contraseña maestra](recouvrement.md).

![Pantalla «Prevea el olvido de la contraseña maestra» antes de crear el kit](/assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Pantalla «Prevea el olvido de la contraseña maestra» antes de crear el kit](/assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Kit creado: 2 fragmentos de 3 vuelven a desbloquear la bóveda, con la lista de los tres archivos](/assets/captures/parcours-kit-cree-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Kit creado: 2 fragmentos de 3 vuelven a desbloquear la bóveda, con la lista de los tres archivos](/assets/captures/parcours-kit-cree-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Paso 4: Añadir sus primeros secretos { #etape-4-ajouter-vos-premiers-secrets }

La pantalla «Su bóveda está lista» ofrece tres opciones:

| Opción | Efecto |
| --- | --- |
| **Importar** | Abre **Ajustes › Datos › Importar**: Bitwarden, Chrome, Firefox, KeePass… Consulte [Importar](importer.md). |
| **Crear un primer secreto** | Abre el formulario «Nuevo secreto». Consulte [Gestionar sus secretos](secrets.md). |
| **Abrir mi bóveda** | Muestra la pantalla de inicio de la bóveda. |

![Pantalla «Su bóveda está lista» con Importer, Créer un premier secret y Ouvrir mon coffre](/assets/captures/parcours-pret-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Pantalla «Su bóveda está lista» con Importer, Créer un premier secret y Ouvrir mon coffre](/assets/captures/parcours-pret-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## La pantalla de inicio de la bóveda { #laccueil-du-coffre }

La bóveda se abre en **Inicio**: «Buenos días», o «Buenas tardes» después de las 18:00, y luego el número de secretos, de casilleros y de favoritos.

El bloque **Primeros pasos** cuenta sus progresos («2 sur 4», *2 de 4*) en cuatro
tarjetas como máximo:

| Tarjeta | Acción | Cuándo aparece |
| --- | --- | --- |
| Kit de recuperación | **Crear el kit** | Siempre |
| Apertura rápida | **Configurar** | Si Windows Hello, Touch ID o una llave FIDO2 son posibles en este equipo |
| Sus primeros secretos | **Importar** | Siempre |
| Su organización | **Unirse** | Siempre |

Una tarjeta completada muestra «Hecho». El enlace **Ocultar** retira el
bloque; esta elección se guarda en este equipo. Después vienen los bloques **Favoritos**, con el enlace **Ver todo**, y **Casilleros**. Si la
bóveda está vacía, la pantalla de inicio muestra «Su bóveda está vacía»,
con **Nuevo secreto** e **Importer…**.

![Pantalla de inicio de la bóveda desbloqueada: Bonjour, bloque Bien démarrer y favoritos](/assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Pantalla de inicio de la bóveda desbloqueada: Bonjour, bloque Bien démarrer y favoritos](/assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La ventana se compone de tres partes:

- **arriba**: la búsqueda «Filtrer la liste» (*Filtrar la lista*; tecla **Ctrl K** para la
  paleta), el botón **Nuevo secreto**, el estado de la bóveda y **Bloquear**;
- **a la izquierda**: «Coffre» (*Bóveda*: **Inicio**, **Todos los secretos**, **Favoritos**, **Papelera**), «Casilleros» con sus carpetas y «Outils»
  (*Herramientas*: **Generador**, **Servidor**, **Ajustes**
  (*Ajustes*));
- **en el centro**: la vista elegida, por ejemplo la lista de secretos y la ficha del secreto
  seleccionado.

## Su primera entrada { #votre-premiere-entree }

1. Haga clic en **Nuevo secreto** (o ++ctrl+n++).
2. Mantenga el tipo **Contraseña** e indique un **Título**, el
   **Usuario** y el **Contraseña** (o haga clic en **Generar**, *Generar*).
3. En «Direcciones web (una por línea)», indique la dirección del
   sitio: la extensión de navegador solo ofrecerá este usuario en ese sitio exacto.
4. Haga clic en **Guardar**.

El secreto aparece en **Todos los secretos**. Su ficha ofrece **Copiar la contraseña** y **Copiar el usuario**; el portapapeles se borra a los
30 segundos de forma predeterminada. Más detalles en [Gestionar sus secretos](secrets.md).

## Ajustar el bloqueo { #regler-le-verrouillage }

La bóveda se bloquea sola tras 5 minutos de inactividad, al suspender el equipo y al bloquear su
sesión. El botón **Bloquear** (o ++ctrl+l++) la bloquea en cualquier momento. Para cambiar
estos valores, o para desbloquear la bóveda con Windows Hello, Touch ID o una llave FIDO2:
consulte [Bloquear y desbloquear](deverrouillage.md).

## ¿Dónde está la bóveda? { #ou-est-le-coffre }

La bóveda es un archivo cifrado:

| Sistema | Ubicación de la primera bóveda |
| --- | --- |
| Windows | `%APPDATA%\Hirzla\coffre.hirzla` |
| macOS | `~/Library/Application Support/Hirzla/coffre.hirzla` |
| Linux | `~/.local/share/hirzla/coffre.hirzla` (o `$XDG_DATA_HOME/hirzla/`) |

Haga copias de seguridad como de cualquier archivo: sin la contraseña maestra o el kit de
recuperación, es inutilizable. Para tener varias bóvedas en un mismo equipo, consulte
[Varias bóvedas](plusieurs-coffres.md).

## Siguientes pasos { #ensuite }

- [Instalar la extensión de navegador](../installer/extension.md) y luego
  [rellenar y guardar en el navegador](navigateur.md)
- [Importar desde otro gestor](importer.md)
- [Unirse al servidor de su organización](../equipe/index.md)
- [Usar la línea de comandos](../cli/index.md)
