---
title: "Cómo crear una contraseña maestra segura"
h1: "¿Cómo crear una contraseña maestra segura?"
description: "Longitud, frase de contraseña aleatoria, entropía, Argon2id, kit de recuperación: cómo elegir la contraseña maestra de su gestor de contraseñas."
answer: "Una buena contraseña maestra es larga, aleatoria, no se usa en ningún otro sitio y se puede memorizar: una frase de contraseña de 6 a 7 palabras sacadas de una lista de 2048 palabras da entre 66 y 77 bits de entropía. Compleméntela con un kit de recuperación, porque nadie podrá restablecerla."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 3
translationOf: creer-un-mot-de-passe-maitre
productLinks:
  - href: "/es/generador-de-contrasenas/"
    label: "Generador de contraseñas y de frases de contraseña"
  - href: "/es/seguridad/"
    label: "Argon2id y el cifrado de la bóveda Hirzla"
  - href: "/es/gestor-de-contrasenas-de-codigo-abierto/"
    label: "Hirzla, gestor de contraseñas de código abierto"
related:
  - es/frase-de-contrasena-o-contrasena
  - es/donde-guardar-las-contrasenas
  - es/elegir-un-gestor-de-contrasenas
sources:
  - label: "CNIL, Contraseñas: recomendaciones para controlar su seguridad (2022, en francés)"
    href: "https://www.cnil.fr/fr/mots-de-passe-une-nouvelle-recommandation-pour-maitriser-sa-securite"
  - label: "ANSSI, Recomendaciones sobre la autenticación multifactor y las contraseñas (2021, en francés)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "NIST SP 800-63B, Digital Identity Guidelines: Authentication (en inglés)"
    href: "https://pages.nist.gov/800-63-4/sp800-63b.html"
  - label: "RFC 9106, Argon2 Memory-Hard Function for Password Hashing (en inglés)"
    href: "https://www.rfc-editor.org/rfc/rfc9106"
  - label: "EFF, Dice-Generated Passphrases (lista de 7776 palabras, en inglés)"
    href: "https://www.eff.org/dice"
---

## Por qué la contraseña maestra es diferente

La contraseña maestra es el único secreto que su gestor no puede guardar por usted: protege todos los demás. Tiene tres particularidades que cambian la forma de elegirla.

- **Protege una copia que puede ser robada.** Si alguien copia el archivo de su bóveda, puede probar contraseñas en su propia máquina, sin límite de intentos ni bloqueo de la cuenta. La contraseña maestra debe resistir, por tanto, un ataque sin conexión, no solo unos pocos intentos en una página de inicio de sesión.
- **Tiene que recordarla.** No puede guardarse en el gestor que ella misma abre.
- **No se puede restablecer.** En un gestor cifrado de extremo a extremo, nadie tiene con qué recuperarla. Un olvido sin medio de recuperación supone la pérdida de todos los secretos.

La CNIL (la autoridad francesa de protección de datos) fija en unos 80 bits de entropía el nivel mínimo de una contraseña utilizada sola, sin limitación de intentos. Es una buena referencia para una contraseña maestra.

## Cuentan la longitud y el azar, no la complejidad aparente

Lo que hace que una contraseña sea difícil de adivinar es el número de posibilidades entre las que se ha sacado, no su aspecto. `P@ssw0rd!` parece complicada, pero las sustituciones de este tipo son las primeras que prueban las herramientas de ataque.

Ese número de posibilidades se mide en bits de [entropía](/es/glosario/#entropie): una contraseña de *n* bits se ha sacado entre 2*ⁿ* posibilidades, y cada bit adicional duplica el trabajo del atacante. Este cálculo solo vale para una elección **al azar** (dados, generador). Una contraseña que usted mismo inventa sigue hábitos humanos previsibles y vale mucho menos de lo que su longitud hace pensar.

El NIST, en SP 800-63B, llegó a la misma conclusión para los sitios: les pide aceptar contraseñas largas (al menos 64 caracteres) y dejar de imponer reglas de composición («al menos una mayúscula, una cifra…»).

## La frase de contraseña: el mejor compromiso

Para un secreto que hay que recordar, una [frase de contraseña](/es/glosario/#phrase-de-passe) de palabras sacadas al azar es la solución más práctica. Cada palabra aporta un número fijo de bits, que depende del tamaño de la lista:

| Lista | Bits por palabra | 5 palabras | 6 palabras | 7 palabras | 8 palabras |
| --- | --- | --- | --- | --- | --- |
| 2048 palabras (lista francesa de BIP-39) | 11 | 55 bits | 66 bits | 77 bits | 88 bits |
| 7776 palabras (lista de la EFF, en inglés) | 12,9 | 64,6 bits | 77,5 bits | 90,5 bits | 103,4 bits |

Una frase como `marbre ruche tunnel girafe ozone cumuler` (palabras de la lista francesa; ejemplo que no debe reutilizar) se recuerda en pocos días y se teclea sin dudar. Con una lista de 2048 palabras, 7 palabras dan 77 bits, cerca de la referencia de 80 bits de la CNIL, que por cierto menciona la frase de contraseña de al menos 7 palabras como opción. 8 palabras la superan.

Dos condiciones son indispensables:

1. **Las palabras deben sacarse al azar**, con un generador o con dados. Una frase que usted compone («el gato de mi abuela duerme») es una cita, no un sorteo, y su entropía es muy inferior.
2. **No retoque el resultado** para hacerlo más bonito. Descartar las palabras que no le gustan reduce la lista y, por tanto, la entropía.

El [generador de contraseñas](/es/generador-de-contrasenas/) saca frases de contraseña de la lista francesa de 2048 palabras, sin tildes. Para comparar en detalle frases y contraseñas aleatorias, consulte [frase de contraseña o contraseña: ¿qué elegir?](/es/guias/frase-de-contrasena-o-contrasena/).

## ¿Y una contraseña aleatoria de caracteres?

Una contraseña de caracteres sacados al azar es igual de sólida, pero más difícil de recordar. Con los 94 caracteres imprimibles de ASCII, cada carácter aporta 6,55 bits: 12 caracteres dan 78,7 bits, 16 caracteres 104,9 bits. Es una buena opción para las contraseñas que el gestor recuerda por usted, menos para la que debe teclear de memoria cada día, a veces en otro teclado.

## Lo que aporta Argon2id

Argon2id no hace sólida una contraseña débil; hace que cada intento sea más caro. Es una función de derivación de claves, descrita en la RFC 9106, que transforma la contraseña maestra en una clave de cifrado consumiendo deliberadamente mucha memoria y tiempo. Un atacante que prueba miles de millones de contraseñas por segundo contra un simple hash solo prueba una pequeña fracción contra un Argon2id bien configurado, y la necesidad de memoria limita el interés de las tarjetas gráficas y los circuitos especializados.

El orden de magnitud lo sigue marcando la entropía. La tabla siguiente da el tiempo medio para encontrar una frase de contraseña (la mitad de las posibilidades) con dos hipótesis de velocidad de ataque, elegidas a modo de ilustración y no medidas:

| Frase (lista de 2048 palabras) | Entropía | A 10 000 intentos por segundo | A 1 millón de intentos por segundo |
| --- | --- | --- | --- |
| 4 palabras | 44 bits | unos 28 años | unos 3 meses |
| 5 palabras | 55 bits | unos 57 000 años | unos 570 años |
| 6 palabras | 66 bits | unos 117 millones de años | unos 1,2 millones de años |
| 7 palabras | 77 bits | unos 240 000 millones de años | unos 2400 millones de años |

Cada palabra añadida multiplica el tiempo por 2048. Argon2id actúa sobre la velocidad de los intentos; la longitud actúa sobre el número de intentos. Ambos se combinan, pero solo la longitud depende de usted.

## No reutilizarla nunca

Su contraseña maestra no debe servir en ningún otro sitio, ni siquiera en una variante. Si ya la utilizó en un sitio, quizá figure en una filtración, y las listas de contraseñas filtradas son las primeras que prueba un atacante. No se la envíe a nadie, no la teclee en un equipo que no sea suyo y no la apunte en un archivo.

No es necesario cambiarla con regularidad: la CNIL y el NIST han abandonado la renovación periódica para las cuentas corrientes. Cámbiela si cree que alguien la ha visto o que la ha tecleado en un equipo poco fiable.

## Prever el olvido: el kit de recuperación

Una contraseña maestra sólida y que no se puede restablecer exige una salida de emergencia, preparada antes de necesitarla. Dos soluciones:

- **Un [kit de recuperación](/es/glosario/#kit-de-recouvrement) repartido en fragmentos**, si su gestor lo ofrece: una clave de emergencia dividida en fragmentos confiados a personas de confianza, de los que basta un número elegido para volver a abrir la bóveda.
- **Una copia en papel** de la contraseña maestra, guardada en un lugar seguro, lejos de sus dispositivos.

Durante las primeras semanas, teclee su nueva frase de contraseña cada día en lugar de usar un atajo: así es como se fija en la memoria.

## Windows Hello, Touch ID, llave FIDO2: una comodidad, no un sustituto

El desbloqueo por huella, rostro o llave de seguridad evita volver a teclear la contraseña maestra, pero no la sustituye. En la mayoría de los gestores, la contraseña maestra sigue siendo válida y es ella la que protege una copia robada del archivo. Por tanto, debe seguir siendo igual de sólida, aunque la teclee menos a menudo. El riesgo de un desbloqueo frecuente por huella es precisamente olvidar la contraseña maestra: es entonces cuando el kit de recuperación cobra todo su sentido.

## Lo que hace Hirzla

Hirzla aplica estos principios, con algunas decisiones que conviene conocer.

- **Longitud mínima.** La aplicación pide una contraseña maestra de al menos 12 caracteres. Es un mínimo, no un objetivo: aspire a una frase de contraseña de 7 palabras o más.
- **Argon2id.** La contraseña maestra se deriva con Argon2id con al menos 64 MiB de memoria y 3 pasadas; los parámetros se calibran en su equipo al crear la bóveda, lo que lleva unos segundos.
- **Generador.** El generador integrado, cuyo sorteo realiza el núcleo, ofrece un modo frase de contraseña con la lista francesa de 2048 palabras (11 bits por palabra) y muestra la entropía obtenida.
- **Recuperación.** El kit de recuperación divide una clave de emergencia en 2 a 16 fragmentos, con el umbral que usted elija. Sin contraseña maestra y sin kit, la bóveda es definitivamente ilegible.
- **Desbloqueo por hardware.** Una llave FIDO2 con la extensión `hmac-secret`, Windows Hello o Touch ID pueden abrir la bóveda; la contraseña maestra sigue siendo siempre válida. Windows Hello y Touch ID están desactivados por defecto, porque se basan en una criptografía clásica que un futuro ordenador cuántico podría atacar; su activación pasa por una advertencia.

La documentación describe [la creación del kit de recuperación](https://docs.hirzla.fr/es/utiliser/recouvrement/) y [el desbloqueo con Windows Hello, Touch ID o una llave FIDO2](https://docs.hirzla.fr/es/utiliser/deverrouillage/). La página [seguridad de Hirzla](/es/seguridad/) detalla la derivación y el cifrado de la bóveda.

## En resumen

- Saque una frase de contraseña al azar: 7 palabras o más de una lista de 2048 palabras, 6 o más de una lista de 7776 palabras.
- No la componga usted mismo, no retoque el resultado, no la reutilice en ningún sitio.
- Argon2id ralentiza los intentos; la longitud sigue siendo su verdadera protección.
- Prepare un kit de recuperación o una copia en papel guardada aparte.
- El desbloqueo por huella o por llave es una comodidad; mantenga la contraseña maestra en la memoria.
