---
title: Primeros pasos con Hirzla
description: "Cree su bóveda de contraseñas Hirzla en cuatro pasos: contraseña maestra, kit de recuperación, pantalla de inicio y primera entrada."
---

# Primeros pasos

En el primer inicio, Hirzla le guía en cuatro pasos: bienvenida, contraseña maestra, kit de
recuperación y primeros secretos. Obtiene una bóveda local en modo Self, cifrada en su equipo, que
funciona sin servidor y sin conexión. Este recorrido corresponde a la versión 2.2.0.

Primero hay que [instalar](../installer/index.md) Hirzla. Al iniciarse, la aplicación muestra
«Connexion au noyau…» (*Conectando con el núcleo…*) mientras arranca el núcleo, el único proceso
que tiene las claves. Si el núcleo no responde, la pantalla «Le noyau ne répond pas» (*El núcleo
no responde*) ofrece **Réessayer** (*Reintentar*).

## Paso 1: Bienvenida { #etape-1-bienvenue }

La pantalla «Bienvenue dans Hirzla» (*Bienvenido a Hirzla*) recuerda los tres principios de la
bóveda: cifrada en este equipo, una sola clave (su contraseña maestra), y nada sale de este equipo
mientras no se configure ningún servidor.

Haga clic en **Créer mon coffre** (*Crear mi bóveda*).

![Pantalla «Bienvenue dans Hirzla» con el botón Créer mon coffre](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Pantalla «Bienvenue dans Hirzla» con el botón Créer mon coffre](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Paso 2: Elegir la contraseña maestra { #etape-2-choisir-le-mot-de-passe-maitre }

1. Escriba su contraseña maestra en «Mot de passe maître» (*Contraseña maestra*) y de nuevo en
   «Confirmation» (*Confirmación*).
2. Los dos criterios se marcan a medida que escribe: «Au moins 12 caractères» (*Al menos 12
   caracteres*) y «Les deux saisies sont identiques» (*Las dos entradas son idénticas*).
3. Haga clic en **Créer le coffre** (*Crear la bóveda*). El botón muestra «Création du coffre…»
   (*Creando la bóveda…*): la creación calibra el cifrado en este equipo; cuente unos segundos.

El enlace **Retour** (*Volver*) lleva a la pantalla anterior.

![Pantalla «Choisissez votre mot de passe maître» con sus dos criterios](/assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Pantalla «Choisissez votre mot de passe maître» con sus dos criterios](/assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

!!! warning "La contraseña maestra no se puede recuperar"
    No se almacena en ninguna parte y nadie puede restablecerla, ni siquiera el editor. Sin ella,
    solo un kit de recuperación vuelve a desbloquear la bóveda. Una frase de varias palabras es
    más fácil de recordar y más difícil de adivinar: consulte
    [Elegir una contraseña maestra](../guides/mot-de-passe-maitre.md).

## Paso 3: Crear el kit de recuperación { #etape-3-creer-le-kit-de-recouvrement }

La bóveda está creada y desbloqueada («Coffre créé. Il est ouvert.», *Bóveda creada. Está
desbloqueada.*). La pantalla «Prévoyez l'oubli du mot de passe maître» (*Prevea el olvido de la
contraseña maestra*) le ofrece de inmediato un kit de recuperación.

1. Haga clic en **Créer le kit de recouvrement…** (*Crear el kit de recuperación…*).
2. Elija la carpeta donde escribir los fragmentos.
3. Hirzla escribe tres archivos `.hirzla-part` y muestra «Kit … créé : 2 parts sur 3 rouvrent le
   coffre.» (*Kit … creado: 2 fragmentos de 3 vuelven a desbloquear la bóveda.*), con la lista de
   archivos.
4. Haga clic en **Continuer** (*Continuar*).

En este paso, el kit tiene siempre 3 fragmentos, de los que bastan 2. Entregue cada fragmento a una
persona de confianza distinta (memoria USB, caja fuerte de papel…) y luego bórrelos de la carpeta:
un fragmento por sí solo no revela nada.

El enlace **Plus tard, depuis les réglages** (*Más tarde, desde los ajustes*) omite el paso.
Podrá crear el kit, o elegir su número de fragmentos, en **Réglages › Sécurité › Kit de recouvrement**
(*Ajustes › Seguridad › Kit de recuperación*): consulte
[Kit de recuperación y contraseña maestra](recouvrement.md).

![Pantalla «Prévoyez l'oubli du mot de passe maître» antes de crear el kit](/assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Pantalla «Prévoyez l'oubli du mot de passe maître» antes de crear el kit](/assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Kit creado: 2 fragmentos de 3 vuelven a desbloquear la bóveda, con la lista de los tres archivos](/assets/captures/parcours-kit-cree-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Kit creado: 2 fragmentos de 3 vuelven a desbloquear la bóveda, con la lista de los tres archivos](/assets/captures/parcours-kit-cree-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Paso 4: Añadir sus primeros secretos { #etape-4-ajouter-vos-premiers-secrets }

La pantalla «Votre coffre est prêt» (*Su bóveda está lista*) ofrece tres opciones:

| Opción | Efecto |
| --- | --- |
| **Importer** (*Importar*) | Abre **Réglages › Données › Importer** (*Ajustes › Datos › Importar*): Bitwarden, Chrome, Firefox, KeePass… Consulte [Importar](importer.md). |
| **Créer un premier secret** (*Crear un primer secreto*) | Abre el formulario «Nouveau secret» (*Nuevo secreto*). Consulte [Gestionar sus secretos](secrets.md). |
| **Ouvrir mon coffre** (*Abrir mi bóveda*) | Muestra la pantalla de inicio de la bóveda. |

![Pantalla «Votre coffre est prêt» con Importer, Créer un premier secret y Ouvrir mon coffre](/assets/captures/parcours-pret-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Pantalla «Votre coffre est prêt» con Importer, Créer un premier secret y Ouvrir mon coffre](/assets/captures/parcours-pret-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## La pantalla de inicio de la bóveda { #laccueil-du-coffre }

La bóveda se abre en **Accueil** (*Inicio*): «Bonjour» (*Buenos días*), o «Bonsoir» (*Buenas
tardes*) después de las 18:00, y luego el número de secretos, de casilleros y de favoritos.

El bloque **Bien démarrer** (*Empezar bien*) cuenta sus progresos («2 sur 4», *2 de 4*) en cuatro
tarjetas como máximo:

| Tarjeta | Acción | Cuándo aparece |
| --- | --- | --- |
| Kit de recouvrement (*Kit de recuperación*) | **Créer le kit** (*Crear el kit*) | Siempre |
| Ouverture rapide (*Desbloqueo rápido*) | **Configurer** (*Configurar*) | Si Windows Hello, Touch ID o una llave FIDO2 son posibles en este equipo |
| Vos premiers secrets (*Sus primeros secretos*) | **Importer** | Siempre |
| Votre organisation (*Su organización*) | **Rejoindre** (*Unirse*) | Siempre |

Una tarjeta completada muestra «Fait» (*Hecho*). El enlace **Masquer** (*Ocultar*) retira el
bloque; esta elección se guarda en este equipo. Después vienen los bloques **Favoris**
(*Favoritos*), con el enlace **Tout voir** (*Ver todo*), y **Casiers** (*Casilleros*). Si la
bóveda está vacía, la pantalla de inicio muestra «Votre coffre est vide» (*Su bóveda está vacía*),
con **Nouveau secret** e **Importer…**.

![Pantalla de inicio de la bóveda desbloqueada: Bonjour, bloque Bien démarrer y favoritos](/assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Pantalla de inicio de la bóveda desbloqueada: Bonjour, bloque Bien démarrer y favoritos](/assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La ventana se compone de tres partes:

- **arriba**: la búsqueda «Filtrer la liste» (*Filtrar la lista*; tecla **Ctrl K** para la
  paleta), el botón **Nouveau secret**, el estado de la bóveda y **Verrouiller** (*Bloquear*);
- **a la izquierda**: «Coffre» (*Bóveda*: **Accueil**, **Tous les secrets** (*Todos los
  secretos*), **Favoris**, **Corbeille** (*Papelera*)), «Casiers» con sus carpetas y «Outils»
  (*Herramientas*: **Générateur** (*Generador*), **Serveur** (*Servidor*), **Réglages**
  (*Ajustes*));
- **en el centro**: la vista elegida, por ejemplo la lista de secretos y la ficha del secreto
  seleccionado.

## Su primera entrada { #votre-premiere-entree }

1. Haga clic en **Nouveau secret** (o ++ctrl+n++).
2. Mantenga el tipo **Mot de passe** (*Contraseña*) e indique un **Titre** (*Título*), el
   **Identifiant** (*Usuario*) y el **Mot de passe** (o haga clic en **Générer**, *Generar*).
3. En «Adresses web (une par ligne)» (*Direcciones web, una por línea*), indique la dirección del
   sitio: la extensión de navegador solo ofrecerá este usuario en ese sitio exacto.
4. Haga clic en **Enregistrer** (*Guardar*).

El secreto aparece en **Tous les secrets**. Su ficha ofrece **Copier le mot de passe** (*Copiar la
contraseña*) y **Copier l'identifiant** (*Copiar el usuario*); el portapapeles se borra a los
30 segundos de forma predeterminada. Más detalles en [Gestionar sus secretos](secrets.md).

## Ajustar el bloqueo { #regler-le-verrouillage }

La bóveda se bloquea sola tras 5 minutos de inactividad, al suspender el equipo y al bloquear su
sesión. El botón **Verrouiller** (o ++ctrl+l++) la bloquea en cualquier momento. Para cambiar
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
