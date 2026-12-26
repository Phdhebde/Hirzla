---
title: Códigos TOTP de doble autenticación
description: "Sustituya su aplicación de autenticación por Hirzla: añada un código TOTP de doble autenticación, muéstrelo y cópielo."
---

# Códigos TOTP (doble autenticación)

Hirzla calcula los códigos de un solo uso de 6 a 8 cifras que piden los sitios protegidos con una
doble autenticación TOTP, en lugar de una aplicación de autenticación. La clave del TOTP permanece
sellada en la bóveda: solo se muestra el código. Disponible desde la versión 1.1.0.

## Añadir un TOTP a una contraseña { #ajouter-un-totp-a-un-mot-de-passe }

1. En el sitio, active la doble autenticación. Debajo del código QR, elija la introducción manual:
   el sitio da una clave secreta (en base32) o una dirección que empieza por `otpauth://totp/`.
2. En Hirzla, abra la contraseña del sitio y haga clic en **Modificar**.
3. Pegue la clave o la dirección en **Autenticación en dos pasos (TOTP)** y haga clic en **Guardar**.
4. Dé al sitio el código que aparece en la ficha para terminar la activación.

En un ordenador, Hirzla no lee códigos QR: use la introducción manual.

## Leer el código QR con un teléfono Android { #lire-le-qr-code-avec-android }

Esta función llega con la versión siguiente a la 2.5.0.

1. Abra la cámara del teléfono y apunte al código QR que muestra el ordenador.
2. Toque el enlace propuesto y elija **Hirzla**. Si hay otra aplicación de autenticación
   instalada, Android pregunta cuál abrir.
3. Abra su bóveda y elija el inicio de sesión que recibe el código, o **Crear un secreto nuevo**.
4. Dé al sitio el código mostrado para terminar la activación.

Hirzla olvida el código QR a los dos minutos si no se ha usado. Si el inicio de sesión ya tiene un
código, Hirzla pregunta antes de reemplazarlo. Las aprobaciones por notificación de Microsoft
Authenticator no son códigos TOTP: Hirzla no las sustituye.

## Traer los códigos de Google Authenticator { #reprendre-google-authenticator }

En Android, con la versión siguiente a la 2.5.0.

1. En Google Authenticator, exporte sus cuentas: la aplicación muestra uno o varios códigos QR.
2. Lea cada código QR con la cámara del teléfono que tiene Hirzla y elija **Hirzla**. Un teléfono
   no puede apuntar a su propia pantalla: muestre el código QR en otra.
3. Toque cada cuenta para elegir su secreto, o **Crear todos** para un secreto nuevo por cuenta restante.

!!! warning "Un código QR de exportación contiene todas sus claves"
    Si hace una captura, no la envíe por mensajería ni a una fototeca en línea, y bórrela después,
    papelera incluida. Conserve Google Authenticator hasta que cada código de Hirzla haya sido
    aceptado una vez.

## Crear un código TOTP independiente { #creer-un-code-totp-seul }

Para una cuenta cuya contraseña no está en Hirzla, cree un secreto de tipo **Código TOTP**: **Nuevo secreto**, tipo **Código TOTP** y, luego, «Título»,
«Usuario», **Autenticación en dos pasos (TOTP)** y, si lo desea, direcciones web,
etiquetas y notas.

## Leer y copiar el código { #lire-et-copier-le-code }

La ficha muestra el código en grupos de cifras, un anillo que se vacía hasta el cambio, los
segundos restantes y, luego, el emisor, el número de cifras y el periodo («6 chiffres · toutes les
30 s», *6 cifras · cada 30 s*), y el algoritmo si no es SHA-1. El código cambia solo en cada
periodo.

**Copiar el código TOTP** lo copia: «Código TOTP copiado. El portapapeles se borrará en 30 s.» En una
contraseña, este botón sigue a **Copiar la contraseña** y **Copiar el usuario**; en un secreto de tipo Código TOTP, es la acción principal.

![Ficha de una contraseña con su código TOTP, el anillo y los segundos restantes](/assets/captures/code-totp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Ficha de una contraseña con su código TOTP, el anillo y los segundos restantes](/assets/captures/code-totp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Ficha de un secreto de tipo Código TOTP: código de 8 cifras en SHA-256](/assets/captures/secret-totp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Ficha de un secreto de tipo Código TOTP: código de 8 cifras en SHA-256](/assets/captures/secret-totp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Mostrar un código no retrasa el bloqueo automático de la bóveda.

## Sustituir o retirar un TOTP { #remplacer-ou-retirer-un-totp }

Abra el secreto y, luego, **Modificar**. El campo **Autenticación en dos pasos (TOTP)** está vacío: la
clave actual nunca se vuelve a mostrar.

- Déjelo vacío para conservar el TOTP actual.
- Pegue una clave o dirección nueva para sustituirlo.
- Marque **Quitar el TOTP actual** para eliminarlo.

## Qué se admite { #ce-qui-est-accepte }

| Elemento | Admitido |
| --- | --- |
| Entrada | Dirección `otpauth://totp/…`, o clave base32 de al menos 16 caracteres (se ignoran espacios y guiones) |
| Cifras | 6 a 8 |
| Periodo | 15 a 300 segundos |
| Algoritmo | HMAC-SHA-1, SHA-256, SHA-512 |
| Rechazados | Códigos HOTP (con contador), códigos Steam |

Una entrada que no tiene la forma correcta se rechaza antes de guardar: «Collez l'adresse
« otpauth://totp/… » ou la clé secrète en base32 (au moins 16 caractères) donnée par le site.»
(*Pegue la dirección «otpauth://totp/…» o la clave secreta en base32, de al menos 16 caracteres,
que da el sitio.*).

![Formulario de modificación con el mensaje de rechazo de una clave TOTP mal formada](/assets/captures/totp-refuse-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Formulario de modificación con el mensaje de rechazo de una clave TOTP mal formada](/assets/captures/totp-refuse-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Los TOTP importados de una base de KeePass se pueden usar tal cual; los que Hirzla no sabe
convertir se indican en el informe de importación. Consulte [Importar](importer.md).

## Conviene saber { #a-savoir }

- El código lo calcula el núcleo según la RFC 6238. La clave nunca sale del núcleo; un código
  nunca se registra en un log.
- Guardar la contraseña y el TOTP en la misma bóveda es práctico, pero reúne los dos factores en
  el mismo lugar: quien desbloquee la bóveda tendrá ambos. Para sus cuentas más sensibles, puede
  guardar el TOTP en otro lugar o usar una llave de seguridad de hardware.

!!! warning "Limitación"
    La extensión de navegador no rellena los códigos TOTP, y la escritura automática en las
    aplicaciones no los escribe: copie el código y luego péguelo.

## En la línea de comandos { #en-ligne-de-commande }

```sh
hirzla totp "Messagerie Proton"            # copia el código actual
hirzla totp "Messagerie Proton" --suivant  # el código del periodo siguiente
hirzla totp "Messagerie Proton" --definir  # añade o sustituye (clave escrita sin eco)
hirzla totp "Messagerie Proton" --retirer
hirzla totp "Forge logicielle" --creer --identifiant marie
```

Consulte [Secretos, TOTP, conexiones, generador](../cli/secrets.md) y el
[ADR 0078](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md) (en francés).
