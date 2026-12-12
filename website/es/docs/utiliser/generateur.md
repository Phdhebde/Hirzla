---
title: Generador de contraseñas
description: Genere con Hirzla una contraseña robusta, una frase de contraseña o un PIN, y consulte su entropía frente a una búsqueda cuántica.
---

# Generador de contraseñas

El generador de Hirzla crea contraseñas, frases de contraseña, valores pronunciables, códigos PIN o
valores según una plantilla. Cada valor lo genera el núcleo de forma uniforme, a partir del azar
del sistema, y el indicador muestra su entropía, también frente a un ordenador cuántico. De forma
predeterminada, produce 24 caracteres, es decir, más de 128 bits de entropía.

Ábralo con **Générateur** (*Generador*), en el panel izquierdo, o con ++ctrl+g++ (++cmd+g++ en
macOS).

![Generador en modo Caractères, perfil Par défaut: valor, robustez de 147 bits y ajustes](/assets/captures/generateur-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Generador en modo Caractères, perfil Par défaut: valor, robustez de 147 bits y ajustes](/assets/captures/generateur-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Generar y usar un valor { #generer-et-utiliser-une-valeur }

1. Elija un modo en la parte superior: **Caractères** (*Caracteres*), **Phrase de passe** (*Frase
   de contraseña*), **Prononçable** (*Pronunciable*), **Code PIN** (*PIN*) o **Modèle**
   (*Plantilla*).
2. Elija un perfil o ajuste la configuración: con cada cambio se genera un valor nuevo.
3. Use el valor:
    - **Générer** (*Generar*) crea otro;
    - **Copier** (*Copiar*) lo copia, y el portapapeles se borra tras el plazo configurado
      (30 segundos de forma predeterminada);
    - **Créer un secret avec** (*Crear un secreto con él*) abre «Nouveau secret» (*Nuevo
      secreto*), con la contraseña ya rellenada;
    - **Générer un lot de 10** (*Generar un lote de 10*) muestra diez valores, cada uno con su
      botón de copia.

En el valor mostrado, las cifras y los símbolos se distinguen de las letras por su color. Los
valores generados se olvidan cuando sale de la vista o cuando la bóveda se bloquea.

### Desde el formulario de un secreto { #depuis-le-formulaire-dun-secret }

En «Nouveau secret» o «Modifier le secret» (*Modificar el secreto*), el botón **Générer** del
campo de contraseña abre un generador rápido (desde la versión 2.1.0): elija un perfil y, luego,
**Autre valeur** (*Otro valor*) o **Utiliser** (*Usar*). La entropía del valor se muestra debajo.

## Los cinco modos { #les-cinq-modes }

| Modo | Ajustes | Predeterminado |
| --- | --- | --- |
| Caractères | «Longueur» (*Longitud*) de 8 a 256; familias **Minuscules** (*Minúsculas*), **Majuscules** (*Mayúsculas*), **Chiffres** (*Cifras*), **Symboles** (*Símbolos*), cada una con un número mínimo («Au moins», *Al menos*); «Symboles autorisés» (*Símbolos permitidos*); «Caractères exclus» (*Caracteres excluidos*); reglas | 24 caracteres, cuatro familias |
| Phrase de passe | «Nombre de mots (3 à 32)» (*Número de palabras, 3 a 32*); «Séparateur» (*Separador*): Tiret (*Guion*), Point (*Punto*), Tiret bas (*Guion bajo*), Virgule (*Coma*), Espace (*Espacio*); «Chiffres ajoutés (0 à 4)» (*Cifras añadidas, 0 a 4*); «Majuscule au début de chaque mot» (*Mayúscula al principio de cada palabra*) | 6 palabras, guion, 1 cifra |
| Prononçable | «Nombre de syllabes (4 à 128)» (*Número de sílabas, 4 a 128*); «Chiffres ajoutés (0 à 4)»; «Majuscule au début» (*Mayúscula al principio*); «Écarter les caractères qui se confondent» (*Descartar los caracteres que se confunden*) | 12 sílabas, 2 cifras |
| Code PIN | «Nombre de chiffres (4 à 12)» (*Número de cifras, 4 a 12*); «Aucun chiffre répété à la suite» (*Ninguna cifra repetida seguida*); «Aucune suite montante ou descendante» (*Ninguna secuencia ascendente o descendente*; 123, 987) | 6 cifras |
| Modèle | Un patrón; «Symboles autorisés»; «Caractères exclus»; reglas | `Aa-9999-aaa-AA` |

Las reglas del modo Caractères:

- «Écarter les caractères qui se confondent» (`0 O o`, `1 l I`);
- «Mêmes touches en AZERTY et en QWERTY» (*Mismas teclas en AZERTY y en QWERTY*; solo letras),
  útil para escribir con el teclado en un equipo desconocido;
- «Commencer par une lettre» (*Empezar por una letra*);
- «Aucun caractère répété à la suite» (*Ningún carácter repetido seguido*).

### Frase de contraseña { #phrase-de-passe }

Las palabras proceden de una lista francesa de 2048 palabras incluida en el núcleo (la lista
BIP-39 francesa): cada palabra aporta 11 bits de entropía. Las seis palabras del ajuste
predeterminado aportan 66; hacen falta 12 para superar los 128 bits. El indicador tiene en cuenta
las cifras añadidas y las opciones.

![Generador en modo Phrase de passe, con un lote de diez frases](/assets/captures/generateur-phrase-de-passe-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Generador en modo Phrase de passe, con un lote de diez frases](/assets/captures/generateur-phrase-de-passe-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Plantilla { #modele }

Cada carácter de la plantilla fija la naturaleza de una posición:

| Carácter | Se elige entre |
| --- | --- |
| `a` | una minúscula |
| `A` | una mayúscula |
| `9` | una cifra |
| `#` | un símbolo |
| `*` | una de las cuatro familias |
| `\x` | el propio carácter `x` |

La puntuación y el espacio se mantienen tal cual. La plantilla `Aa-9999-aaa-AA` da, por ejemplo,
`Kp-4071-mzr-QD`.

## Los perfiles { #les-profils }

Un perfil rellena los ajustes del modo Caractères; después puede ajustarlos (el perfil queda
entonces deseleccionado). El generador se abre con «Par défaut» (*Predeterminado*).

| Perfil | Ajustes | Objetivo |
| --- | --- | --- |
| Par défaut (*Predeterminado*) | 24 caracteres, al menos 2 de cada familia, símbolos `!#$%&*+-=?@^_`, sin caracteres que se confundan, sin repeticiones, empieza por una letra | 128 bits |
| Longue durée, 256 bits (*Larga duración, 256 bits*) | 40 caracteres, al menos 1 de cada familia | 256 bits |
| Site capricieux (*Sitio exigente*) | 16 caracteres, símbolos `-_!`, sin repeticiones, empieza por una letra | 80 bits |
| Wi-Fi, sans ambiguïté (*Wi-Fi, sin ambigüedad*) | 20 caracteres, sin símbolos, sin caracteres que se confundan | 80 bits |
| Compte de service (*Cuenta de servicio*) | 32 caracteres, símbolos `-_.+=^~`, sin repeticiones | 128 bits |

## Interpretar la entropía { #lire-lentropie }

La tarjeta **Robustesse** (*Robustez*) da la entropía del valor generado, en bits, una vez
aplicadas las reglas:

| Línea | Significado |
| --- | --- |
| Tirages possibles (*Combinaciones posibles*) | El tamaño del conjunto de partida: por ejemplo, «70 caractères, 24 positions» (*70 caracteres, 24 posiciones*) |
| Face à une recherche classique (*Frente a una búsqueda clásica*) | La entropía completa |
| Face à une recherche quantique (Grover) (*Frente a una búsqueda cuántica, Grover*) | Aproximadamente la mitad |

El indicador va de 0 a 256 bits. Su marca señala el objetivo del perfil («Objectif du profil :
128 bits», *Objetivo del perfil: 128 bits*) o, sin perfil, «Repère : 128 bits» (*Referencia:
128 bits*); el indicador cambia de color por debajo de esa marca.

Un ordenador cuántico divide por dos la entropía útil de un secreto generado al azar (algoritmo de
Grover). Por eso el perfil «Longue durée» apunta a 256 bits: en ese caso conserva 128. Para
elegir una contraseña maestra, que usted debe recordar, consulte
[Elegir una contraseña maestra](../guides/mot-de-passe-maitre.md).

## En la extensión de navegador { #dans-lextension-de-navigateur }

La ventana de la extensión tiene su propio generador, más sencillo: «Longueur» de 8 a 128 (20 de
forma predeterminada), casilla «Symboles», botón **Générer** y **Utiliser sur cette page** (*Usar
en esta página*) para rellenar el campo de la nueva contraseña. No tiene modos ni perfiles.
Consulte [Rellenar y guardar en el navegador](navigateur.md).

## En la línea de comandos { #en-ligne-de-commande }

```sh
hirzla gen                                   # 24 caracteres, copiados
hirzla gen 32 --sans-symboles
hirzla gen 8 --mode phrase --separateur . --majuscule
hirzla gen 8 --mode pin --sans-suite
hirzla gen --modele "Aa-9999-aaa-AA"
hirzla gen --profil longue-duree
```

La entropía se muestra en la salida de error. Consulte
[Secretos, TOTP, conexiones, generador](../cli/secrets.md) y el
[ADR 0068](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0068-generateur-de-mots-de-passe.md)
(en francés).
