---
title: "Cómo elegir un gestor de contraseñas"
h1: "¿Cómo elegir un gestor de contraseñas?"
description: "Criterios para elegir un gestor de contraseñas: código abierto, local o en la nube, sincronización, uso compartido, auditorías, plataformas, precio."
answer: "Elija un gestor de contraseñas según su amenaza y sus usos: dónde se guardan los secretos, quién tiene las claves, en qué dispositivos los necesita, si los comparte con otras personas y si el código y las auditorías son públicos. Ninguna herramienta gana en todos los criterios; la buena es aquella cuyos límites no le molestan."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 1
translationOf: choisir-un-gestionnaire-de-mots-de-passe
productLinks:
  - href: "/es/gestor-de-contrasenas-de-codigo-abierto/"
    label: "Hirzla, gestor de contraseñas de código abierto"
  - href: "/es/comparativa/"
    label: "Comparativa de gestores de contraseñas"
  - href: "/es/gestor-de-contrasenas-sin-conexion/"
    label: "Una bóveda que funciona sin conexión"
  - href: "/es/servidor/"
    label: "El modo Servidor autoalojado"
related:
  - es/donde-guardar-las-contrasenas
  - es/crear-una-contrasena-maestra
  - es/compartir-contrasenas-en-equipo
sources:
  - label: "ANSSI, Recomendaciones sobre la autenticación multifactor y las contraseñas (2021, en francés)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "CNIL, Contraseñas: recomendaciones para controlar su seguridad (2022, en francés)"
    href: "https://www.cnil.fr/fr/mots-de-passe-une-nouvelle-recommandation-pour-maitriser-sa-securite"
  - label: "Cybermalveillance.gouv.fr, ¿Por qué y cómo gestionar bien las contraseñas? (en francés)"
    href: "https://www.cybermalveillance.gouv.fr/tous-nos-contenus/bonnes-pratiques/mots-de-passe"
  - label: "NIST SP 800-63B, Digital Identity Guidelines: Authentication (en inglés)"
    href: "https://pages.nist.gov/800-63-4/sp800-63b.html"
---

## ¿Por qué utilizar un gestor de contraseñas?

Un gestor de contraseñas permite tener una contraseña larga, aleatoria y distinta para cada servicio sin tener que recordarlas. Es la única forma realista de no reutilizar nunca una contraseña, y la reutilización es lo que convierte la filtración de un sitio en el compromiso de todas sus cuentas.

La ANSSI (la agencia nacional de ciberseguridad de Francia) recomienda explícitamente «utilizar una bóveda de contraseñas» en sus recomendaciones sobre la autenticación. Cybermalveillance.gouv.fr, el servicio público francés de asistencia frente a los ciberataques, también lo aconseja, en lugar de apuntar las contraseñas o guardarlas en un archivo sin protección. El NIST, en su publicación SP 800-63B, pide a los sitios que acepten los gestores de contraseñas y la acción de pegar.

La pregunta no es, por tanto, «¿hace falta un gestor?», sino «¿cuál, y para qué uso?».

## Empezar por su modelo de amenazas

El gestor adecuado depende de aquello contra lo que quiera protegerse. Antes de comparar funciones, responda a cuatro preguntas:

1. **¿Quién podría querer sus contraseñas?** Un ladrón oportunista, un programa malicioso en su equipo, un atacante que apunta a su empresa, un proveedor de alojamiento que resultara comprometido.
2. **¿Dónde debe utilizarlas?** Un solo ordenador, varios ordenadores, un teléfono, un equipo sin acceso a Internet.
3. **¿Con quién las comparte?** Con nadie, con su familia, con un equipo, con proveedores externos.
4. **¿Qué sería lo más grave?** Una filtración (alguien lee sus secretos) o una pérdida (usted ya no puede acceder a ellos).

Una persona sola con un ordenador no tiene las mismas necesidades que un equipo de operaciones que comparte accesos de administración. Los criterios que siguen pesan de forma distinta según sus respuestas.

## Local o en la nube: ¿dónde están sus secretos?

Es el primer criterio, porque determina quién tiene una copia de sus datos cifrados. Existen tres grandes arquitecturas:

| Arquitectura | Dónde está la base cifrada | Ventaja | Punto de atención |
| --- | --- | --- | --- |
| Local | Un archivo en su equipo | Ningún tercero tiene una copia; funciona sin red | Copia de seguridad y sincronización a su cargo |
| Servicio en línea (nube) | En los servidores del proveedor, y en caché en sus dispositivos | Sincronización y acceso desde cualquier lugar, sin esfuerzo | Depende del proveedor y de su infraestructura |
| Autoalojado | En un servidor de su organización | Sincronización y uso compartido sin terceros externos | Un servidor que instalar y mantener |

En los tres casos, un buen gestor cifra los secretos **en el dispositivo** antes de cualquier envío, con una clave derivada de su contraseña maestra: es el [cifrado de extremo a extremo](/es/glosario/#chiffrement-de-bout-en-bout). Compruébelo en la documentación técnica, no solo en la página de inicio. Un servicio que puede «restablecer» su contraseña maestra y devolverle sus datos tiene, de una forma u otra, con qué descifrarlos.

## Sincronización y dispositivos

La sincronización suele ser el criterio que decide en la práctica. Hágase tres preguntas:

- **¿Qué plataformas?** Windows, macOS, Linux, Android, iOS. Compruebe las versiones mínimas y, en macOS, los procesadores compatibles.
- **¿Cómo se sincroniza?** Mediante el servicio del proveedor, mediante su propio servidor o copiando un archivo (carpeta sincronizada, memoria USB).
- **¿Qué ocurre sin conexión?** Un buen gestor conserva una copia local utilizable sin red y fusiona los cambios al volver.

## Extensión de navegador y autocompletado

La extensión de navegador evita copiar y pegar las contraseñas, pero también es una superficie de ataque. Fíjese en cómo decide rellenar un campo:

- **¿Autocompletado a petición o automático?** El autocompletado automático al cargar la página es más cómodo, pero más expuesto: una página trampa o un campo invisible puede recibir una contraseña sin que usted lo vea.
- **Coincidencia de la dirección.** Una extensión que comprueba el origen exacto (host y `https`) protege mejor contra el phishing que una coincidencia aproximada con el nombre de dominio.
- **Distribución.** Una extensión publicada en las tiendas de los navegadores se instala y se actualiza con sencillez; una instalación manual requiere más pasos.

## Uso compartido

Si tiene que compartir contraseñas, el gestor debe permitirlo sin exponer los secretos en claro. Compruebe que el uso compartido sigue cifrado de extremo a extremo, que existen roles (solo lectura, escritura, administración), que se puede retirar un acceso y que un registro indica quién hizo qué. La guía [compartir contraseñas en equipo sin exponerlas](/es/guias/compartir-contrasenas-en-equipo/) detalla estos principios.

## Transparencia: código abierto y auditorías

Un gestor de contraseñas le pide una confianza total; la transparencia permite verificarla en lugar de suponerla. Cuentan tres elementos:

- **¿Es público el código?** Un código fuente abierto permite a cualquiera verificar el cifrado, la ausencia de telemetría y el comportamiento real del software. No garantiza la ausencia de vulnerabilidades, pero permite buscarlas.
- **¿Hay auditorías externas publicadas?** Una auditoría realizada por una empresa independiente, con un informe público, es una señal fuerte. Fíjese en la fecha y el alcance: una auditoría de hace cinco años sobre otra versión dice poco hoy.
- **¿Son estándar los algoritmos?** Desconfíe de cualquier «criptografía propietaria». Busque primitivas publicadas y reconocidas: AES-256-GCM para el cifrado, [Argon2id](/es/glosario/#argon2id) o un equivalente para derivar la clave a partir de la contraseña maestra.

Fíjese también en la cadena de distribución: sumas de comprobación publicadas, instaladores firmados, atestación de procedencia, lista de materiales de software (SBOM).

## Precio y continuidad

El precio cuenta menos que la continuidad de sus datos. Gratuito, suscripción o licencia: pregúntese sobre todo qué ocurre si el proveedor desaparece o cambia sus condiciones. ¿Puede exportar sus secretos en un formato abierto? ¿Sigue funcionando el software sin el servicio del proveedor? Un formato documentado y una función de importación y exportación son su seguro.

## Recuperación en caso de olvido

Un gestor bien diseñado no puede recuperar su contraseña maestra por usted. Por eso debe ofrecer una salida que usted controle: un kit o una clave de recuperación, idealmente repartible entre varias personas de confianza. Compruebe que existe antes de guardar en él sus secretos. Consulte [crear una contraseña maestra sólida](/es/guias/crear-una-contrasena-maestra/).

## Lista de comprobación

Esta tabla resume las preguntas que conviene plantear a cada gestor que esté considerando.

| Criterio | Pregunta que hacer | Por qué |
| --- | --- | --- |
| Cifrado de extremo a extremo | ¿Se cifran los secretos en el dispositivo antes de cualquier envío? | Si no, el proveedor de alojamiento puede leerlos |
| Derivación de la contraseña maestra | ¿Qué algoritmo (Argon2id, scrypt, PBKDF2) y con qué parámetros? | Ralentiza los intentos sobre una copia robada |
| Código fuente | ¿Es público y con licencia libre? | Verificable por otros además del proveedor |
| Auditorías | ¿Se ha publicado una auditoría externa reciente? | Mirada independiente |
| Almacenamiento | ¿Local, en la nube o autoalojado? | Quién tiene una copia |
| Sin conexión | ¿Funciona sin red? | Disponibilidad, equipos aislados |
| Plataformas | ¿Son compatibles sus sistemas y sus teléfonos? | Uso diario |
| Extensión | ¿Autocompletado a petición, en el origen exacto? | Phishing, páginas trampa |
| Uso compartido | ¿Roles, revocación, registro? | Trabajo en equipo |
| Recuperación | ¿Qué salida si olvida la contraseña maestra? | Si no, pérdida definitiva |
| Importación y exportación | ¿Formatos abiertos (CSV, KDBX)? | Cambiar de herramienta algún día |
| Telemetría | ¿Envía el software datos al proveedor? | Confidencialidad |

## Dónde se sitúa Hirzla

Hirzla es un gestor de contraseñas libre (AGPL-3.0) y gratuito para Windows, macOS (chip de Apple) y Linux. Cubre bien algunos criterios de esta guía y otros todavía no; estas son las dos columnas.

**Lo que Hirzla hace:**

- Bóveda local cifrada, sin cuenta ni telemetría, utilizable [completamente sin conexión](/es/gestor-de-contrasenas-sin-conexion/) (modo Self).
- Sincronización y uso compartido mediante un servidor que usted mismo aloja, `hirzlad`, que no puede desellar ningún secreto ([modo Servidor](/es/servidor/)).
- Contraseña maestra derivada con Argon2id (64 MiB de memoria como mínimo, calibrado en cada equipo), cifrado AES-256-GCM, intercambios de claves híbridos clásicos y [poscuánticos](/es/poscuantico/).
- Código completo publicado, primitivas procedentes de bibliotecas auditadas, kit de recuperación repartido en partes, importación de KeePass (KDBX 3.1 y 4) y CSV.
- Extensión para Firefox y Chromium que rellena a petición, en el origen exacto.

**Lo que Hirzla no hace hoy:**

- Las aplicaciones móviles para Android e iOS están en desarrollo, todavía no publicadas.
- La extensión no está en las tiendas de los navegadores: se instala a mano.
- Sin interfaz web ni servicio alojado por el editor.
- Ninguna auditoría externa independiente publicada hasta la fecha. Hirzla está diseñado según las recomendaciones de la ANSSI. Ni certificado ni cualificado hasta la fecha.
- Los instaladores no están firmados con Authenticode ni por Apple: Windows y macOS muestran una advertencia durante la instalación.
- La interfaz de la aplicación solo está disponible en francés por ahora.

Si necesita un teléfono desde hoy, Hirzla todavía no responde a su necesidad. Si busca una bóveda local o autoalojada, sin depender de un servicio en línea, merece la pena compararlo con los demás. La [comparativa de gestores de contraseñas](/es/comparativa/) enfrenta Hirzla a otras herramientas, y la página [Hirzla, gestor de código abierto](/es/gestor-de-contrasenas-de-codigo-abierto/) detalla lo que contiene.

## ¿Y después?

Una vez elegida la herramienta, quedan dos decisiones: dónde guardar la base y sus copias de seguridad, y qué contraseña maestra elegir. Las guías [dónde guardar las contraseñas de forma segura](/es/guias/donde-guardar-las-contrasenas/) y [crear una contraseña maestra sólida](/es/guias/crear-una-contrasena-maestra/) responden a ello. Para instalar Hirzla, la documentación describe [la instalación en cada sistema](https://docs.hirzla.fr/es/installer/).
