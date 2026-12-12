---
title: Códigos TOTP y llaves de acceso (passkeys)
h1: Códigos TOTP y llaves de acceso (passkeys), ¿cómo funcionan y dónde guardarlos?
description: Códigos TOTP (RFC 6238), llaves de acceso WebAuthn, resistencia al phishing y el debate sobre guardar el TOTP en el gestor de contraseñas.
answer: Un código TOTP es un código de 6 u 8 cifras calculado cada 30 segundos a partir de un secreto compartido con el sitio; una llave de acceso (passkey) es un par de claves vinculado al sitio, que firma un desafío sin revelar nunca nada reutilizable. Ambos refuerzan una cuenta, pero solo la llave de acceso resiste realmente al phishing.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 8
translationOf: totp-et-passkeys
productLinks:
  - href: /es/gestor-de-contrasenas-de-codigo-abierto/
    label: Hirzla, gestor de contraseñas libre
  - href: /es/seguridad/
    label: El núcleo aislado y el modelo de seguridad de Hirzla
  - href: /es/poscuantico/
    label: Lo que cubre el cifrado poscuántico de Hirzla
related:
  - es/despues-de-una-filtracion-de-contrasenas
  - es/ordenadores-cuanticos-y-contrasenas
  - es/recomendaciones-anssi-cnil
sources:
  - label: RFC 6238, TOTP - Time-Based One-Time Password Algorithm (mayo de 2011, en inglés)
    href: https://www.rfc-editor.org/rfc/rfc6238
  - label: W3C, Web Authentication Level 3 (en inglés)
    href: https://www.w3.org/TR/webauthn-3/
  - label: FIDO Alliance, Passkeys
    href: https://fidoalliance.org/passkeys/
  - label: ANSSI, Recomendaciones sobre la autenticación multifactor y las contraseñas (ANSSI-PG-078, 2021, en francés)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
  - label: ADR 0010, mecanismos criptográficos impuestos por terceros (en francés)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md
  - label: ADR 0078, códigos TOTP (en francés)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md
  - label: ADR 0079, llaves de acceso (passkeys) (en francés)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0079-cles-d-acces-passkeys.md
---

Una contraseña sola ya no basta para las cuentas importantes. Los sitios ofrecen dos refuerzos habituales: el **código TOTP**, esas seis cifras que cambian cada 30 segundos, y la **llave de acceso** (passkey en inglés), que sustituye la contraseña por una firma. Esta guía explica cómo funciona cada uno, qué protege realmente y dónde guardarlos.

## ¿Qué es un código TOTP?

Un código TOTP es una contraseña de un solo uso calculada a partir de la hora y de un secreto que usted comparte con el sitio. El mecanismo se describe en la [RFC 6238](https://www.rfc-editor.org/rfc/rfc6238), publicada en 2011.

El principio:

1. Al activarlo, el sitio le da un **secreto**, en forma de código QR o de clave en base32 (una secuencia de letras y cifras). El sitio conserva una copia.
2. Su aplicación calcula un código a partir de ese secreto y de la hora actual, dividida en periodos de 30 segundos por defecto (función HMAC y después truncamiento a entre 6 y 8 cifras).
3. El sitio hace el mismo cálculo y compara. En general acepta también el periodo anterior y el siguiente, para tolerar un ligero desfase del reloj.

El código solo viaja una vez y caduca rápido: una contraseña robada ya no basta para entrar. Es un claro avance respecto a la contraseña sola, y respecto al código recibido por SMS, que la ANSSI (la agencia nacional de ciberseguridad de Francia) recomienda no utilizar como medio de recepción de un factor de autenticación (recomendación R8 de su [guía sobre la autenticación](https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf), en francés).

## ¿Protege el TOTP del phishing?

No del todo. El código TOTP no sabe en qué sitio lo teclea. Si una página falsa imita a su banco, usted introduce en ella su contraseña y su código, y el atacante los reutiliza de inmediato en el sitio real, dentro de la ventana de 30 segundos. Estos ataques en tiempo real existen y cuentan con herramientas.

El TOTP sigue siendo muy útil contra los ataques más frecuentes: contraseñas procedentes de una filtración, reutilizadas o adivinadas. No sustituye a la prudencia ante un enlace recibido por mensaje.

## ¿Qué es una llave de acceso (passkey)?

Una llave de acceso es un par de claves criptográficas creado para un sitio concreto: la clave privada se queda con usted y el sitio solo conserva la clave pública. Se basa en las normas FIDO2 y WebAuthn ([W3C, Web Authentication Level 3](https://www.w3.org/TR/webauthn-3/), en inglés).

Al iniciar sesión, el sitio envía un desafío aleatorio, y su autenticador lo firma con la clave privada. No hay **ningún secreto compartido**: una filtración de la base del sitio solo entrega claves públicas, inútiles para iniciar sesión.

Sobre todo, la llave está **vinculada al sitio**. El navegador transmite el origen real de la página, y el autenticador se niega a firmar para un dominio distinto de aquel para el que se creó la llave. Una página falsa en un dominio parecido no puede obtener nada. Es lo que hace que las llaves de acceso resistan al phishing, cosa que el TOTP no hace.

La [FIDO Alliance distingue dos familias](https://fidoalliance.org/passkeys/):

| Tipo | Dónde vive la clave privada | Ventaja | Límite |
| --- | --- | --- | --- |
| Llave vinculada a un dispositivo | Una llave de seguridad física (USB, NFC) o un chip dedicado | La mayor garantía: la clave no puede copiarse | Perder el dispositivo es perder la llave; hace falta una de respaldo |
| Llave sincronizada | Un gestor (del sistema o una aplicación de terceros) que la copia entre sus dispositivos | Disponible en todas partes, con copia de seguridad | Tan expuesta como el gestor que la guarda |

## ¿Dónde guardar los códigos TOTP?

Hay dos respuestas defendibles, y la buena elección depende de lo que más tema.

**Argumento a favor de un dispositivo separado** (aplicación de autenticación en el teléfono, llave física): la autenticación de dos factores busca exigir dos elementos **independientes**. Si la contraseña y el secreto TOTP están en la misma bóveda, quien obtiene la bóveda desbloqueada obtiene los dos. Es lo que se llama «poner todos los huevos en la misma cesta». Para las cuentas más críticas (el correo principal, que permite restablecer todo lo demás, o la cuenta de administración), mantener el segundo factor aparte sigue siendo la postura más prudente.

**Argumento a favor del gestor de contraseñas**: el TOTP protege ante todo contra la contraseña robada en otro sitio (filtración de un sitio, reutilización, phishing simple). Un secreto TOTP guardado en una bóveda cifrada cumple muy bien esa función. Se incluye en la copia de seguridad de la bóveda, mientras que un teléfono perdido sin copia de seguridad puede dejarle sin acceso a sus cuentas. Y una autenticación de dos factores activada en todas partes, porque es sencilla, suele valer más que una autenticación de dos factores perfecta activada en tres cuentas.

Una postura intermedia, habitual: los TOTP de la mayoría de las cuentas en el gestor, y un factor separado (llave física u otro dispositivo) para el correo principal, el propio gestor y las cuentas de administración. En todos los casos, conserve los **códigos de respaldo** que los sitios proporcionan al activar la función, en otro lugar que no sea el único dispositivo que calcula los códigos.

## ¿Dónde guardar las llaves de acceso?

El mismo compromiso existe para las llaves de acceso. Una llave física ofrece la mejor garantía, a cambio de gestionar una llave de respaldo. Una llave sincronizada en un gestor es más práctica y tiene copia de seguridad, pero nunca está mejor protegida que la bóveda que la contiene. La resistencia al phishing, en cambio, es la misma en ambos casos: procede del vínculo entre la llave y el sitio.

## ¿Qué hace Hirzla con los códigos TOTP?

Hirzla calcula los códigos TOTP en su núcleo aislado, sin devolver nunca el secreto a la interfaz. Desde la versión 1.1.0, la ficha de un secreto muestra el código, un anillo que se vacía y los segundos restantes; **Copier le code TOTP** (*copiar el código TOTP*) lo coloca en el portapapeles, que se borra tras el plazo configurado. La interfaz de la aplicación está en francés.

- **Añadir**: pegue la dirección `otpauth://totp/…` o la clave base32 que le da el sitio, en la ficha de una contraseña o en un secreto de tipo **Code TOTP** (*código TOTP*). No se ofrece la lectura de un código QR por cámara o captura de pantalla.
- **Importar**: se recuperan los TOTP de una base KeePass o KeePassXC (consulte [migrar a Hirzla](/es/guias/migrar-a-hirzla/)).
- **Límites**: se rechazan los códigos HOTP (con contador) y Steam. El código depende del reloj del equipo, sin sincronización por red por parte de Hirzla. La extensión de navegador no proporciona códigos TOTP por ahora: el código se copia desde la aplicación o con `hirzla totp` en la línea de comandos.

El procedimiento figura en la [documentación sobre los códigos TOTP](https://docs.hirzla.fr/es/utiliser/secrets/).

## ¿Qué hace Hirzla con las llaves de acceso?

Desde la versión 1.2.0, Hirzla crea y utiliza llaves de acceso en el navegador, mediante su extensión. El ajuste **Clés d’accès** (*llaves de acceso*) de la extensión está **desactivado por defecto**. Una vez activado, solicita acceso a los sitios `https`, y cada creación o inicio de sesión se confirma en una ventana de Hirzla; **Un autre appareil** (*otro dispositivo*) devuelve el control al autenticador del navegador.

- **El núcleo verifica el sitio**: solo firma para el dominio de la página o uno de sus dominios padre, nunca para un sufijo público (lista compilada en el software, sin llamada de red). Una extensión comprometida no puede hacerle firmar para otro sitio.
- **La clave privada nunca sale del núcleo** y nunca se muestra. La llave de acceso se guarda en la bóveda, sincronizada y compartible como los demás secretos.
- **Verificación del usuario**: solo se anuncia al sitio si la bóveda se abrió hace menos de 5 minutos.

Los límites, dichos con franqueza:

- **Una llave de acceso en una bóveda está menos protegida que una llave física.** La aplicación lo indica en la ficha.
- **La extensión se instala a mano** (no está en las tiendas), para Firefox 128 y posteriores y los navegadores Chromium. Consulte la [documentación de instalación de la extensión](https://docs.hirzla.fr/es/installer/extension/).
- **No se pueden importar llaves de acceso** desde otro gestor: Hirzla utiliza las que ha creado.
- **Ninguna aplicación móvil publicada**: las aplicaciones para Android e iOS están en desarrollo.
- Esta función queda fuera de la configuración a la que se dirige la evaluación CSPN en preparación.

## ¿Por qué estos mecanismos no son poscuánticos en Hirzla?

Porque es el sitio quien elige el algoritmo, no el gestor. Un código TOTP se basa en HMAC; una llave de acceso, en ECDSA P-256 o Ed25519, según lo que exija el sitio. Hirzla no puede hacerlos híbridos sin romper la compatibilidad.

El [ADR 0010](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md) (en francés) los clasifica como mecanismos de interoperabilidad, fuera del perímetro poscuántico. Nunca sirven para proteger un dato de Hirzla: el secreto TOTP y la clave privada están a su vez sellados en la bóveda, protegidos como todo lo demás (consulte [qué cambia el ordenador cuántico para sus contraseñas](/es/guias/ordenadores-cuanticos-y-contrasenas/)). Tenga en cuenta, por último, que HMAC, al ser simétrico, no está amenazado por el algoritmo de Shor.
