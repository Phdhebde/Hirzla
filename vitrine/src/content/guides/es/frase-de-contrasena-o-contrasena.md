---
title: "¿Frase de contraseña o contraseña?"
h1: "Frase de contraseña o contraseña: ¿qué elegir?"
description: "Frase de contraseña o contraseña aleatoria: la entropía explicada con sencillez, la escritura en otro teclado y qué formato elegir según el uso."
answer: "Con la misma entropía, una frase de contraseña y una contraseña aleatoria resisten igual de bien; la diferencia está en el uso. Elija una frase de contraseña para lo que tiene que recordar o teclear usted mismo, y una contraseña aleatoria de caracteres para lo que su gestor recuerda y rellena por usted."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 4
translationOf: phrase-de-passe-ou-mot-de-passe
productLinks:
  - href: "/es/generador-de-contrasenas/"
    label: "Generador de contraseñas y de frases de contraseña"
  - href: "/es/gestor-de-contrasenas-de-codigo-abierto/"
    label: "Hirzla, gestor de contraseñas de código abierto"
  - href: "/es/poscuantico/"
    label: "Hirzla y la amenaza cuántica"
related:
  - es/crear-una-contrasena-maestra
  - es/elegir-un-gestor-de-contrasenas
  - es/ordenadores-cuanticos-y-contrasenas
sources:
  - label: "CNIL, Contraseñas: recomendaciones para controlar su seguridad (2022, en francés)"
    href: "https://www.cnil.fr/fr/mots-de-passe-une-nouvelle-recommandation-pour-maitriser-sa-securite"
  - label: "NIST SP 800-63B, Digital Identity Guidelines: Authentication (en inglés)"
    href: "https://pages.nist.gov/800-63-4/sp800-63b.html"
  - label: "Lista francesa de BIP-39 (2048 palabras)"
    href: "https://github.com/bitcoin/bips/blob/master/bip-0039/french.txt"
  - label: "EFF, Dice-Generated Passphrases (lista de 7776 palabras, en inglés)"
    href: "https://www.eff.org/dice"
  - label: "Hirzla, ADR 0068: generador de contraseñas, modos, reglas, entropía, perfiles (en francés)"
    href: "https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0068-generateur-de-mots-de-passe.md"
---

## La diferencia en una frase

Una contraseña es una secuencia de caracteres; una frase de contraseña es una secuencia de palabras. Ambas pueden sacarse al azar, y es el azar del sorteo, medido en bits de entropía, lo que les da su solidez, no su forma.

| | Contraseña aleatoria | Frase de contraseña aleatoria |
| --- | --- | --- |
| Ejemplo | `q7#Vt2!mRz9kLp4w` | `marbre ruche tunnel girafe ozone cumuler` |
| Unidad sorteada | Un carácter | Una palabra |
| Bits por unidad | 6,55 (94 caracteres ASCII imprimibles) | 11 (lista de 2048 palabras) |
| Longitud para unos 80 bits | 13 caracteres | 8 palabras (88 bits); 7 palabras dan 77 bits |
| Se recuerda | Con dificultad | Con facilidad |
| Se teclea, se dicta | Despacio, con errores | Rápido, sin ambigüedad |
| Aceptada por todos los sitios | Casi siempre | No siempre (longitud máxima, espacios) |

Los ejemplos anteriores se han publicado: no los utilice. La frase de ejemplo está formada por palabras de la lista francesa que utiliza el generador de Hirzla.

## La entropía, con sencillez

La entropía mide el número de posibilidades entre las que se ha sacado un secreto. Un secreto de *n* bits es un sorteo entre 2*ⁿ* posibilidades; cada bit añadido duplica el número de intentos necesarios para encontrarlo.

El cálculo es una multiplicación: para un sorteo uniforme, la entropía es la longitud multiplicada por el logaritmo en base 2 del tamaño del conjunto del que se saca cada unidad.

- Un carácter entre 94: log₂(94) ≈ 6,55 bits. 16 caracteres: 104,9 bits.
- Un carácter entre 62 (letras y cifras): 5,95 bits. 14 caracteres: 83,4 bits.
- Una palabra entre 2048: log₂(2048) = 11 bits exactos. 6 palabras: 66 bits.
- Una palabra entre 7776: log₂(7776) ≈ 12,9 bits. 6 palabras: 77,5 bits.
- Una cifra: log₂(10) ≈ 3,32 bits. Un código PIN de 6 cifras: 19,9 bits.

Este cálculo supone que **cada unidad se saca al azar**. No se aplica a una contraseña o a una frase que usted invente: un atacante no prueba todas las combinaciones, prueba primero las palabras del diccionario, las fechas, las sustituciones clásicas y las contraseñas ya filtradas. La CNIL (la autoridad francesa de protección de datos), que también razona en términos de entropía, fija unos 80 bits como nivel mínimo para una contraseña utilizada sola.

## Cuándo preferir una frase de contraseña

La frase de contraseña es la opción adecuada para cualquier secreto que una persona tenga que recordar, teclear o dictar.

- **La contraseña maestra** de su gestor, que teclea de memoria cada día. Consulte [crear una contraseña maestra sólida](/es/guias/crear-una-contrasena-maestra/).
- **La sesión de su equipo**, que el gestor no puede rellenar.
- **Un secreto que se transmite de viva voz**, como la contraseña de un archivo cifrado entregado a un compañero: las palabras se dictan sin «¿es un cero o una O?».
- **Una consola sin copiar y pegar**: BIOS, consola de máquina virtual, acceso remoto de emergencia.

## Cuándo preferir una contraseña de caracteres

La contraseña aleatoria de caracteres es la opción adecuada para todo lo que su gestor recuerda y rellena por usted. Usted nunca la lee; que sea difícil de recordar no importa, y cabe en los límites de longitud de la mayoría de los sitios. Para una cuenta en línea corriente, de 20 a 24 caracteres aleatorios bastan con creces.

Algunos servicios todavía imponen reglas (longitud máxima, símbolos prohibidos u obligatorios). El NIST pide a los sitios que dejen de imponer reglas de composición y que acepten al menos 64 caracteres, pero no todos lo aplican: un buen generador debe poder adaptarse a ellas sin debilitar el resultado en silencio.

## Teclear un secreto en otro teclado

La distribución del teclado es una trampa real: un secreto que se teclea bien en AZERTY (la distribución francesa) puede volverse imposible de introducir en QWERTY, o al revés. El problema aparece cuando la distribución activa no corresponde a las teclas impresas: consola de arranque o de BIOS, máquina virtual, control remoto, equipo en el extranjero.

- **Los acentos** (é, è, ç) no existen en todos los teclados y algunos sitios los rechazan. Una frase de contraseña sin acentos evita el problema, sin pérdida de entropía si la lista está construida así.
- **Las letras a, q, z, w y m** cambian de sitio entre AZERTY y QWERTY. Las otras 21 letras de cada caja están en el mismo lugar.
- **Las cifras** requieren la tecla de mayúsculas en AZERTY, no en QWERTY.
- **Los símbolos** no están en el mismo lugar de un sistema a otro.

Una frase de contraseña sin acentos resuelve el primer punto, no los siguientes: casi siempre contiene una *a* o una *m*. Para un secreto que deba teclearse correctamente sea cual sea la distribución, hace falta una contraseña limitada a las letras que no se mueven, y más larga para compensar.

## El generador de Hirzla: cinco modos

El generador de Hirzla ofrece cinco modos, para elegir la forma adecuada a cada uso. Los valores los sortea el núcleo, a partir de la aleatoriedad del sistema, de forma uniforme: un candidato que incumple una regla se descarta y se vuelve a sortear entero, nunca se «corrige».

| Modo | Unidades sorteadas | Límites | Bits por unidad |
| --- | --- | --- | --- |
| Caracteres | Caracteres de las familias elegidas (minúsculas, mayúsculas, cifras, símbolos) | De 8 a 256 caracteres | Según las familias |
| Frase de contraseña | Palabras de la lista francesa de BIP-39, sin acentos | De 3 a 32 palabras | 11 |
| Pronunciable | Sílabas consonante-vocal, en bloques de tres separados por `-` | De 4 a 128 sílabas | 6,4 (85 sílabas) |
| Código PIN | Cifras | De 4 a 12 cifras | 3,32 |
| Plantilla | Una posición por carácter de la plantilla (`a`, `A`, `9`, `#`, `*`) | 256 bytes como máximo | Según la posición |

Algunas precisiones útiles (la interfaz de la aplicación está en francés; los nombres de las opciones se indican tal como aparecen en ella):

- **Frase de contraseña.** La lista tiene 2048 palabras de 5 a 8 letras, distintas desde sus cuatro primeras letras una vez quitados los acentos. El separador, la mayúscula inicial y un número de 1 a 4 cifras colocado al azar son configurables.
- **Reglas.** **Sans ambigus** (*sin caracteres ambiguos*) quita `0 O o 1 l I`. **Mêmes touches en AZERTY et en QWERTY** (*mismas teclas en AZERTY y en QWERTY*) solo conserva las 21 letras de cada caja que no se mueven y descarta todas las cifras y los símbolos. **Sans répétition** (*sin repetición*), **commence par une lettre** (*empieza por una letra*) y, para el PIN, **sans suite** (*sin secuencias*) completan la lista.
- **Entropía exacta.** La entropía mostrada se calcula sobre lo que las reglas dejan pasar realmente, no se estima. Se da frente a una búsqueda clásica, y dividida por dos frente a una búsqueda cuántica (algoritmo de Grover).
- **Ningún ajuste silencioso.** Una configuración contradictoria se rechaza en lugar de corregirse, para que el resultado nunca sea más débil de lo que muestra la pantalla.

## Los perfiles integrados

Cinco perfiles rellenan los ajustes con un clic. Su entropía es la del sorteo real, reglas incluidas:

| Perfil | Ajustes | Entropía | Objetivo |
| --- | --- | --- | --- |
| **Par défaut** (*predeterminado*) | 24 caracteres, cuatro familias (al menos 2 de cada una), símbolos `!#$%&*+-=?@^_`, sin caracteres ambiguos, sin repetición, letra al principio | 145,1 bits | 128 bits |
| **Longue durée** (*larga duración*) | 40 caracteres, cuatro familias, símbolos predeterminados, ninguna regla | 259,6 bits | 256 bits |
| **Site capricieux** (*sitio caprichoso*) | 16 caracteres, cuatro familias, símbolos `-_!`, sin repetición, letra al principio | 94,6 bits | 80 bits |
| **Wi-Fi** | 20 letras y cifras, sin caracteres ambiguos | 116,0 bits | 80 bits |
| **Compte de service** (*cuenta de servicio*) | 32 caracteres, cuatro familias, símbolos `-_.+=^~`, sin repetición | 194,7 bits | 128 bits |

El perfil de larga duración apunta a 256 bits para que queden 128 frente a una búsqueda cuántica. En frase de contraseña, el mismo objetivo requiere 24 palabras (264 bits): es ahí donde la contraseña de caracteres conserva la ventaja de ser compacta. Para la cuestión cuántica en general, consulte [ordenador cuántico y contraseñas](/es/guias/ordenadores-cuanticos-y-contrasenas/).

El [generador de contraseñas del sitio](/es/generador-de-contrasenas/) permite probar estos formatos. En la aplicación, el generador se describe en [la documentación sobre los secretos](https://docs.hirzla.fr/es/utiliser/secrets/), y el detalle de las reglas y del cálculo de la entropía en el ADR 0068, citado en las fuentes.

## ¿Por qué no una lista de palabras más larga?

Una lista más larga da más bits por palabra: 12,9 bits con la lista de 7776 palabras de la EFF, frente a 11 con la de 2048 palabras. Hace falta entonces una palabra menos para la misma entropía. Hirzla utiliza la lista francesa de BIP-39 porque ninguna lista francesa de 7776 palabras tiene, hasta la fecha, una licencia y unas reglas de construcción tan claras. Con 2048 palabras, basta con añadir una palabra: 7 palabras dan 77 bits, 8 palabras 88 bits.

## En resumen

- La forma no cuenta; cuenta la entropía de un sorteo al azar.
- Frase de contraseña para lo que recuerda, teclea o dicta; caracteres aleatorios para lo que rellena el gestor.
- Aspire a unos 80 bits para un secreto que deba resistir solo: de 7 a 8 palabras de una lista de 2048 palabras, 13 caracteres ASCII o más.
- Para un teclado desconocido, evite los acentos y, para una seguridad completa, limítese a las letras que no se mueven entre AZERTY y QWERTY.
