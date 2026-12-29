---
title: Primeros pasos con Hirzla
description: "Cree su bóveda de contraseñas Hirzla en dos pasos, traiga sus contraseñas, cree el kit de recuperación y conozca la ventana."
---

# Primeros pasos

En el primer inicio, Hirzla crea su bóveda en dos pasos: elegir la contraseña maestra y traer sus
contraseñas. Obtiene una bóveda local en modo Self, cifrada en su equipo, que funciona sin servidor
y sin conexión. Esta página describe la aplicación de escritorio en la versión 2.6.0.

Primero hay que [instalar](../installer/index.md) Hirzla. Al iniciarse, la aplicación muestra
«Conectando con el núcleo…» mientras arranca el núcleo, el único proceso que tiene las claves. Si
el núcleo no responde, una pantalla ofrece **Reintentar**.

## Empezar { #commencer }

La pantalla «Una sola contraseña que recordar» ofrece dos botones:

- **Crear mi bóveda** para una bóveda nueva;
- **Ya tengo una bóveda** si sus secretos ya están en Hirzla en otro dispositivo. Elija de dónde
  vienen: «Está conectada a un servidor Hirzla» (consulte [Unirse a un
  servidor](../equipe/index.md)) o «Tengo el archivo de exportación de un casillero» (consulte
  [Exportar un casillero](exporter-un-casier.md)). Después crea la bóveda de este equipo y trae a
  ella sus secretos.

![Pantalla «Una sola contraseña que recordar» con los botones Crear mi bóveda y Ya tengo una bóveda](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Pantalla «Una sola contraseña que recordar» con los botones Crear mi bóveda y Ya tengo una bóveda](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Paso 1: Elegir la contraseña maestra { #etape-1-choisir-le-mot-de-passe-maitre }

1. Escriba su contraseña maestra en «Contraseña maestra». Hirzla indica cuántos caracteres faltan
   y, a partir de 12, «Longitud suficiente».
2. Escríbala de nuevo en «Confirmación»: aparece «Las dos entradas coinciden».
3. Haga clic en **Crear la bóveda**. La creación calibra el cifrado en este equipo y tarda unos
   segundos.

![Paso 1 de 2: pantalla «Elija su contraseña maestra»](/assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Paso 1 de 2: pantalla «Elija su contraseña maestra»](/assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

!!! warning "La contraseña maestra no se puede recuperar"
    No se guarda en ningún sitio y nadie puede restablecerla, ni siquiera el editor. Sin ella, solo
    un kit de recuperación vuelve a desbloquear la bóveda. Una frase de varias palabras es más
    fácil de recordar y más difícil de adivinar: consulte [Elegir una contraseña
    maestra](../guides/mot-de-passe-maitre.md).

## Paso 2: Traer sus contraseñas { #etape-2-reprendre-vos-mots-de-passe }

La bóveda está creada y desbloqueada. La pantalla «Traiga sus contraseñas» le pregunta de dónde
vienen sus contraseñas: Chrome, Firefox, Bitwarden, KeePass o KeePassXC, u otro archivo CSV. El
archivo se lee en este equipo, no se envía nada. Consulte [Importar](importer.md).

Para hacerlo más tarde, haga clic en **Empezar con una bóveda vacía**.

![Paso 2 de 2: pantalla «Traiga sus contraseñas» con la lista de procedencias](/assets/captures/parcours-reprendre-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Paso 2 de 2: pantalla «Traiga sus contraseñas» con la lista de procedencias](/assets/captures/parcours-reprendre-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Crear el kit de recuperación { #creer-le-kit-de-recouvrement }

Mientras no se haya creado, **Kit de recuperación** permanece en la barra lateral. Si olvida su
contraseña maestra, solo este kit vuelve a abrir su bóveda.

1. Abra **Kit de recuperación** y haga clic en **Crear el kit**.
2. Elija la carpeta donde escribir los fragmentos. Hirzla escribe en ella tres archivos
   `.hirzla-part`; dos bastan para volver a abrir la bóveda.
3. Entregue cada fragmento a una persona de confianza distinta y borre después los archivos de la
   carpeta. Un solo fragmento no revela nada.
4. Haga clic en **Hecho**.

El enlace **Elegir otro número de fragmentos** permite crear más o menos. Consulte [Kit de
recuperación y contraseña maestra](recouvrement.md).

![Página del kit de recuperación antes de crearlo](/assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Página del kit de recuperación antes de crearlo](/assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }
![Kit creado: 2 fragmentos de 3 vuelven a abrir la bóveda, con la lista de los tres archivos](/assets/captures/parcours-kit-cree-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Kit creado: 2 fragmentos de 3 vuelven a abrir la bóveda, con la lista de los tres archivos](/assets/captures/parcours-kit-cree-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## La ventana de Hirzla { #la-fenetre-de-hirzla }

La bóveda se abre en **Todos los secretos**, con el cursor en la búsqueda: escriba unas letras y
pulse ++enter++ para copiar la contraseña.

![Bóveda desbloqueada: barra lateral, lista de todos los secretos y ficha del secreto elegido](/assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Bóveda desbloqueada: barra lateral, lista de todos los secretos y ficha del secreto elegido](/assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

La ventana tiene cuatro partes:

- **a la izquierda**, la barra lateral: **Todos los secretos**, **Favoritos**, sus casilleros y sus
  carpetas, y después **Generador**, **Papelera** y **Ajustes**. Abajo, el nombre y el estado de la
  bóveda, y **Bloquear**;
- **arriba**: la búsqueda «Buscar en todos los secretos» y el botón **Añadir**;
- **en el centro**: la lista del lugar elegido;
- **a la derecha**: la ficha del secreto elegido, con un único botón principal.

### Lista de primeros pasos { #bien-demarrer }

**Primeros pasos**, en la barra lateral, enumera lo que queda por hacer:

| Paso | Acción | Cuándo aparece |
| --- | --- | --- |
| Apertura rápida | **Configurar** | Si este equipo admite Windows Hello, Touch ID o una llave FIDO2 |
| Sus primeros secretos | **Importar** | Si la bóveda está vacía |
| Su organización | **Unirse** | Si la bóveda no está conectada a ningún servidor |

Un paso hecho desaparece de la lista. **Ocultar «Primeros pasos»** quita el apartado; esta elección
se guarda en este equipo.

## Su primera entrada { #votre-premiere-entree }

1. Haga clic en **Añadir › Contraseña** (o pulse ++ctrl+n++).
2. Indique un **Título** y el **Usuario**. Hirzla ya ha generado una contraseña; escriba la suya si
   la cuenta existe.
3. En «Direcciones web (una por línea)», indique la dirección del sitio: la extensión de navegador
   solo ofrecerá este usuario en ese sitio exacto.
4. Haga clic en **Guardar**.

El botón **Copiar la contraseña** de la ficha la copia; el portapapeles se borra tras 30 segundos
de forma predeterminada. Más detalles en [Gestionar sus secretos](secrets.md).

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
