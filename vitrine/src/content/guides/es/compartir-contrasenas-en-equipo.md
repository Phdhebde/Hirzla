---
title: "Compartir contraseñas en equipo con seguridad"
h1: "¿Cómo compartir contraseñas en equipo sin exponerlas?"
description: "Compartir contraseñas en equipo sin correo ni hojas de cálculo: cifrado de extremo a extremo, mínimo privilegio, roles, revocación, rotación."
answer: "Para compartir contraseñas en equipo sin exponerlas, utilice una herramienta que las cifre de extremo a extremo para cada persona autorizada, con roles, revocación y un registro de auditoría; nunca un correo electrónico, una mensajería ni una hoja de cálculo. Cuando una persona se marche, cambie en los servicios afectados las contraseñas que haya podido leer."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 5
translationOf: partager-des-mots-de-passe-en-equipe
productLinks:
  - href: "/es/servidor/"
    label: "El modo Servidor: un servidor ciego autoalojado"
  - href: "/es/empresas/"
    label: "Hirzla para equipos y empresas"
  - href: "/es/seguridad/"
    label: "Modelo de seguridad de Hirzla"
related:
  - es/elegir-un-gestor-de-contrasenas
  - es/recomendaciones-anssi-cnil
  - es/despues-de-una-filtracion-de-contrasenas
sources:
  - label: "ANSSI, Recomendaciones sobre la autenticación multifactor y las contraseñas (2021, en francés)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "Cybermalveillance.gouv.fr, ¿Por qué y cómo gestionar bien las contraseñas? (en francés)"
    href: "https://www.cybermalveillance.gouv.fr/tous-nos-contenus/bonnes-pratiques/mots-de-passe"
  - label: "RFC 9162, Certificate Transparency Version 2.0 (árbol de Merkle, en inglés)"
    href: "https://www.rfc-editor.org/rfc/rfc9162"
  - label: "Hirzla, Roles y derechos (docs/roles.md, en francés)"
    href: "https://github.com/Phdhebde/Hirzla/blob/main/docs/roles.md"
  - label: "Hirzla, Registro de transparencia de claves (docs/transparence.md, en francés)"
    href: "https://github.com/Phdhebde/Hirzla/blob/main/docs/transparence.md"
---

## Por qué compartir es un punto débil

Compartir contraseñas suele ser el eslabón más débil de un equipo, porque se hace con prisas y con la herramienta que se tiene más a mano. Un acceso al router, a la cuenta de un proveedor o a una consola de administración acaba en un correo electrónico, un mensaje instantáneo o una hoja de cálculo, y allí se queda durante años.

Sin embargo, muchos accesos no pueden ser individuales: cuenta única de un servicio, equipo de red, cuenta de emergencia. Las guías para el gran público repiten «no comparta nunca sus contraseñas»; es cierto para sus cuentas personales. Para las cuentas comunes, la cuestión es compartir **sin exponer**.

## Lo que no hay que hacer

Los canales habituales dejan copias en claro, fuera de todo control. La tabla resume los más comunes.

| Canal | Por qué es arriesgado |
| --- | --- |
| Correo electrónico | Copias en el remitente, el destinatario, los servidores de correo y las copias de seguridad; reenvíos posibles; ninguna revocación |
| Mensajería instantánea | Historial conservado y sincronizado en varios dispositivos, a veces en los servidores del proveedor; búsqueda fácil |
| Hoja de cálculo o documento compartido | Un solo archivo que lo contiene todo, a menudo compartido ampliamente, sin rastro de quién leyó qué |
| Pósit, pizarra blanca | Legible por todas las visitas, fotografiado por accidente |
| Contraseña dictada por teléfono y luego apuntada | Copia sin control en el destinatario |

Incluso cifrado, un archivo enviado por correo con su contraseña en el mismo mensaje no protege nada. Y en todos estos casos es imposible retirar el acceso a una persona: conserva su copia.

## Los principios de un uso compartido seguro

Un uso compartido seguro se basa en cinco principios, válidos sea cual sea la herramienta.

### Cifrado de extremo a extremo

La contraseña debe cifrarse en el equipo de quien la comparte y descifrarse solo en el equipo de quienes tienen derecho a ella. El servidor o el servicio que transporta los datos nunca debe poder leerla. Es lo que se llama [cifrado de extremo a extremo](/es/glosario/#chiffrement-de-bout-en-bout): un proveedor de alojamiento comprometido solo entrega entonces datos ilegibles.

### Mínimo privilegio

Cada persona solo debe acceder a las contraseñas que necesita. En la práctica, los secretos se agrupan por ámbito (red, contabilidad, producción) y se da acceso al grupo, en lugar de ponerlo todo en una única bóveda común.

### Roles diferenciados

Leer una contraseña, modificarla, compartirla con otras personas y gestionar los accesos son cuatro derechos distintos. Una persona que debe utilizar un acceso no necesita poder dárselo a otra. Un responsable de control puede necesitar saber quién accedió a qué sin ver ningún secreto.

### Revocación y rotación

Retirar el acceso a una persona debe ser posible en todo momento, y debe impedir la lectura de los secretos **futuros**. Pero nada puede borrar lo que ya ha leído: quien pudo leer una contraseña pudo copiarla. La única protección real tras una salida es la **rotación**: cambiar en cada servicio la contraseña que la persona conocía.

### Un registro de auditoría

Un [registro de auditoría](/es/glosario/#journal-d-audit) indica quién añadió, modificó, compartió o retiró qué, y cuándo. Debe estar protegido contra modificaciones posteriores y no debe contener ningún valor de secreto; si no, se convierte él mismo en una filtración.

## Cómo lo hace Hirzla: el modo Servidor

Hirzla comparte contraseñas por **casilleros** en modo Servidor, con un servidor `hirzlad` que su organización aloja por sí misma. Un casillero es un grupo de secretos que tienen los mismos miembros. El uso compartido no pasa por ningún servicio del editor.

### Un servidor ciego

El servidor `hirzlad` no recibe, no almacena ni registra ningún secreto en claro ni ninguna clave capaz de descifrar uno. Guarda y redistribuye bloques cifrados y firmados. Cada equipo conserva una copia completa de sus casilleros y funciona sin conexión; las modificaciones se fusionan al volver a conectarse, sin conflictos que resolver a mano. El servidor no abre ninguna conexión saliente. En cambio, ve metadatos: identificadores, tamaños, horas de conexión, encadenamiento de las operaciones, pero ningún contenido ni nombre de casillero. Consulte [el servidor ciego](/es/glosario/#serveur-aveugle).

### Los derechos son claves

En Hirzla, dar acceso a un casillero consiste en cifrar la clave de ese casillero para los dispositivos de la persona. El derecho de lectura no es una línea en una base de datos que el servidor podría modificar: sin la clave, no se lee. El servidor no puede, por tanto, concederse un derecho ni concedérselo a otro. El administrador del servidor gestiona las cuentas y no tiene acceso a ningún casillero.

Al añadir un miembro, Hirzla le pide comparar de viva voz la **huella** de su clave, para asegurarse de que cifra realmente para la persona correcta y no para una clave sustituida.

### Los roles de un casillero

Cinco roles cubren las necesidades habituales:

| Rol | Leer | Escribir | Compartir | Gestionar los roles |
| --- | --- | --- | --- | --- |
| Propietario | Sí | Sí | Sí | Sí |
| Gestor | Sí | Sí | Sí | No |
| Editor | Sí | Sí | No | No |
| Lector | Sí | No | No | No |
| Auditor | No | No | No | No (ve el registro del casillero, sin valores) |

Compartir consiste en conceder los roles de editor, lector o auditor; solo un propietario nombra a un propietario o a un gestor. Para compartir un único secreto, se coloca en un casillero dedicado: quien tiene la clave de un casillero lee todos sus secretos.

### Decisiones entre varios: el quórum

Algunas decisiones no puede tomarlas una sola persona. Un propietario puede retirar por sí solo a un propietario nombrado después de él; retirar o degradar a un propietario **con más antigüedad**, o cambiar la propia regla, exige la aprobación firmada de varios propietarios: un [quórum](/es/glosario/#quorum) de 2 por defecto, ajustable por casillero de 2 a 16. Con dos propietarios y el quórum por defecto, el más reciente no puede retirar al más antiguo: hay que nombrar a un tercero.

### La cuarentena

Una modificación escrita por un miembro o un dispositivo ya retirado puede ser legítima (escrita sin conexión antes de la retirada) o no. Hirzla no decide por sí solo: la modificación pasa a [cuarentena](/es/glosario/#quarantaine), no se aplica ni se difunde, y un propietario la acepta o la rechaza. Sin decisión en el plazo del casillero, 7 días por defecto, se rechaza.

### El registro de transparencia de claves

En un sistema de extremo a extremo, el servidor distribuye las claves públicas; si sustituyera una, podría interceptar el siguiente uso compartido. Hirzla se protege de ello con un [registro de transparencia](/es/glosario/#registre-de-transparence) de solo adición, construido como árbol de Merkle según la RFC 9162. Cada equipo lo replica y lo verifica por sí mismo, solo envuelve una clave de casillero para una clave inscrita en el registro, y alerta si se inscribe un dispositivo desconocido a nombre de su miembro. Una sustitución de clave o vistas divergentes presentadas a dos equipos se vuelven detectables.

### Revocación y registro

Retirar a un miembro provoca la rotación de la clave del casillero: los secretos se vuelven a sellar con una nueva clave que la persona retirada no recibe. Un dispositivo perdido puede revocarse por separado, sin afectar a los demás dispositivos de su propietario. El servidor mantiene un registro de auditoría encadenado y firmado, exportable a su herramienta de supervisión, que no contiene ningún valor de secreto.

## Los límites que conviene conocer

Ninguna herramienta de uso compartido puede recuperar lo que ya se ha leído. Esto es lo que Hirzla no hace, o todavía no:

- **Una persona retirada conserva lo que ya ha leído.** La rotación de la clave del casillero protege los valores futuros, no los que ha visto o copiado. Tras una retirada, cambie en los servicios afectados las contraseñas que haya podido leer.
- **Compartir requiere un servidor.** Sin `hirzlad`, solo puede entregar a un compañero una copia cifrada de un casillero, puntual y no sincronizada, cuya contraseña se transmite por otro canal. Una copia entregada no se puede recuperar.
- **El servidor lo administra usted.** `hirzlad` funciona en Linux x86-64; su instalación, sus certificados y la custodia de los fragmentos de su sello corren de su cuenta.
- **Ninguna aplicación móvil publicada ni interfaz web.** Los miembros del equipo utilizan la aplicación de escritorio (Windows, macOS con chip de Apple, Linux), la extensión o la línea de comandos.
- **Ninguna auditoría externa independiente publicada hasta la fecha.** Hirzla está diseñado según las recomendaciones de la ANSSI (la agencia nacional de ciberseguridad de Francia). Ni certificado ni cualificado hasta la fecha.

## Por dónde empezar

Empiece por inventariar los accesos compartidos de su equipo y los lugares donde están dispersos (correos, hojas de cálculo, mensajerías); después agrúpelos por ámbito y decida quién debe leer, modificar y administrar cada uno. Una vez trasladados los secretos a una herramienta adecuada, cambie los que hayan circulado en claro: deben considerarse expuestos.

Para Hirzla, la página [modo Servidor](/es/servidor/) presenta la arquitectura, la página [Hirzla para empresas](/es/empresas/) los usos en equipo, y la documentación describe [el uso compartido de un casillero](https://docs.hirzla.fr/es/equipe/casiers-partages/) y [la instalación del servidor](https://docs.hirzla.fr/es/administrer/). Las guías [recomendaciones de la ANSSI y de la CNIL](/es/guias/recomendaciones-anssi-cnil/) y [qué hacer después de una filtración de contraseñas](/es/guias/despues-de-una-filtracion-de-contrasenas/) completan esta.
