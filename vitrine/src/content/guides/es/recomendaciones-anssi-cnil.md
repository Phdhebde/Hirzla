---
title: Contraseñas, recomendaciones de ANSSI y CNIL
h1: ¿Qué recomiendan la ANSSI y la CNIL para las contraseñas?
description: "Recomendaciones francesas sobre contraseñas: ANSSI (guía de autenticación 2021, higiene informática) y CNIL (deliberación 2022-100), resumidas."
answer: La CNIL fija desde 2022 un nivel mínimo equivalente a 80 bits de entropía para una contraseña sola, por ejemplo 12 caracteres de cuatro tipos o una frase de 7 palabras, y ya no exige renovación periódica para las cuentas corrientes. La ANSSI recomienda la autenticación multifactor, una contraseña distinta para cada servicio y el uso de una bóveda de contraseñas.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 10
translationOf: recommandations-anssi-cnil
productLinks:
  - href: /es/seguridad/
    label: Cómo protege Hirzla sus secretos
  - href: /es/generador-de-contrasenas/
    label: Generador de contraseñas y de frases de contraseña
  - href: /es/empresas/
    label: Desplegar Hirzla en una organización
related:
  - es/crear-una-contrasena-maestra
  - es/frase-de-contrasena-o-contrasena
  - es/despues-de-una-filtracion-de-contrasenas
sources:
  - label: CNIL, Deliberación n.º 2022-100 de 21 de julio de 2022 por la que se adopta una recomendación sobre las contraseñas y otros secretos compartidos (PDF, en francés)
    href: https://www.cnil.fr/sites/default/files/atoms/files/deliberation-2022-100-du-21-juillet-2022_recommandation-aux-mots-de-passe.pdf
  - label: CNIL, Contraseñas, recomendaciones para controlar su seguridad (en francés)
    href: https://www.cnil.fr/fr/mots-de-passe-recommandations-pour-maitriser-sa-securite
  - label: ANSSI, Recomendaciones sobre la autenticación multifactor y las contraseñas (ANSSI-PG-078, versión 2.0 de 8 de octubre de 2021, en francés)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
  - label: ANSSI, Guía de higiene informática, reforzar la seguridad del sistema de información en 42 medidas (versión 2.0, septiembre de 2017, en francés)
    href: https://messervices.cyber.gouv.fr/documents-guides/guide_hygiene_informatique_anssi.pdf
  - label: ANSSI, Dictamen sobre la migración a la criptografía poscuántica (seguimiento 2023, en francés)
    href: https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf
---

En Francia, dos instituciones publican recomendaciones de referencia sobre las contraseñas: la **ANSSI**, la agencia nacional de ciberseguridad de Francia (Agence nationale de la sécurité des systèmes d’information), y la **CNIL**, la autoridad francesa de protección de datos personales. Sus textos, en francés, son largos y se dirigen ante todo a las organizaciones. Esta guía resume lo esencial, con remisiones precisas a los textos oficiales. Las referencias y los enlaces se comprobaron el 12 de diciembre de 2026.

Este resumen no sustituye a los textos: en caso de duda, prevalece la versión oficial.

## ¿Cuáles son los textos de referencia?

Tres documentos cubren lo esencial del tema. No tienen carácter obligatorio por sí mismos, pero describen el estado de la técnica en el que se apoyan las autoridades.

| Texto | Autor | Versión | Destinatarios |
| --- | --- | --- | --- |
| [Recomendaciones sobre la autenticación multifactor y las contraseñas](https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf) (ANSSI-PG-078, en francés) | ANSSI, con la contribución de la CNIL | 2.0, 8 de octubre de 2021 | Desarrolladores, administradores, responsables de seguridad, direcciones de sistemas de información, usuarios |
| [Deliberación n.º 2022-100 de 21 de julio de 2022](https://www.cnil.fr/sites/default/files/atoms/files/deliberation-2022-100-du-21-juillet-2022_recommandation-aux-mots-de-passe.pdf) (en francés), recomendación sobre las contraseñas y otros secretos compartidos | CNIL | Deroga la deliberación 2017-012 | Organizaciones que tratan datos personales |
| [Guía de higiene informática](https://messervices.cyber.gouv.fr/documents-guides/guide_hygiene_informatique_anssi.pdf) (en francés), 42 medidas | ANSSI | 2.0, septiembre de 2017 | Entidades con una dirección de sistemas de información o un responsable de seguridad |

La CNIL también presenta su recomendación de forma más accesible en su artículo [Contraseñas, recomendaciones para controlar su seguridad](https://www.cnil.fr/fr/mots-de-passe-recommandations-pour-maitriser-sa-securite) (en francés).

## ¿Qué dice la recomendación de la CNIL?

La CNIL razona en términos de **entropía**, es decir, de cantidad de azar, más que de longitud fija. Define tres casos, según las protecciones que rodean a la contraseña. Los niveles indicados son mínimos: según los riesgos, puede ser necesario un nivel más alto.

| Caso | Entropía mínima | Ejemplos que da la CNIL |
| --- | --- | --- |
| 1. Contraseña sola | 80 bits | 12 caracteres con mayúsculas, minúsculas, cifras y caracteres especiales (entre al menos 37); o 14 caracteres con mayúsculas, minúsculas y cifras; o una frase de contraseña de al menos 7 palabras en francés |
| 2. Contraseña y restricción de acceso a la cuenta | 50 bits | 8 caracteres de 3 categorías de 4; o 5 palabras en francés; o 16 cifras, con temporización, limitación de intentos, captcha o bloqueo tras 10 fallos como máximo |
| 3. Código de desbloqueo de un dispositivo en poder de la persona | 13 bits | Al menos 4 cifras, bloqueo tras 3 fallos como máximo |

Los demás puntos importantes de la deliberación:

- **Ninguna renovación periódica impuesta** al conjunto de los usuarios; sigue siendo necesaria para las cuentas con privilegios (cuentas de administración), con una periodicidad definida según los riesgos.
- **No prohibir copiar y pegar** en los campos de contraseña, «con el fin de fomentar el uso de los gestores de contraseñas y mejorar la accesibilidad digital».
- **Nunca almacenar en claro**: una contraseña conservada para su verificación debe transformarse mediante una función criptográfica especializada, no reversible y segura.
- **Ningún envío en claro** por correo electrónico; solo deberían comunicarse contraseñas temporales o de un solo uso.
- **Tamaño máximo razonable**: al menos 50 caracteres para los casos 1 y 2, por ejemplo unos cientos.
- **En caso de compromiso**, informar sin demora a las personas y permitirles cambiar de inmediato su contraseña, recomendándoles que cambien también la de los demás servicios en los que la hayan reutilizado.
- **Concienciación**: las formaciones pueden fomentar con provecho el uso de gestores de contraseñas, con una contraseña maestra fuerte, de una complejidad superior a los mínimos de la recomendación, y una copia de seguridad regular de la base.

La deliberación precisa también que ciertos tratamientos, entre ellos la provisión de un gestor de contraseñas o de un servicio de correo electrónico, requieren medidas más exigentes que estos mínimos, por ejemplo la autenticación multifactor.

## ¿Qué dice la guía de la ANSSI sobre la autenticación?

La guía ANSSI-PG-078 abarca toda la autenticación, no solo las contraseñas. Su primera recomendación (R1) es **dar prioridad a la autenticación multifactor**. Para las propias contraseñas, propone longitudes mínimas según la sensibilidad, para un juego de unos 90 caracteres:

| Sensibilidad | Longitud mínima | Equivalente en bits |
| --- | --- | --- |
| Baja a media | De 9 a 11 caracteres | 65 |
| Media a alta | De 12 a 14 caracteres | 85 |
| Alta a muy alta | 15 caracteres o más | 100 |

Para las contraseñas que no tienen que memorizarse, la guía recomienda una longitud «muy grande (superior a 20 caracteres, por ejemplo)». En los contextos de sensibilidad alta a muy alta, recomienda la autenticación multifactor.

Las recomendaciones más útiles en el día a día:

- **R8**: no utilizar el SMS como medio de recepción de un factor de autenticación.
- **R22**: no imponer una longitud máxima, para permitir las frases de contraseña.
- **R24 y R25**: ninguna caducidad por defecto para las cuentas no sensibles si las contraseñas son robustas; una caducidad para las cuentas con privilegios, por ejemplo de entre 1 y 3 años.
- **R26**: en caso de compromiso sospechado o confirmado, renovar inmediatamente todas las contraseñas afectadas, «del orden de un día».
- **R29**: conservar las contraseñas con una función de derivación «memory-hard» como scrypt o Argon2 (en su defecto, PBKDF2).
- **R31**: que los responsables del sistema de información pongan una bóveda de contraseñas a disposición de los usuarios y los formen.
- **R32 a R37**, destinadas a los usuarios: contraseñas robustas, una contraseña distinta para cada servicio, uso de una bóveda de contraseñas, ninguna contraseña apuntada debajo del teclado ni enviada por correo electrónico, protección reforzada del correo, ninguna información personal en la contraseña.

La guía recuerda también los límites de una bóveda: no impide el phishing y sigue siendo vulnerable a los programas maliciosos del equipo. Y advierte contra los archivos ofimáticos protegidos con contraseña, que «deben proscribirse» como sustituto.

## ¿Qué dice la guía de higiene informática?

La guía de higiene informática de la ANSSI dedica cuatro de sus 42 medidas a la autenticación:

- **Medida 10**: definir y verificar reglas de elección y de dimensionamiento de las contraseñas, concienciando en particular sobre la reutilización entre correos personales y profesionales.
- **Medida 11**: proteger las contraseñas almacenadas, empezando «en primer lugar» por el uso de una bóveda digital y el cifrado; la contraseña de la bóveda debe ser robusta y memorizada.
- **Medida 12**: cambiar los elementos de autenticación por defecto de los equipos y servicios.
- **Medida 13**: dar prioridad, cuando sea posible, a una autenticación fuerte de dos factores.

Esta guía data de 2017. Sobre las longitudes y la caducidad, la guía de autenticación de 2021 y la recomendación de la CNIL de 2022 son más recientes y más detalladas.

## ¿Qué conclusiones sacar para usted?

Las dos instituciones coinciden en cinco puntos, aplicables por cualquiera:

1. **Una contraseña distinta para cada servicio.**
2. **Contraseñas largas y aleatorias**, o frases de contraseña de varias palabras sacadas al azar (consulte [frase de contraseña o contraseña](/es/guias/frase-de-contrasena-o-contrasena/)).
3. **Un gestor de contraseñas** para recordarlas, protegido por una contraseña maestra fuerte (consulte [crear una contraseña maestra](/es/guias/crear-una-contrasena-maestra/)).
4. **La autenticación de dos factores** en las cuentas importantes, empezando por el correo electrónico, y preferiblemente sin SMS.
5. **Un cambio inmediato en caso de compromiso**, en lugar de un cambio periódico sistemático.

## ¿Cómo se sitúa Hirzla frente a estas recomendaciones?

Hirzla está diseñado según las recomendaciones de la ANSSI. Ni certificado ni cualificado hasta la fecha. Se está preparando un expediente de evaluación CSPN (la certificación de seguridad de primer nivel de la ANSSI); no se ha obtenido ninguna evaluación.

La recomendación de la CNIL se dirige a las organizaciones que **verifican** contraseñas para autenticar a sus usuarios. Un gestor de contraseñas no la «cumple» como tal: ayuda a sus usuarios, y a las organizaciones que lo despliegan, a seguir las buenas prácticas que describe. Así es como lo hace, en concreto:

| Recomendación | Lo que hace Hirzla |
| --- | --- |
| Una contraseña distinta para cada servicio (ANSSI R33, R34) | Generador integrado: caracteres, frases de contraseña con palabras francesas, código PIN, patrones; indicador de entropía frente a una búsqueda clásica y frente a una búsqueda cuántica |
| Bóveda de contraseñas (ANSSI R31, R34; higiene, medida 11) | Bóveda cifrada, secretos sellados hasta que se solicitan, portapapeles borrado tras una copia, bloqueo automático |
| Función memory-hard para derivar la contraseña (ANSSI R29) | Argon2id, 64 MiB como mínimo, calibrado en cada equipo, para la contraseña maestra |
| Contraseña maestra fuerte (CNIL, concienciación) | Se exigen 12 caracteres como mínimo al crearla; es un mínimo, no una garantía de 80 bits: una frase de contraseña aleatoria lo hace mejor |
| Copia de seguridad de la base (CNIL) | Kit de recuperación repartido en fragmentos y exportación cifrada de un casillero; la copia de seguridad del archivo de la bóveda corre de su cuenta en modo Self |
| No apuntar ni enviar las contraseñas (ANSSI R35) | Uso compartido cifrado de extremo a extremo por casillero, con un servidor autoalojado; ningún envío en claro |
| Renovación en caso de compromiso (ANSSI R26, CNIL) | Historial de versiones; en equipo, rotación de claves al retirar a un miembro o un dispositivo, y registro de auditoría sin valores de secretos |
| Autenticación multifactor en las cuentas (ANSSI R1) | Códigos TOTP de los sitios calculados en el núcleo; llaves de acceso (passkeys) en el navegador, ajuste desactivado por defecto |

Los límites, para ser completos:

- Hirzla no puede impedir el phishing por teléfono ni un programa malicioso instalado en el equipo, como recuerda la ANSSI para cualquier bóveda. La extensión limita el riesgo al rellenar solo en la dirección exacta registrada.
- La apertura de la bóveda en la aplicación no es multifactor: una llave de seguridad FIDO2, Windows Hello o Touch ID son métodos de apertura alternativos, y la contraseña maestra sigue siendo siempre válida por sí sola. Su robustez es, por tanto, decisiva.
- Guardar los códigos TOTP en la misma bóveda que las contraseñas es un compromiso discutido (consulte [códigos TOTP y llaves de acceso](/es/guias/totp-y-passkeys/)).

Los detalles técnicos se publican en el [expediente criptográfico de Hirzla](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md) (en francés), y la página [Seguridad](/es/seguridad/) presenta la arquitectura. Sobre la transición poscuántica, la ANSSI ha publicado un dictamen aparte, resumido en nuestra guía sobre [el ordenador cuántico y las contraseñas](/es/guias/ordenadores-cuanticos-y-contrasenas/).
