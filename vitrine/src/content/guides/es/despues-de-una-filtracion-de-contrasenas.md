---
title: Qué hacer tras una filtración de contraseñas
h1: ¿Qué hacer después de una filtración de contraseñas?
description: Qué hacer tras una filtración de contraseñas, para usted y para un equipo, con los recursos de la CNIL y de cybermalveillance.gouv.fr.
answer: Tras una filtración, cambie primero la contraseña afectada y todas las que sean idénticas, empezando por su correo electrónico; después active la autenticación de dos factores y revise las sesiones abiertas. Manténgase luego atento a los mensajes fraudulentos que aprovechan los datos robados.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 9
translationOf: apres-une-fuite-de-mots-de-passe
productLinks:
  - href: /es/generador-de-contrasenas/
    label: Generar una contraseña nueva y robusta
  - href: /es/empresas/
    label: Hirzla para equipos y empresas
  - href: /es/servidor/
    label: Revocación, rotación de claves y registro de auditoría con el servidor
related:
  - es/totp-y-passkeys
  - es/compartir-contrasenas-en-equipo
  - es/recomendaciones-anssi-cnil
sources:
  - label: Cybermalveillance.gouv.fr, Violación o filtración de datos personales, ¿qué hacer? (en francés)
    href: https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/que-faire-en-cas-de-fuite-de-donnees-personnelles
  - label: Cybermalveillance.gouv.fr, Pirateo de una cuenta, ¿qué hacer? (en francés)
    href: https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/piratage-de-compte
  - label: CNIL, Filtración o robo de datos, cómo saber si le afecta y qué puede hacer (en francés)
    href: https://www.cnil.fr/fr/conseils-fuite-vol-donnees
  - label: CNIL, Exposición de 16 000 millones de identificadores y contraseñas, ¿qué hacer? (en francés)
    href: https://www.cnil.fr/fr/exposition-de-16-milliards-didentifiants-et-des-mots-de-passe-que-faire
  - label: ANSSI, Recomendaciones sobre la autenticación multifactor y las contraseñas (ANSSI-PG-078, 2021, en francés)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
  - label: Have I Been Pwned (servicio de terceros)
    href: https://haveibeenpwned.com/
---

Recibir un correo electrónico que anuncia que un servicio ha «sufrido un incidente de seguridad» no tiene nada de excepcional: las filtraciones de bases de datos son frecuentes. La buena noticia es que la respuesta es conocida y se resume en unos pocos gestos. Esta guía los ordena por prioridad, primero para una persona y luego para un equipo, e indica los recursos públicos que conviene consultar. Algunos de ellos son franceses: la CNIL, autoridad francesa de protección de datos, y cybermalveillance.gouv.fr, el servicio público francés de asistencia a las víctimas de ciberataques.

## ¿Por dónde empezar?

Empiece por cambiar la contraseña que se ha filtrado y, después, todas las contraseñas idénticas o casi idénticas que utilice en otros sitios. Es la reutilización lo que convierte la filtración de un sitio pequeño en un acceso a su correo o a su banco: los atacantes prueban automáticamente en otros servicios los pares de identificador y contraseña robados.

La lista, por orden:

1. **Cambie la contraseña del servicio afectado**, pasando por el sitio o la aplicación oficiales, nunca por un enlace recibido en un mensaje.
2. **Cambie todas las contraseñas idénticas**, y las que solo se diferencian en una cifra o un símbolo. Empiece por el **correo electrónico principal**: permite restablecer casi todas las demás cuentas.
3. **Active la autenticación de dos factores** allí donde se ofrezca, preferiblemente mediante una aplicación o una llave de seguridad antes que por SMS (consulte nuestra guía sobre los [códigos TOTP y las llaves de acceso](/es/guias/totp-y-passkeys/)).
4. **Revise las sesiones y los dispositivos conectados** en los ajustes de la cuenta y desconecte lo que no reconozca. De lo contrario, un atacante que ya haya iniciado sesión puede seguir conectado después del cambio de contraseña.
5. **Compruebe los medios de recuperación**: dirección de correo de respaldo, número de teléfono, reglas de reenvío del correo. Elimine lo que no sea suyo.
6. **Actualice su gestor de contraseñas** con los nuevos valores, para no volver por error al antiguo.

La nueva contraseña debe ser **única y aleatoria**. Un [generador de contraseñas](/es/generador-de-contrasenas/) lo hace mejor que usted, y un gestor la recuerda por usted.

## ¿Cómo saber si le afecta?

La fuente más fiable es la organización que ha sufrido la filtración. Cuando una violación de datos le expone a un riesgo elevado, debe informarle. También puede preguntárselo directamente.

Algunos servicios en línea independientes recopilan las filtraciones publicadas. El más conocido, [Have I Been Pwned](https://haveibeenpwned.com/), permite buscar si una dirección de correo electrónico aparece en las filtraciones que ha cargado y suscribirse para recibir avisos de las siguientes. Su apartado «Pwned Passwords» permite comprobar si una contraseña ya ha circulado sin enviarla entera: solo los primeros caracteres de su huella SHA-1 salen de su navegador (modelo llamado de k-anonimato).

Dos precauciones:

- La CNIL señala que algunos sitios afirman poseer los datos robados y poder decirle si le afectan, y **desaconseja utilizarlos** ([consejos de la CNIL tras una filtración](https://www.cnil.fr/fr/conseils-fuite-vol-donnees), en francés). Si recurre a un servicio de terceros, elíjalo con conocimiento de causa y no le confíe nunca una contraseña en claro.
- No aparecer en una base de búsqueda no demuestra nada: no todas las filtraciones se publican. Si un servicio que utiliza anuncia una filtración, actúe sin esperar confirmación.

## ¿Por qué desconfiar de los mensajes en las semanas siguientes?

Porque los datos robados sirven para hacer creíble el phishing. Un estafador que conoce su nombre, su dirección o sus últimas compras puede hacerse pasar por su banco, una empresa de transporte o el propio servicio, e incitarle a «confirmar» un código o una contraseña.

Los reflejos que recomienda [cybermalveillance.gouv.fr](https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/que-faire-en-cas-de-fuite-de-donnees-personnelles) (en francés):

- verifique la identidad de su interlocutor volviendo a contactarle a través de sus datos de contacto oficiales, no de los que figuran en el mensaje;
- tómese su tiempo, sobre todo si le meten prisa;
- no comunique nunca un código recibido por SMS ni un código de autenticación de dos factores a alguien que le llama.

Un gestor de contraseñas también ayuda aquí: si solo rellena el identificador en la dirección exacta registrada, una página falsa en un dominio parecido no recibirá nada.

## ¿Qué hacer si se han filtrado datos bancarios o de identidad?

Si sus datos bancarios forman parte de la filtración, avise a su banco, vigile sus cuentas e impugne cualquier operación que no reconozca. En caso de uso fraudulento de sus datos, conserve las pruebas (mensajes, direcciones de sitios, capturas de pantalla) y presente una denuncia ante la policía o la gendarmería, o por escrito ante la fiscalía (en Francia, el *procureur de la République*).

Si considera que la organización no protegió suficientemente sus datos, puede presentar una reclamación ante la CNIL. Las fichas prácticas de [cybermalveillance.gouv.fr sobre la filtración de datos](https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/que-faire-en-cas-de-fuite-de-donnees-personnelles) y sobre el [pirateo de cuentas](https://www.cybermalveillance.gouv.fr/tous-nos-contenus/fiches-reflexes/piratage-de-compte) (en francés) detallan cada trámite y los números de asistencia.

## ¿Qué hacer en un equipo o una empresa?

En un equipo, una filtración abre tres frentes: renovar los secretos expuestos, cortar los accesos que ya no deberían existir y entender lo que ha pasado. La ANSSI (la agencia nacional de ciberseguridad de Francia) es explícita sobre el primer punto: en caso de compromiso sospechado o confirmado de un sistema de autenticación, todas las contraseñas afectadas deben renovarse de inmediato, «del orden de un día» (recomendación R26 de su [guía sobre la autenticación](https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf), en francés).

| Frente | Qué hay que hacer |
| --- | --- |
| Rotación | Cambiar, en los propios servicios, cada contraseña compartida que haya podido quedar expuesta, empezando por las cuentas con privilegios |
| Revocación | Retirar a las personas y los dispositivos que ya no deben acceder a los secretos; renovar las claves que protegen los secretos compartidos |
| Auditoría | Averiguar quién tenía acceso a qué, y desde cuándo, a partir de un registro fiable |
| Información | Avisar a las personas afectadas; para un responsable del tratamiento, evaluar la obligación de notificar a la CNIL |

Un punto que a menudo se olvida: **retirar a alguien de una herramienta no le quita lo que ya ha leído.** Si una persona o un dispositivo comprometido ha podido ver una contraseña, la única protección real es cambiar esa contraseña en el servicio. La guía [compartir contraseñas en equipo](/es/guias/compartir-contrasenas-en-equipo/) vuelve sobre la organización de los accesos.

## ¿Cómo le ayuda Hirzla y dónde están sus límites?

Hirzla facilita volver a poner orden, pero no detecta las filtraciones por usted. No realiza ninguna llamada de red saliente que no se haya configurado: por tanto, no consulta ningún servicio de verificación en línea, lo que es una decisión de diseño, no un olvido.

Lo que aporta en el día a día:

- **Contraseñas únicas** gracias al generador, lo que limita una filtración al único servicio afectado.
- **Un historial de las versiones** de cada secreto, para recuperar el valor antiguo mientras lo cambia en todas partes.
- **Un autorrelleno limitado a la dirección exacta**, en `https`, y solo cuando usted lo pide, mediante la extensión de navegador.

En equipo, con un servidor `hirzlad` autoalojado:

- **Retirar a un miembro** renueva la clave del casillero y vuelve a sellar los secretos con la nueva clave. La documentación lo recuerda: quien pudo leer pudo copiar, y después hay que cambiar las contraseñas afectadas en los servicios (consulte la [documentación sobre el uso compartido](https://docs.hirzla.fr/es/equipe/casiers-partages/)).
- **Revocar un dispositivo** perdido o comprometido conlleva también la rotación de las claves de los casilleros; desde la versión 2.1.0, el dispositivo revocado borra sus casilleros compartidos en su siguiente conexión. Es una medida cooperativa: un dispositivo que permanece sin conexión no la aplica.
- **El registro de transparencia de claves** señala un dispositivo desconocido inscrito a su nombre.
- **El registro de auditoría**, encadenado y firmado, permite reconstruir quién hizo qué, sin contener ningún valor de secreto; el rol Auditor lo consulta sin ver las contraseñas.

Si es su contraseña maestra la que ha podido quedar expuesta, cámbiela en los ajustes de la aplicación (consulte la [documentación sobre los secretos](https://docs.hirzla.fr/es/utiliser/secrets/)). Si es su equipo el que ha sido comprometido por un programa malicioso, cambiar la contraseña maestra no basta: considere expuestos los secretos abiertos en ese equipo y cámbielos en los servicios.

Hirzla tampoco impide que un sitio mal protegido deje filtrar su contraseña: ningún gestor puede hacerlo. Solo garantiza que esa contraseña sirve únicamente para ese sitio.
