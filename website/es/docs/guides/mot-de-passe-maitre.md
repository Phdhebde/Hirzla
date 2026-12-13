---
title: Elegir una contraseña maestra
description: "Elija una contraseña maestra sólida para su gestor de contraseñas: frase de contraseña aleatoria, generador, Argon2id, kit de recuperación."
---

# Elegir una contraseña maestra

La contraseña maestra es la llave de su bóveda Hirzla. La mejor opción es una **frase de
contraseña de al menos seis palabras elegidas al azar** por un generador, aprendida de memoria,
no utilizada en ningún otro sitio y respaldada por un **kit de recuperación** por si la olvida.
Esta página explica por qué y cómo hacerlo con Hirzla.

## Por qué es tan importante { #pourquoi-il-compte-autant }

Su bóveda es un archivo cifrado en su equipo. Quien obtenga una copia (robo del ordenador, copia
de seguridad mal guardada, software malicioso) puede probar contraseñas sobre esa copia tantas
veces como quiera, sin pasar por Hirzla.

Hirzla ralentiza cada intento, pero no puede compensar una contraseña fácil de adivinar:

- **Argon2id.** La contraseña maestra pasa por Argon2id, una función deliberadamente lenta y que
  consume mucha memoria. Al crear la bóveda, Hirzla la calibra en su equipo para que una
  derivación tarde alrededor de un segundo, con hasta 1 GiB de memoria (64 MiB como mínimo). Un
  atacante paga ese coste en cada intento.
- **Espera tras los fallos.** Después de tres fallos, el núcleo impone una espera creciente, de
  hasta 300 segundos. Esta protección solo se aplica a los intentos hechos a través de Hirzla,
  no a una copia robada del archivo.

!!! warning "Limitación"
    Sin [bóveda vinculada al equipo](../utiliser/deverrouillage.md), una copia del archivo de la
    bóveda solo está protegida por Argon2id y por la solidez de su contraseña maestra. La bóveda
    vinculada al equipo, que combina la contraseña con el chip del ordenador, hoy solo existe en
    macOS y en línea de comandos (`hirzla methods bind`).

## Las buenas costumbres { #les-bons-reflexes }

1. **Elíjala al azar.** Una contraseña que usted inventa sigue hábitos (nombre, fecha, cita,
   sustitución de letras por cifras) que las herramientas de ataque conocen. El azar de un
   generador no los tiene.
2. **Prefiera una frase de contraseña.** Varias palabras corrientes, separadas, se recuerdan y se
   escriben mejor que una serie de símbolos de la misma solidez.
3. **Apueste por la longitud.** Cada palabra adicional multiplica el trabajo del atacante. Hirzla
   exige al menos 12 caracteres; una frase de seis palabras los supera con creces.
4. **No la reutilice nunca.** La contraseña maestra solo sirve para Hirzla: ni para su sesión, ni
   para su correo, ni para un gestor anterior.
5. **No la guarde en un ordenador.** Ni en un archivo, ni en otro gestor, ni en una nota del
   teléfono.
6. **Prevea el olvido** con un kit de recuperación (consulte más abajo), en lugar de con un papel
   pegado debajo del teclado.

## Generar una frase de contraseña con Hirzla { #generer-une-phrase-de-passe-avec-hirzla }

El generador de Hirzla tiene un modo **Phrase de passe** (*Frase de contraseña*) que elige
palabras de una lista francesa de 2048 palabras incluida en el software. Cada palabra elegida de
forma uniforme entre 2048 aporta 11 bits de entropía; el indicador del generador muestra el
total, frente a una búsqueda clásica y frente a una búsqueda cuántica.

### Antes de crear la bóveda: la línea de comandos { #avant-de-creer-le-coffre-la-ligne-de-commande }

El generador funciona sin bóveda. En un terminal:

```sh
hirzla gen --mode phrase 7 --stdout
```

- `7` es el número de palabras (6 por defecto, de 3 a 32);
- `--separateur C` cambia el separador (guion por defecto);
- `--chiffres N` añade un número de N cifras (de 0 a 4);
- `--majuscule` pone en mayúscula el principio de cada palabra.

La entropía se escribe en la salida de error. Sin `--stdout`, la frase va al portapapeles, que se
borra tras el plazo configurado.

### Para cambiar de contraseña maestra: la aplicación { #pour-changer-de-mot-de-passe-maitre-lapplication }

1. Desbloquee su bóveda y abra **Générateur** (*Generador*) en la barra de la izquierda
   (++ctrl+g++).
2. Elija el modo **Phrase de passe**.
3. Ajuste el **Nombre de mots (3 à 32)** (*Número de palabras (3 a 32)*), el **Séparateur**
   (*Separador*), los **Chiffres ajoutés (0 à 4)** (*Cifras añadidas (0 a 4)*) y, si lo desea,
   **Majuscule au début de chaque mot** (*Mayúscula al principio de cada palabra*).
4. Haga clic en **Générer** (*Generar*) hasta obtener una frase que crea poder recordar. No la
   modifique a mano: le quitaría aleatoriedad.
5. Vaya a Réglages › Sécurité › Mot de passe maître (*Ajustes › Seguridad › Contraseña
   maestra*), introduzca la **Mot de passe actuel** (*Contraseña actual*), la nueva frase y su
   **Confirmation** (*Confirmación*), y después haga clic en **Changer le mot de passe**
   (*Cambiar la contraseña*).

![Generador de Hirzla en modo frase de contraseña, con el indicador de entropía](/assets/captures/generateur-phrase-de-passe-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Generador de Hirzla en modo frase de contraseña, con el indicador de entropía](/assets/captures/generateur-phrase-de-passe-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Cambiar la contraseña maestra no vuelve a cifrar sus secretos: el núcleo vuelve a sellar la clave
de la bóveda con la nueva contraseña, y la anterior ya no desbloquea la bóveda.

## Recordarla { #le-retenir }

- Escríbala varias veces al día durante la primera semana: bloquee la bóveda (++ctrl+l++) y
  vuelva a desbloquearla.
- Imagine una escena que relacione las palabras en su orden.
- Guarde una copia provisional en papel en un lugar seguro y destrúyala cuando ya la sepa, una
  vez creado el kit de recuperación.

## Prever el olvido: el kit de recuperación { #prevoir-loubli-le-kit-de-recouvrement }

Nadie puede restablecer su contraseña maestra: no se almacena en ninguna parte, y el modo Self no
tiene servidor. El **kit de recuperación** es el único recurso.

El kit divide una clave de emergencia en varios fragmentos (archivos `.hirzla-part`); un número
mínimo de ellos desbloquea la bóveda y obliga a definir una nueva contraseña maestra. Al crear la
bóveda, Hirzla propone 3 fragmentos, de los cuales bastan 2; en Réglages › Sécurité › Kit de
recouvrement (*Ajustes › Seguridad › Kit de recuperación*), usted elige de 2 a 16 fragmentos.

Entregue cada fragmento a una persona o un lugar distinto (memoria USB, caja fuerte para papel) y
después borre los archivos de la carpeta donde Hirzla los escribió. Detalles:
[Kit de recuperación y contraseña maestra](../utiliser/recouvrement.md).

## ¿Y Windows Hello, Touch ID o una llave FIDO2? { #et-windows-hello-touch-id-une-cle-fido2 }

Estos métodos desbloquean la bóveda más rápido en el día a día, pero **no sustituyen** a la
contraseña maestra: esta sigue siendo siempre válida, y es la protección de una copia del
archivo. Windows Hello y Touch ID se basan en algoritmos clásicos y están desactivados por
defecto. Consulte [Bloquear y desbloquear](../utiliser/deverrouillage.md).

## Consulte también { #voir-aussi }

- [Criptografía poscuántica](../securite/cryptographie.md), para el detalle de Argon2id
- [Modelo de amenazas y límites](../securite/modele-de-menace.md)
