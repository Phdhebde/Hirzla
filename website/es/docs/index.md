---
title: Bóveda de contraseñas poscuántica, libre y sin conexión
title_seo: Hirzla · Bóveda de contraseñas poscuántica, libre y sin conexión
description: "Hirzla, gestor de contraseñas de código abierto (AGPL-3.0) para Windows, macOS y Linux: cifrado híbrido poscuántico, sin conexión o autoalojado."
hide:
  - navigation
  - toc
  - path
---

<div class="hz-accueil" markdown>

# Hirzla, la bóveda de contraseñas poscuántica

<p class="hz-chapeau">Hirzla es un gestor de contraseñas libre (AGPL-3.0) para Windows, macOS y
Linux. Guarda sus contraseñas, códigos TOTP, claves SSH y llaves de acceso en una bóveda cifrada
en su equipo, con una criptografía híbrida clásica y poscuántica (ML-KEM, ML-DSA). Funciona por
sí solo, sin cuenta ni red, o conectado a un servidor `hirzlad` que aloja su organización y que
no puede leer nada.</p>

[Descargar Hirzla 2.3.0](installer/index.md){ .md-button .md-button--primary }
[Descubrir Hirzla](decouvrir/index.md){ .md-button }

</div>

![Ventana principal de Hirzla: la lista de secretos a la izquierda y la ficha de una contraseña sellada a la derecha](/assets/captures/liste-et-fiche-clair.webp){ .capture .clair width="1600" height="1031" }
![Ventana principal de Hirzla: la lista de secretos a la izquierda y la ficha de una contraseña sellada a la derecha](/assets/captures/liste-et-fiche-sombre.webp){ .capture .sombre width="1600" height="1031" }

## Hirzla en resumen { #hirzla-en-bref }

La versión actual es la **2.3.0**, publicada el 13 de diciembre de 2026. Hirzla está escrito en
Rust, su código y sus especificaciones son públicos, y no envía nada a la red mientras usted no
lo haya conectado a un servidor.

<div class="hz-cartes" markdown>

<div class="hz-carte" markdown>
### Cifrado en su equipo { #chiffre-sur-votre-poste }
El núcleo `hirzla-core` cifra y descifra en su ordenador. Es el único proceso que posee las
claves.
</div>

<div class="hz-carte" markdown>
### Poscuántico híbrido { #post-quantique-hybride }
Cada intercambio de claves combina ECDH P-384 y ML-KEM-1024; cada firma, ECDSA P-384 y
ML-DSA-87. Ambos deben resistir.
</div>

<div class="hz-carte" markdown>
### Modo Self o modo Servidor { #mode-self-ou-mode-serveur }
Una bóveda local, sin servidor ni cuenta. O casilleros compartidos, roles y un registro de
auditoría para un equipo.
</div>

<div class="hz-carte" markdown>
### Un servidor ciego { #un-serveur-aveugle }
El servidor `hirzlad` se aloja en sus instalaciones. Almacena y distribuye bloques cifrados sin
poseer nunca una clave capaz de abrirlos.
</div>

<div class="hz-carte" markdown>
### Sin conexión ante todo { #hors-ligne-dabord }
Ni telemetría ni CDN; la búsqueda de nuevas versiones está desactivada por defecto. Hirzla se
instala y se usa en una red aislada.
</div>

<div class="hz-carte" markdown>
### Libre y verificable { #libre-et-verifiable }
Licencia AGPL-3.0, sumas `SHA256SUMS`, procedencia de compilación Sigstore y manifiesto de los
ejecutables firmado por el editor.
</div>

</div>

## Por dónde empezar { #par-ou-commencer }

| Usted es | Empiece por | Después |
| --- | --- | --- |
| **Usuario**: quiere una bóveda para usted | [Descargar e instalar](installer/index.md) | [Primeros pasos](utiliser/index.md), [Importar desde KeePass o un CSV](utiliser/importer.md), [Extensión de navegador](installer/extension.md) |
| **Equipo**: comparte credenciales | [Modo Self y modo Servidor](decouvrir/modes.md) | [Unirse a un servidor](equipe/index.md), [Casilleros compartidos y roles](equipe/casiers-partages.md) |
| **Administrador**: aloja el servidor | [Visión general y requisitos](administrer/index.md) | [Instalar e inicializar `hirzlad`](administrer/installer.md), [Copia de seguridad y restauración](administrer/sauvegarde.md) |
| **Seguridad**: evalúa el producto | [Cómo protege Hirzla sus secretos](securite/index.md) | [Criptografía](securite/cryptographie.md), [Modelo de amenazas y límites](securite/modele-de-menace.md), [Verificar una descarga](securite/verifier.md) |
| **Colaborador**: quiere leer o modificar el código | [Contribuir](contribuer/index.md) | [Compilar desde el código fuente](contribuer/compiler.md), [Decisiones de arquitectura](contribuer/adr.md) |

Para saber con precisión qué contiene cada versión, y qué aún no está disponible, consulte
[Estado de las funciones](decouvrir/fonctions.md).

## Transparencia { #transparence }

Hirzla está diseñado según las recomendaciones de la ANSSI (la agencia nacional de
ciberseguridad de Francia). A día de hoy no está certificado ni cualificado, y todavía no se ha
realizado ninguna auditoría independiente. Las aplicaciones para Android e iOS están en
desarrollo y no forman parte de los archivos publicados.

Presentación del producto: [hirzla.fr](https://hirzla.fr/es/). Código, especificaciones y
decisiones de arquitectura: [repositorio de GitHub](https://github.com/Phdhebde/Hirzla).
Contacto: `contact@hirzla.fr`.
