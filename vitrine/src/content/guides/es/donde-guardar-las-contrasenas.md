---
title: "Dónde guardar las contraseñas de forma segura"
h1: "¿Dónde guardar las contraseñas de forma segura?"
description: "Navegador, libreta, archivo, gestor en línea o local: los riesgos de cada forma de guardar las contraseñas, las copias de seguridad y la recuperación."
answer: "Lo más seguro es un gestor de contraseñas que cifre sus secretos en su dispositivo con una clave derivada de una contraseña maestra sólida, junto con una copia de seguridad de la bóveda y un medio de recuperación. Una libreta guardada en casa es mejor que reutilizar contraseñas; un archivo de texto o un correo electrónico no sirven."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 2
translationOf: ou-stocker-ses-mots-de-passe
productLinks:
  - href: "/es/gestor-de-contrasenas-sin-conexion/"
    label: "Una bóveda local que funciona sin conexión"
  - href: "/es/seguridad/"
    label: "Cómo protege Hirzla sus secretos"
  - href: "/es/gestor-de-contrasenas-de-codigo-abierto/"
    label: "Hirzla, gestor de contraseñas de código abierto"
related:
  - es/elegir-un-gestor-de-contrasenas
  - es/crear-una-contrasena-maestra
  - es/despues-de-una-filtracion-de-contrasenas
sources:
  - label: "CNIL, Los consejos de la CNIL para una buena contraseña (en francés)"
    href: "https://www.cnil.fr/fr/les-conseils-de-la-cnil-pour-un-bon-mot-de-passe"
  - label: "ANSSI, Recomendaciones sobre la autenticación multifactor y las contraseñas (2021, en francés)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "Cybermalveillance.gouv.fr, ¿Por qué y cómo gestionar bien las contraseñas? (en francés)"
    href: "https://www.cybermalveillance.gouv.fr/tous-nos-contenus/bonnes-pratiques/mots-de-passe"
  - label: "RFC 9106, Argon2 Memory-Hard Function for Password Hashing (en inglés)"
    href: "https://www.rfc-editor.org/rfc/rfc9106"
---

## Lo que debe garantizar un buen almacenamiento

Un buen almacenamiento de contraseñas protege contra dos riesgos opuestos: la **filtración** (otra persona lee sus contraseñas) y la **pérdida** (usted ya no puede leerlas). Un método que solo se protege de uno de los dos no es suficiente.

En concreto, un buen método:

- cifra las contraseñas para que una copia robada resulte inutilizable;
- no depende de un único dispositivo ni de un único archivo sin copia de seguridad;
- le permite tener una contraseña distinta para cada servicio, lo que supone no tener que recordarlas;
- sigue siendo práctico en el día a día; si no, acabará por sortearlo.

## Las opciones habituales y sus riesgos

Cada forma de guardar las contraseñas tiene un perfil de riesgo distinto. La tabla siguiente las compara; las secciones posteriores las detallan.

| Método | Filtración si se roba el dispositivo o el soporte | Filtración a distancia (programa malicioso, pirateo) | Pérdida | Contraseñas únicas posibles |
| --- | --- | --- | --- | --- |
| Solo la memoria | Ninguna | Baja | Olvido frecuente | No, en la práctica |
| Libreta de papel | Alta si alguien encuentra la libreta | Ninguna | Pérdida, incendio | Sí |
| Archivo de texto u hoja de cálculo | Alta | Alta | Según las copias de seguridad | Sí |
| Correo electrónico o notas del teléfono | Alta | Alta (cuenta en línea) | Baja | Sí |
| Navegador | Según el cifrado y la sesión | Media | Baja si está sincronizado | Sí |
| Gestor en línea | Baja (cifrado) | Depende del proveedor y de su contraseña maestra | Baja | Sí |
| Gestor local | Baja (cifrado) | Depende de su equipo y de su contraseña maestra | Según sus copias de seguridad | Sí |

Ninguna fila está a cero en todas las columnas. La diferencia está en lo que añade alrededor: una contraseña maestra sólida, copias de seguridad, un medio de recuperación.

## Recordarlas de memoria

La memoria sola no se filtra, pero no aguanta la cantidad. Nadie recuerda cincuenta contraseñas largas y distintas; se acaba reutilizando la misma con variantes, y una sola filtración expone entonces todas las cuentas. Reserve la memoria para uno o dos secretos: la contraseña maestra de su gestor y, en su caso, la de su sesión.

## La libreta de papel

Una libreta guardada en casa resiste todos los ataques a distancia, lo que no es poco. Sus debilidades son físicas: se pierde, se lee por encima del hombro, no tiene copia de seguridad y se queda atrás cuando cambia una contraseña. La CNIL (la autoridad francesa de protección de datos) recuerda que las notas en papel del tipo pósit no son un medio seguro. Una libreta es mejor que una contraseña reutilizada en todas partes; no sustituye a un gestor, sobre todo en la oficina.

## El archivo de texto, la hoja de cálculo, el correo electrónico

Un archivo `contrasenas.txt`, una hoja de cálculo o un correo enviado a uno mismo son las peores opciones. No están cifrados, o lo están de forma débil, acaban en las copias de seguridad, en las carpetas sincronizadas y en la bandeja de entrada, y un programa malicioso los busca en primer lugar. La CNIL desaconseja explícitamente los archivos de texto, el teléfono y el correo electrónico para este uso. Si tiene uno, impórtelo en un gestor, después bórrelo y vacíe la papelera.

## El navegador

El gestor integrado en el navegador es mucho mejor que la reutilización, y tiene la ventaja de estar ya ahí. Sus límites:

- la protección depende a menudo de su sesión: cualquiera que utilice su sesión abierta puede mostrar las contraseñas guardadas, a veces sin introducir nada más;
- solo gestiona sitios web, no los accesos SSH, las claves wifi ni las notas sensibles;
- el uso compartido con otras personas es limitado;
- está vinculado a un editor de navegador y, a menudo, a una cuenta en línea.

La CNIL desaconseja guardar las contraseñas en el navegador de un ordenador compartido.

## El gestor de contraseñas

Un gestor de contraseñas guarda sus secretos en una base cifrada, que se abre con una sola contraseña maestra. Es lo que recomiendan la ANSSI (la agencia nacional de ciberseguridad de Francia) y Cybermalveillance.gouv.fr, el servicio público francés de asistencia frente a los ciberataques. Existen dos familias.

**En línea.** La base cifrada está en los servidores del proveedor y en sus dispositivos. La sincronización es sencilla y el acceso, posible desde cualquier lugar. Confía en que el proveedor cifre correctamente en el dispositivo, proteja su infraestructura y perdure.

**Local.** La base es un archivo en su equipo. Ningún tercero tiene una copia y nada pasa por la red. A cambio, la copia de seguridad y la sincronización corren de su cuenta.

En ambos casos, la seguridad de una copia robada de la base depende de su contraseña maestra y de la función que deriva de ella la clave. Una función como [Argon2id](/es/glosario/#argon2id) (RFC 9106) hace que cada intento sea costoso en memoria y en tiempo, lo que ralentiza enormemente un ataque por intentos sucesivos. No salva una contraseña maestra demasiado corta: consulte [crear una contraseña maestra sólida](/es/guias/crear-una-contrasena-maestra/).

Para elegir entre las dos familias y entre las herramientas, consulte [cómo elegir un gestor de contraseñas](/es/guias/elegir-un-gestor-de-contrasenas/).

## Hacer una copia de seguridad de la bóveda

Un gestor local sin copia de seguridad convierte una avería del disco en la pérdida de todas sus contraseñas. La regla es sencilla: al menos una copia de la bóveda en otro soporte e, idealmente, una segunda fuera de casa.

- **Copie el archivo de la bóveda** con sus copias de seguridad habituales: disco externo, copia de seguridad del sistema, almacenamiento en línea. Está cifrado, de modo que una copia solo es legible con la contraseña maestra o el medio de recuperación.
- **Compruebe la restauración** una vez: abra la copia en otro equipo o en otra carpeta.
- **Vuelva a hacer la copia** después de cambios importantes, o automatícela.

Una copia de seguridad cifrada en un almacenamiento en línea no anula la ventaja de la bóveda local: el proveedor de alojamiento tiene una copia ilegible, pero no tiene su contraseña maestra.

## Prever el olvido: el kit de recuperación

La copia de seguridad protege el archivo, no la contraseña maestra. Si un gestor está bien diseñado, nadie puede restablecer esa contraseña por usted: por eso tiene que prever usted mismo una salida.

La más robusta es un [kit de recuperación](/es/glosario/#kit-de-recouvrement) repartido en fragmentos: una clave de emergencia dividida en varios fragmentos confiados a personas de confianza, de los que basta un número elegido para volver a abrir la bóveda. Con 2 fragmentos necesarios de 3, la pérdida de un fragmento no le bloquea, y ningún depositario puede abrir su bóveda por sí solo. Esta técnica se basa en el [reparto de secretos de Shamir](/es/glosario/#shamir).

En su defecto, apunte la contraseña maestra en papel y guárdela en un lugar seguro, separado de sus dispositivos (caja fuerte, sobre cerrado en casa de un allegado). Es menos flexible que un kit repartido en fragmentos, pero mucho mejor que no tener ninguna salida.

## Lo que hace Hirzla

Hirzla es un gestor local: su bóveda es un archivo cifrado, `coffre.hirzla`, en su equipo, y la aplicación no abre ninguna conexión de red en modo Self. Funciona [completamente sin conexión](/es/gestor-de-contrasenas-sin-conexion/).

- La contraseña maestra se deriva con Argon2id, con 64 MiB de memoria como mínimo y parámetros calibrados en su equipo. Los secretos se cifran con AES-256-GCM.
- La bóveda se copia como cualquier otro archivo. No hay copia de seguridad automática hacia un servicio del editor, porque no hay servicio del editor.
- El kit de recuperación divide una clave de emergencia en 2 a 16 fragmentos, con el umbral que usted elija. Los fragmentos son archivos que deben entregarse en soportes sin conexión.
- Para recuperar sus secretos en varios equipos, el modo Servidor sincroniza los casilleros mediante un servidor que aloja su organización, sin que este pueda leerlos. En modo Self no hay sincronización automática.
- Las aplicaciones móviles están en desarrollo, todavía no publicadas: hoy, Hirzla no guarda sus contraseñas en su teléfono.

La documentación describe [la copia de seguridad de la bóveda y la creación de un kit de recuperación](https://docs.hirzla.fr/es/utiliser/recouvrement/), y [la importación desde un navegador, KeePass o un archivo CSV](https://docs.hirzla.fr/es/utiliser/importer/). La página [seguridad de Hirzla](/es/seguridad/) detalla el cifrado y sus límites.

## En resumen

- Un gestor de contraseñas, con una contraseña maestra larga y única, es la mejor opción para la mayoría de las personas.
- Una libreta en casa es aceptable a falta de algo mejor; un archivo de texto, una hoja de cálculo o un correo electrónico no lo son.
- Haga una copia de seguridad de la bóveda en otro soporte y compruebe la restauración.
- Prevea el olvido de la contraseña maestra con un kit de recuperación o una copia en papel guardada aparte.
- Si un servicio en el que tenía una cuenta ha sufrido una filtración, consulte [qué hacer después de una filtración de contraseñas](/es/guias/despues-de-una-filtracion-de-contrasenas/).
