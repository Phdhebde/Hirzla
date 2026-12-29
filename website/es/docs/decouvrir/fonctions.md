---
title: Estado de las funciones, versión por versión
description: Todas las funciones del gestor de contraseñas Hirzla, con la versión de cada una, lo que llega, lo que no está programado y las limitaciones conocidas.
---

# Estado de las funciones, versión por versión

Esta página indica, para cada función de Hirzla, si está disponible y desde qué versión, si
llega en la próxima versión o si todavía no existe. Se ha elaborado a partir del código y de los
archivos publicados de la versión **2.6.1** (29 de diciembre de 2026).

## Cómo leer los estados { #comment-lire-les-statuts }

| Estado | Significado |
| --- | --- |
| **Disponible (vX.Y)** | Presente en los archivos publicados desde la versión X.Y |
| **Próxima versión** | Programada en la rama de desarrollo (`dev`), ausente de la 2.6.1 |
| **Aún no disponible** | Especificada (ADR o especificación), todavía no programada o todavía no integrada |
| **En desarrollo** | Programada, pero fuera de los archivos publicados (aplicaciones Android e iOS) |

Las versiones publicadas son 1.0.0, 1.1.0, 1.1.1, 1.1.2, 1.2.0, 2.1.0, 2.2.0, 2.3.0, 2.5.0, 2.6.0 y 2.6.1. La 2.0.0 nunca
se publicó: las funciones descritas en sus notas de versión llegaron con la **2.1.0**, y la
tabla lo indica con «v2.1 (notas 2.0)».

## Bóveda y secretos { #coffre-et-secrets }

| Función | Estado | Observaciones |
| --- | --- | --- |
| Bóveda local cifrada, contraseña maestra | Disponible (v1.0) | Argon2id calibrado en el equipo |
| Proceso de creación en cuatro pasos, inicio «Primeros pasos» | Disponible (v2.1) | |
| Tipo Contraseña, tipo Nota | Disponible (v1.0) | |
| Conexiones SSH y RDP (almacenamiento) | Disponible (v1.0) | Las notas de versión las sitúan en la 1.1.0, pero los archivos 1.0.0 ya las contienen. Hirzla no abre la sesión |
| Clave SSH (desde un archivo OpenSSH) | Disponible (v1.0) | La clave privada nunca se devuelve; no se puede modificar después de crearla |
| Códigos TOTP (autenticación de doble factor) | Disponible (v1.1) | Tipo «Código TOTP» o TOTP vinculado a una contraseña |
| Direcciones web y etiquetas modificables después de la creación | Disponible (v1.2) | |
| Ficha «Llave de acceso» | Disponible (v1.2) | Solo la crea la extensión |
| Archivos adjuntos: visualización, adición, descarga | Aún no disponible | Se importan desde KeePass o desde una exportación de casillero, y después solo se cuentan; no hay interfaz ni comando |
| Huella del contenido de los archivos adjuntos | Disponible (v2.5) | La bóveda pasa al formato 6 con el primer archivo adjunto importado, sin vuelta atrás |
| Favoritos, papelera, historial de versiones y restauración | Disponible (v1.0) | |
| Búsqueda, paleta ++ctrl+k++ | Disponible (v1.0) | Paleta agrupada en la v2.1 |
| Atajos ++ctrl+n++, ++ctrl+l++, ++ctrl+g++, ++ctrl+f++ | Disponible (v1.0) | ++cmd++ en macOS |
| Doble clic en un secreto: abre su sitio | Disponible (v2.3) | Primera dirección `http` o `https`, en el navegador del sistema |
| Sitios en los que se puede hacer clic en la ficha de un secreto | Disponible (v2.5) | Abre la primera dirección `http` o `https` del secreto en ese sitio |
| Varios usuarios para un mismo secreto | Disponible (v2.6) | La bóveda pasa al formato 7 con el primero que se añade, sin vuelta atrás |
| Perfiles: nombre, correo, teléfono y dirección de una persona | Disponible (v2.6) | La bóveda pasa al formato 7 con el primer perfil, sin vuelta atrás |
| Mover un secreto a otro casillero | Disponible (v2.6) | La ventana indica quién podrá leer el secreto antes de confirmar |
| Búsqueda rápida desde otra aplicación | Disponible (v2.6) | Desactivada por defecto; no disponible en Wayland |
| Carpetas dentro de los casilleros | Disponible (v1.1) | Corregido en la v1.1.2 («Erreur inattendue» (*Error inesperado*) al hacer clic) |
| Casillero personal | Disponible (v1.0) | La aplicación no crea ni renombra casilleros no compartidos |
| Generador: cinco modos (caracteres, frase de contraseña, pronunciable, código PIN, patrón) y cinco perfiles | Disponible (v1.0) | Generador rápido bajo el campo de contraseña en la v2.1 |
| Importación CSV (KeePass, KeePassXC, Bitwarden, Firefox, Chrome, hojas de cálculo) | Disponible (v1.0) | Siempre en el casillero personal |
| Importación KeePass KDBX 4 | Disponible (v1.0) | KDBX 3.1 y archivo de clave desde la v1.1 |
| Exportación cifrada de un casillero (`.hirzla-export`) e importación | Disponible (v1.1) | Solo casilleros de la bóveda |
| Kit de recuperación (*t* fragmentos de *n*) | Disponible (v1.0) | |
| Cambio de la contraseña maestra | Disponible (v1.0) | |
| Ajustes en tres pestañas (Général, Sécurité, Données; *General, Seguridad, Datos*) | Disponible (v2.1) | |
| Interfaz en francés, inglés, español, italiano y alemán | Disponible (v2.3) | Ajuste «Idioma» («Sistema» por defecto); extensión: idioma del navegador; líneas de comandos: `HIRZLA_LANG` y después las variables POSIX; inglés si no se encuentra ninguno de los cinco idiomas. Aplicación iOS y lista de palabras del generador en francés |
| Varias bóvedas en un dispositivo: pestañas, paleta común | Disponible (v2.1, notas 2.0) | Hasta 16 bóvedas, un núcleo por bóveda |
| Varias bóvedas: registrar, renombrar, retirar, elegir la bóveda predeterminada | Disponible (v2.1, notas 2.0) | Solo en línea de comandos (`hirzla coffres`) |
| Eliminar una bóveda del dispositivo | Disponible (v2.2) | Aplicación y `hirzla coffres supprimer` |
| Copiar un secreto de una bóveda a otra | Aún no disponible | No hay especificación de la copia en sí |

## Desbloqueo y protección del equipo { #deverrouillage-et-protection-du-poste }

| Función | Estado | Observaciones |
| --- | --- | --- |
| Bloqueo automático, al entrar en suspensión y al bloquear la sesión | Disponible (v1.0) | 5 min por defecto; en Linux, la suspensión la vigila la aplicación |
| Portapapeles borrado tras un plazo, excluido del historial y de la nube | Disponible (v1.0) | 30 s por defecto, si no ha cambiado |
| Windows Hello, Touch ID | Disponible (v1.1) | Desactivados por defecto (criptografía clásica); Touch ID corregido en la v1.1.1 |
| Llave de seguridad FIDO2 (`hmac-secret`) | Disponible (v1.1) | Windows, macOS, Linux; corregido en Windows 11 en la v1.1.2 |
| Bóveda vinculada al equipo (Secure Enclave) | Disponible (v2.1) | macOS, solo en línea de comandos (`hirzla methods bind`); se muestra como «Bóveda vinculada al equipo» en la aplicación desde la 2.3.0 («Método desconocido» en la 2.2.0) |
| Chip TPM | Aún no disponible | Especificado (ADR 0014, 0052), prototipo fuera de los archivos publicados |
| Área de notificación | Disponible (v1.0) | Estado de cada bóveda y «Bloquear todo» en la v2.1 |
| Ventana de desbloqueo en tamaño reducido | Aún no disponible | Especificada (ADR 0071 § 3) |
| Escritura automática en una aplicación | Disponible (v1.0) | Solo Windows y Linux X11 |
| Escritura automática en macOS | Disponible (v2.6) | Con su consentimiento, que solicita macOS |
| Escritura automática de un código TOTP | Aún no disponible | Especificado (ADR 0072 § 3) |
| Núcleo aislado y reforzado (rastreo y volcados de memoria prohibidos) | Disponible (v1.0) | Memoria bloqueada solo en Linux, si el límite `memlock` lo permite |

## Navegador { #navigateur }

| Función | Estado | Observaciones |
| --- | --- | --- |
| Extensión para Firefox y Chromium: autorrelleno a petición en el sitio `https` exacto | Disponible (v1.0) | Instalación manual (consulte [Extensión](../installer/extension.md)) |
| Guardar las credenciales introducidas en una página | Disponible (v1.0) | Nunca sustituye unas credenciales existentes |
| Generador de la extensión | Disponible (v1.0) | Solo longitud y símbolos |
| Llaves de acceso (passkeys) | Disponible (v1.2) | Desactivadas por defecto; ES256 o Ed25519 |
| Señal «Usar Hirzla» en las páginas de inicio de sesión | Disponible (v2.6) | Desactivada de forma predeterminada; un clic abre la ventana de la extensión, sin rellenar nada |
| Atajos de teclado de la extensión: rellenar la página, abrir el generador | Disponible (v2.6.1) | Alt+Mayús+F y Alt+Mayús+G, modificables en el navegador |
| Proponer guardar una contraseña escrita | Disponible (v2.6.1) | Desactivado de forma predeterminada; no se guarda nada sin su clic |
| Credenciales y llaves de acceso de cada bóveda desbloqueada | Disponible (v2.1, notas 2.0) | |
| Credenciales de los casilleros compartidos propuestas para el autorrelleno | Disponible (v2.2) | |
| Elección del casillero y de la carpeta al guardar (credenciales y llave de acceso) | Disponible (v2.3) | |
| «Guardar y rellenar» una contraseña generada | Disponible (v2.3) | |
| Activación fiable de las llaves de acceso cuando el navegador cierra la ventana | Disponible (v2.3) | |
| Extensión en las tiendas, paquete de Firefox firmado, host nativo instalado por el instalador | Aún no disponible | Ninguno de estos elementos existe hoy |

## Modo Servidor, del lado del usuario { #mode-serveur-cote-utilisateur }

| Función | Estado | Observaciones |
| --- | --- | --- |
| Unirse a un servidor mediante enlace de invitación o mediante dirección y huella | Disponible (v1.0) | |
| Sincronización manual y automática, sin conexión ante todo | Disponible (v1.0) | Cada 5 min por defecto |
| Casilleros compartidos, seis roles, miembros, quórum de propietarios | Disponible (v1.0) | |
| Aprobaciones entre propietarios, transportadas por el servidor o por copia | Disponible (v1.0) | |
| Cuarentena, congelación de escrituras, registro de transparencia de claves | Disponible (v1.0) | |
| Nombre visible de los miembros, comparación de huellas | Disponible (v1.0) | |
| Revocar su propio dispositivo desde una alerta | Disponible (v1.0) | |
| Añadir un dispositivo a su cuenta (registro del dispositivo) | Disponible (v2.1, notas 2.0) | En un equipo, el dispositivo que se une pasa por `hirzla coffres enroler` |
| «Sus dispositivos», revocación, lista de secretos que cambiar | Disponible (v2.1) | |
| Borrado de los casilleros compartidos de un dispositivo revocado | Disponible (v2.1) | Medida cooperativa: un dispositivo que permanece sin conexión no la aplica |
| Tipos de cuenta y política de la organización | Disponible (v2.3) | Línea de comandos (`hirzla organisation`); pantallas en la aplicación desde la v2.5 |
| Pantalla «Organización» en la aplicación | Disponible (v2.5) | Página Servidor; la creación del casillero de política sigue haciéndose por línea de comandos |
| Grupos y derechos por secreto | Aún no disponible | Especificados (ADR 0020), sin interfaz ni comando |
| Registro del casillero visible para el Auditor | Aún no disponible | Ninguna pantalla |
| Aprobación de un dispositivo antes del desellado | Aún no disponible | ADR 0084 aceptado, aún no programado |
| Borrar un casillero en el dispositivo de un miembro retirado | Aún no disponible | Punto abierto del ADR 0089 |
| Abandonar el servidor al eliminar la bóveda | Aún no disponible | ADR 0091, parte B |
| Exportación cifrada de un casillero compartido | Aún no disponible | El núcleo la rechaza |

## Servidor `hirzlad` { #serveur-hirzlad }

| Función | Estado | Observaciones |
| --- | --- | --- |
| Servidor ciego: relé de sincronización, directorio de claves | Disponible (v1.0) | Linux x86-64 |
| Sello con quórum (Shamir), desellado, puerto de administración | Disponible (v1.0) | `hirzlad admin` |
| Cuentas y enlace de invitación | Disponible (v1.0) | |
| Registro de auditoría encadenado y firmado, exportación a archivo, `hirzla-audit-verify` | Disponible (v1.0) | |
| Límites de conexión, retención configurable de las operaciones tardías | Disponible (v1.0) | |
| Cuotas de recursos, bloqueo `hirzlad.lock` | Disponible (v2.2) | |
| Enlace de invitación versión 2, casillero de política | Disponible (v2.3) | Un equipo con la 2.2.0 rechaza un enlace v2; el directorio de datos pasa a la versión 6, sin vuelta atrás |
| TLS `SecP384r1MLKEM1024` (P-384 + ML-KEM-1024) | Disponible (v2.5) | `X25519MLKEM768` todavía aceptado para las versiones 2.3.0 y anteriores |
| Rotación del registro de auditoría, fallos de autenticación agrupados | Disponible (v2.5) | Los archivos cerrados nunca se eliminan; actualice `hirzla-audit-verify` junto con el servidor |
| Transporte syslog TLS hacia un SIEM | Aún no disponible | Especificado (ADR 0022); solo existe el formato |
| Replicación en tres nodos | Aún no disponible | Especificada (ADR 0029); un solo nodo |
| Sello mediante HSM o TPM | Aún no disponible | Solo la interfaz (ADR 0028) |

## Instalación y actualizaciones { #installation-et-mises-a-jour }

| Función | Estado | Observaciones |
| --- | --- | --- |
| MSI para Windows x64, `.pkg` para macOS Apple Silicon, deb y rpm para Linux x86-64 | Disponible (v1.0) | Consulte [Descargar](../installer/index.md) |
| Archivo de la línea de comandos y archivo del servidor (Linux x86-64) | Disponible (v1.0) | |
| Homebrew (cask) | Disponible (v1.1.1) | |
| `SHA256SUMS`, procedencia Sigstore, listas de componentes CycloneDX | Disponible (v1.0) | |
| Manifiesto de los ejecutables firmado con la clave del editor | Disponible (v1.0) | Lo verifican el núcleo y cada cliente |
| Comando de actualización sin conexión (`hirzla mise-a-jour`) | Disponible (v1.0) | Hasta la fecha no se ha publicado ningún paquete `.hirzla-maj` |
| Actualización desde la aplicación | Disponible (v2.3) | Desactivada por defecto; aviso firmado con la clave del editor, huella SHA-384 del instalador verificada; en Linux, solo se indica la versión. Consulte [Actualizaciones](../installer/mise-a-jour.md) |
| Licencia AGPL-3.0-or-later únicamente, sin opción comercial | En vigor desde la 2.3.0; los archivos 1.0.0 a 2.2.0 todavía indican la doble licencia | ADR 0095; consulte [Licencia](../aide/licence.md) |

## Aplicaciones móviles { #applications-mobiles }

| Función | Estado | Observaciones |
| --- | --- | --- |
| Aplicación Android | En desarrollo | Fuera de los archivos publicados (ADR 0080) |
| Aplicación iOS | En desarrollo | Fuera de los archivos publicados (ADR 0090) |

!!! note "En desarrollo"
    Fuera de los archivos publicados: las aplicaciones Android e iOS se compilan desde el código
    fuente, en un equipo de desarrollo. Consulte [Hirzla en un teléfono](../installer/telephones.md).

## Limitaciones conocidas { #limites-connues }

!!! warning "Limitación"
    Estas limitaciones se aplican a la 2.6.1. Recogen las notas de versión y lo que muestra el
    código.

- **Firma de los instaladores**: ni Authenticode en Windows ni firma de Apple en macOS.
  SmartScreen y Gatekeeper muestran advertencias durante la instalación. La firma GPG de
  `SHA256SUMS` solo se adjuntó a la 1.0.0.
- **Nunca se ha publicado ninguna AppImage**. Linux: deb, rpm o archivo de la línea de
  comandos.
- **Arquitecturas**: no hay Windows ARM64, ni Mac Intel, ni Linux ARM.
- **Extensión**: no rellena dentro de un marco, un shadow DOM ni una página `http`; no actualiza
  una contraseña existente; no introduce códigos TOTP. Firefox no está cubierto por las pruebas
  automatizadas.
- **Retirada de un miembro**: sus dispositivos conservan su copia de los casilleros de los que
  se le ha retirado. Cambie las contraseñas que haya podido leer.
- **Borrado al revocar**: es cooperativo; un dispositivo que permanece sin conexión, o un
  cliente modificado, no lo aplica.
- **Eliminación de una bóveda**: no garantiza el borrado físico en un SSD; una bóveda vinculada
  a un servidor sigue registrada en el servidor.
- **Servidor**: los fragmentos de un archivo adjunto retirado todavía no se borran (cuota de
  1 GiB por casillero); `hirzlad` se detiene en el acto con `SIGTERM`, sin evento de parada en
  el registro; ningún comando elimina una cuenta.
- **Número único de API local por entrega** (ADR 0088): todavía no se aplica.
- **Windows Hello y Touch ID** se basan en una criptografía clásica: por eso están desactivados
  por defecto.

Para las limitaciones de seguridad, consulte [Modelo de amenazas y límites](../securite/modele-de-menace.md).
