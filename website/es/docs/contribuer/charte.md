---
title: Guía de estilo y vocabulario
description: "Guía de estilo de Hirzla para la interfaz y la documentación: colores hexadecimales, tipografías, logotipo, tono, tratamiento de usted y vocabulario."
---

# Guía de estilo y vocabulario

Esta página reúne lo que hay que respetar para escribir un texto de interfaz, una página de
documentación o una pantalla de Hirzla: colores, tipografías, logotipo, tono y vocabulario. La
referencia es la carpeta [`brand/`](https://github.com/Phdhebde/Hirzla/tree/main/brand) del
repositorio (`README.md`, `tokens.css`, `tokens.json`), en francés.

## Colores { #couleurs }

Los nombres de los colores son los de los tokens de `brand/`; se indica su traducción entre
paréntesis.

| Nombre | Hexadecimal | Uso |
| --- | --- | --- |
| Braise (*Brasa*) | `#EF753C` | Acento único, menos del 10 % de una superficie: logotipo, estados, favoritos. Nunca un color de botón. |
| Braise foncée (*Brasa oscura*) | `#B8501C` | Enlaces y texto naranja sobre fondo claro. |
| Fonte (*Hierro fundido*) | `#1B2023` | Fondo oscuro; texto sobre la Braise. |
| Ardoise (*Pizarra*) | `#30373C` | Superficies oscuras; texto corriente sobre fondo claro. |
| Acier (*Acero*) | `#5C6870` | Texto secundario sobre fondo claro. |
| Brume (*Bruma*) | `#A9B4BA` | Texto secundario sobre fondo oscuro. |
| Trait (*Trazo*) | `#DDE3E6` | Bordes y separadores. |
| Givre (*Escarcha*) | `#F5F7F8` | Fondo claro; texto sobre fondo oscuro. |
| Glacier (*Glaciar*) | `#8FB3C2` | Marcas criptográficas, esquemas. |

Colores de estado:

| Estado | Texto | Fondo | Forma |
| --- | --- | --- | --- |
| Sellado | `#1F6245` | `#E3F1EA` | cuadrado |
| Desbloqueado | `#8A3A12` | `#FDEBDD` | círculo |
| Alerta | `#9B2520` | `#FBE4E2` | triángulo |

Reglas:

- el texto sobre la Braise siempre va en Fonte, nunca en blanco;
- el texto naranja sobre fondo claro va en Braise foncée, no en Braise;
- un estado se reconoce tanto por su forma como por su color;
- la selección y el paso del ratón van en gris neutro, nunca teñidos.

## Tipografías { #typographies }

Las tres familias tienen licencia OFL y están **incrustadas**: ninguna carga desde un CDN, ni en
la aplicación ni en este sitio.

| Familia | Uso |
| --- | --- |
| Space Grotesk | Toda la interfaz (títulos, texto, botones), en grosor 400 o 500. El grosor 600 está reservado al logotipo HIRZLA, con un espaciado entre letras de +6 %. |
| JetBrains Mono | Todo valor que se copia: secretos, huellas, rutas, comandos. |
| Inter | Texto largo de los documentos y del sitio. |

Nada de títulos de sección en mayúsculas espaciadas: uso normal de mayúsculas y minúsculas.

## Logotipo { #logo }

El símbolo «las capas»: dos anillos hexagonales con aberturas desplazadas alrededor de un núcleo
color brasa, que representan las dos capas de cifrado, clásica y poscuántica, alrededor del
secreto.

| Archivo (`brand/logo/`) | Uso |
| --- | --- |
| `hirzla-symbole-fond-sombre.svg` | Versión de referencia, sobre Fonte |
| `hirzla-symbole-fond-clair.svg` | Documentos, interfaces claras |
| `hirzla-symbole-monochrome.svg` | Una sola tinta, sobre Braise |
| `hirzla-symbole-petit-fond-clair.svg`, `hirzla-symbole-petit-fond-sombre.svg` | Por debajo de 24 px: un solo anillo, núcleo ampliado (icono, favicon) |

Reglas: zona de protección de una cuarta parte de la altura del símbolo; no girar los anillos ni
alinear sus aberturas; ni degradado ni sombra; el color brasa solo en el centro. Dentro de una
frase se escribe «Hirzla», no «HIRZLA».

El nombre, el logotipo y la identidad visual no están cubiertos por la licencia del software:
consulte [Licencia](../aide/licence.md#marque).

## Interfaz { #interface }

- Superficies planas: el espacio separa; solo un trazo fino entre columnas.
- Botones en forma de píldora; una sola acción principal por zona.
- Radios: 12 px para las tarjetas, 20 px para los diálogos.

## Tono { #ton }

Factual, sobrio, directo, con tratamiento de **usted** (*vouvoiement* en francés).

| Se escribe | No se escribe |
| --- | --- |
| « Le coffre est verrouillé. » (*La bóveda está bloqueada.*) | « Oups, votre coffre est fermé ! » (*¡Uy, su bóveda está cerrada!*) |
| « Accès refusé : votre rôle ne couvre pas ce casier. Demandez l'accès à son propriétaire. » (*Acceso denegado: su rol no cubre este casillero. Solicite acceso a su propietario.*) | Un mensaje vago, o que da un detalle útil para un atacante |
| « Conçu selon les recommandations de l'ANSSI. Ni certifié ni qualifié à ce jour. » (*Diseñado según las recomendaciones de la ANSSI, la agencia nacional de ciberseguridad de Francia. A día de hoy, no certificado ni cualificado.*) | «certificado por la ANSSI», «cualificado», «conforme» a un marco de referencia |
| Lo que realmente hace el producto, con sus limitaciones | «seguridad de nivel militar», «inviolable», «irrompible» |

Un mensaje de error dice qué ha pasado y qué hacer, sin citar nunca un dato secreto.

## Vocabulario fijado { #vocabulaire-impose }

Estos términos están fijados por [`docs/glossaire.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/glossaire.md)
(en francés): el francés en la interfaz y en la documentación, el inglés en el código. Utilice
exactamente estos nombres. La columna «Español» indica el término que fija
[`docs/traduction.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/traduction.md) (en
francés) para las traducciones; la columna «Evite» se refiere al francés.

| Francés | Español | Código | Evite |
| --- | --- | --- | --- |
| coffre | bóveda | `Vault` | base, portefeuille |
| casier | casillero | `Locker` | collection, coffre partagé |
| dossier | carpeta | `Folder` | répertoire, groupe |
| secret | secreto | `Secret` | entrée, élément |
| scellé / descellé | sellado / desellado | `sealed` / `unsealed` | chiffré / déchiffré (para el estado de un secreto) |
| verrouillé / ouvert | bloqueado / desbloqueado | `locked` / `unlocked` | déverrouillé (para el estado de la bóveda) |
| bail | concesión temporal | `Lease` | accès temporaire, jeton |
| noyau | núcleo | `Core` | moteur, démon, service |
| appareil | dispositivo | `Device` | terminal |
| membre | miembro | `Member` | utilisateur (en un casillero) |
| empreinte | huella | `Fingerprint` | hash, condensat |
| kit de recouvrement | kit de recuperación | `RecoveryKit` | clés de secours, codes de récupération |
| registre de transparence | registro de transparencia | `KeyLog` | annuaire des clés |
| sceau | sello | `Seal` | coffre du serveur |
| clé d'éditeur | clave del editor | `PublisherKey` | certificat |

Se dice «mode Self» y «mode Serveur» (en español, «modo Self» y «modo Servidor»), con
mayúscula. El servidor se escribe `hirzlad`, como código. El verbo de acción es
«déverrouiller» u «ouvrir» (desbloquear, abrir) y el estado es «ouvert» (desbloqueado). La lista
completa, con el significado de cada término, está en el [glosario](../aide/glossaire.md).

## En este sitio { #sur-ce-site }

Además de lo anterior, las páginas de este sitio siguen algunas reglas de forma:

- una página trata una tarea o una pregunta, y empieza con una frase que dice lo que permite
  hacer;
- los textos exactos de la interfaz van en negrita (**Nouveau secret**, *Nuevo secreto*), y las rutas de
  menú se escriben «Réglages › Sécurité › Coffre» (*Ajustes › Seguridad › Bóveda*); en las traducciones, el texto francés va seguido de su
  traducción en cursiva la primera vez que aparece;
- los comandos, rutas y huellas van en `código`;
- nada de raya como signo de puntuación, nada de emojis decorativos, ninguna imagen ni fuente
  cargada desde otro sitio;
- lo que no está en una versión publicada se señala con un recuadro «Próxima versión», «Aún no
  disponible» o «En desarrollo».
