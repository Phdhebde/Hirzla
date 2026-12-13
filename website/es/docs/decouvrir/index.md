---
title: Presentación de Hirzla
description: "Hirzla, gestor de contraseñas de código abierto y bóveda poscuántica: qué hace, a quién se dirige, qué lo distingue y qué no es."
---

# Presentación de Hirzla

Hirzla es una **bóveda de contraseñas** libre y gratuita (licencia AGPL-3.0) para Windows, macOS
y Linux. Guarda sus secretos en un archivo cifrado en su equipo, con una criptografía híbrida
clásica y poscuántica, y funciona sin cuenta ni red. Conectado a un servidor `hirzlad` alojado
por su organización, sincroniza y comparte casilleros sin que el servidor pueda leer un solo
secreto.

Versión actual: **2.3.0** (13 de diciembre de 2026). Presentación comercial y contacto:
[hirzla.fr](https://hirzla.fr/es/).

![Inicio de Hirzla, bóveda desbloqueada: número de secretos, tarjetas «Primeros pasos» y navegación por casilleros y carpetas](/assets/captures/accueil-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Inicio de Hirzla, bóveda desbloqueada: número de secretos, tarjetas «Primeros pasos» y navegación por casilleros y carpetas](/assets/captures/accueil-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Lo que guarda Hirzla { #ce-que-hirzla-range }

| Tipo de secreto | Ejemplos |
| --- | --- |
| Contraseña | Usuario, contraseña, direcciones web, código TOTP vinculado, etiquetas, notas |
| Código TOTP | Autenticación de doble factor (RFC 6238), introducido mediante `otpauth://` o clave base32 |
| Nota | Texto sellado |
| Conexión SSH, conexión RDP | Host, puerto, usuario, dominio, host de salto (bastión), huella del host |
| Clave SSH | Clave privada OpenSSH, nunca devuelta por el núcleo; clave pública copiable |
| Llave de acceso (passkey) | Creada y usada por la extensión de navegador; la clave privada no sale del núcleo |

Los secretos se guardan en **casilleros** (unidad de cifrado y de uso compartido) y, dentro de
ellos, en **carpetas**. Favoritos, búsqueda, historial de versiones y papelera están disponibles
desde la 1.0.

## Lo que Hirzla hace por usted { #ce-que-hirzla-fait-pour-vous }

- **Genera** contraseñas, frases de contraseña, códigos PIN y valores según un patrón, con
  la entropía de cada valor.
- **Rellena** sus credenciales en Firefox y en los navegadores Chromium, a petición, solo en el
  sitio `https` exacto registrado.
- **Escribe** un usuario o una contraseña en otra aplicación (Windows, Linux X11).
- **Importa** desde KeePass (KDBX 3.1 y 4) y desde un archivo CSV (KeePass, KeePassXC,
  Bitwarden, Firefox, Chrome, hojas de cálculo).
- **Se desbloquea** con la contraseña maestra, Windows Hello, Touch ID o una llave de seguridad
  FIDO2, y se recupera con un **kit de recuperación** si se pierde la contraseña maestra.
- **Comparte** casilleros en equipo, con seis roles, aprobaciones de varias personas y un
  registro de auditoría, en modo Servidor.

El detalle, versión por versión, está en [Estado de las funciones](fonctions.md).

## Lo que lo distingue { #ce-qui-le-distingue }

| Elección | Lo que cambia para usted |
| --- | --- |
| Cifrado en el equipo | Sus secretos se sellan en su ordenador antes de cualquier almacenamiento o envío |
| Poscuántico híbrido | ECDH P-384 + ML-KEM-1024 y ECDSA P-384 + ML-DSA-87: un atacante tiene que romper el algoritmo clásico **y** el algoritmo poscuántico |
| Servidor ciego | El servidor no recibe ni almacena ningún secreto en claro ni ninguna clave capaz de desellar uno |
| Roles basados en claves | Tener un derecho es poseer una clave. El administrador del servidor no puede concederse acceso |
| Núcleo aislado | Las claves viven únicamente en el proceso `hirzla-core`. La aplicación, la línea de comandos y la extensión solo reciben el secreto solicitado |
| Sin conexión ante todo | Ni telemetría, ni búsqueda de nuevas versiones sin su consentimiento (desactivada por defecto). Una caída del servidor no impide a nadie leer su bóveda |
| Software libre | El código, el formato de la bóveda, el protocolo y el modelo de amenazas son públicos |

Para más detalle: [Cómo protege Hirzla sus secretos](../securite/index.md) y
[Criptografía poscuántica](../securite/cryptographie.md).

## Lo que Hirzla no es { #ce-que-hirzla-nest-pas }

- **No es un servicio en línea.** No existe ninguna cuenta Hirzla ni ninguna nube Hirzla. En
  modo Servidor, el servidor es el suyo.
- **No es una aplicación móvil publicada.** Las aplicaciones para Android e iOS están en
  desarrollo y no figuran entre los archivos publicados (consulte
  [Hirzla en un teléfono](../installer/telephones.md)).
- **No es un producto certificado.** Hirzla está diseñado según las recomendaciones de la ANSSI
  (la agencia nacional de ciberseguridad de Francia). A día de hoy no está certificado ni
  cualificado, y no se ha realizado ninguna auditoría independiente.
- **No es una protección frente a un equipo comprometido.** Un software malicioso que controle
  su sesión mientras la bóveda está desbloqueada puede leer lo que usted lee. Consulte
  [Modelo de amenazas y límites](../securite/modele-de-menace.md).

## Más información { #aller-plus-loin }

- [Modo Self y modo Servidor](modes.md)
- [Sistemas compatibles](plateformes.md)
- [Descargar Hirzla](../installer/index.md)
