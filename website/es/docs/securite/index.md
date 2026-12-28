---
title: Cómo protege Hirzla sus secretos
description: "Cómo protege sus secretos el gestor de contraseñas Hirzla: núcleo aislado, cifrado poscuántico local, servidor ciego y sin telemetría."
---

# Cómo protege Hirzla sus secretos

Esta página resume las protecciones de Hirzla 2.4.0 y remite a las páginas detalladas. En pocas
palabras: sus secretos se cifran y descifran en su equipo, en un proceso separado (el núcleo) que
es el único que posee las claves. El servidor `hirzlad`, en modo Servidor, solo retransmite datos
cifrados y no posee ninguna clave capaz de abrirlos.

Diseñado según las recomendaciones de la ANSSI (la agencia nacional de ciberseguridad de
Francia). Hasta la fecha no ha obtenido ninguna certificación ni cualificación. No se ha
realizado ninguna auditoría externa (véase [Pruebas, revisión y evaluación](evaluation.md)).

## Un núcleo aislado posee las claves { #un-noyau-isole-detient-les-cles }

El núcleo `hirzla-core` es un proceso distinto de la aplicación, de la extensión y de la línea de
comandos. Desde la 2.1.0, cada bóveda desbloqueada tiene su propio núcleo (16 bóvedas como máximo).

- Los clientes se comunican con él por un canal local: socket Unix en un directorio `0700` en
  Linux y macOS, tubería con nombre en Windows. No se abre ningún puerto TCP.
- El núcleo verifica la cuenta del cliente y después su ejecutable: en una versión publicada,
  cada cliente debe figurar en el **manifiesto de clientes** firmado con la clave del editor. Del
  mismo modo, cada cliente verifica el núcleo antes de enviarle nada. No se trata de una firma
  Authenticode o de Apple (véase [Verificar una descarga](verifier.md)).
- La extensión del navegador recibe un perfil restringido: no puede listar la bóveda, solo lee
  las credenciales del origen exacto de la página y nunca ve la contraseña maestra.
- El proceso se refuerza según el sistema:

| Sistema | Refuerzo del núcleo |
| --- | --- |
| Linux | Volcado de memoria prohibido (`PR_SET_DUMPABLE` a 0, lo que también cierra `ptrace` al mismo usuario), archivo `core` desactivado, memoria bloqueada con `mlockall` **solo si** el límite `RLIMIT_MEMLOCK` lo permite |
| macOS | Depuración rechazada (`PT_DENY_ATTACH`), archivo `core` desactivado, memoria no bloqueada |
| Windows | Derechos de acceso al proceso restringidos (lectura y escritura de su memoria denegadas a los demás procesos); protección parcial, porque la cuenta propietaria puede modificar esos derechos; memoria no bloqueada, volcado de memoria no prohibido |

!!! warning "Limitación"
    En macOS, en Windows, y en Linux sin `LimitMEMLOCK=infinity` (o equivalente), la memoria del
    núcleo no está bloqueada: un secreto puede escribirse en el archivo de intercambio de memoria.
    En Linux, `hirzla status` lo indica. Use un archivo de intercambio cifrado.

## El cifrado se hace en el equipo { #le-chiffrement-se-fait-sur-le-poste }

Cada versión de un secreto se cifra en AES-256-GCM con su propia clave, envuelta a su vez por la
clave de su casillero. Las claves de casillero se transmiten a los demás dispositivos mediante un
establecimiento de claves **híbrido**: curva elíptica P-384 y ML-KEM-1024 (FIPS 203), combinados
de forma que haya que romper ambos. Toda firma es también híbrida: ECDSA P-384 y ML-DSA-87
(FIPS 204), y ambas deben ser válidas.

La bóveda local está sellada con una clave protegida por su contraseña maestra, derivada con
Argon2id. Detalles, bibliotecas y excepciones clásicas:
[Criptografía poscuántica](cryptographie.md).

## El servidor es ciego { #le-serveur-est-aveugle }

En modo Servidor, `hirzlad` almacena y retransmite operaciones cifradas y firmadas. No posee
ninguna clave de casillero: un servidor totalmente comprometido no desella ningún secreto y no
puede atribuirse un rol. En cambio, sí ve metadatos (identificadores, tamaños, horas, grafo de
las operaciones). Véase [Servidor ciego y transparencia de claves](serveur-aveugle.md).

## Los derechos los llevan las claves { #les-droits-sont-portes-par-des-cles }

Leer un casillero exige poseer un sobre de su clave, cifrado para su dispositivo. Escribir exige
una firma de dispositivo que los demás miembros acepten. Retirar a un miembro rota la clave del
casillero. Un **registro de transparencia** permite a cada equipo detectar una clave pública
sustituida por el servidor.

## Sin conexión y sin telemetría { #hors-ligne-sans-telemetrie }

- El modo Self funciona sin ninguna red. El modo Servidor solo contacta con el servidor que usted
  ha configurado.
- Ninguna telemetría, ningún CDN, ninguna verificación de certificados en línea.
- La búsqueda de nuevas versiones de la aplicación de escritorio (ADR 0094) está desactivada por
  defecto: nada sale del equipo hasta que el usuario, la política de la organización o el archivo
  de administración del equipo la activa. El aviso de versión está firmado con la clave del editor
  y la huella SHA-384 del instalador se verifica antes de ejecutarlo. En una red aislada, nada
  cambia: paquete de actualización sin conexión firmado e instalador.
- `hirzlad` no abre ninguna conexión saliente: una prueba lo ejecuta bajo `strace` durante un
  ciclo de vida completo y falla en el primer `connect`.
- Si designa el servidor por un nombre, el equipo lo resuelve con el DNS del sistema: la consulta
  es visible en la red. En una red sensible, use una dirección IP.

## Lo que el usuario ve a diario { #ce-que-lutilisateur-voit-au-quotidien }

| Protección | Comportamiento por defecto |
| --- | --- |
| Bloqueo automático | Tras 300 s de inactividad (ajustable de 30 s a 24 h), al suspender el equipo, al bloquear la sesión |
| Portapapeles | Se borra tras 30 s (ajustable de 5 a 600 s), solo si su contenido no ha cambiado entretanto |
| Intentos de contraseña | 3 fallos libres y después una espera creciente hasta 300 s |
| Autorrelleno | En el origen exacto registrado, decidido por el núcleo |

!!! warning "Limitación"
    En Linux, el bloqueo al suspender y al bloquear la sesión depende de la aplicación de
    escritorio: debe estar en ejecución. Las notificaciones de suspensión de Windows y de macOS no
    se han probado en un parque de equipos reales.

## Para saber más { #pour-aller-plus-loin }

| Página | Pregunta |
| --- | --- |
| [Criptografía poscuántica](cryptographie.md) | ¿Qué algoritmos, qué bibliotecas, qué no es poscuántico? |
| [Modelo de amenazas y limitaciones](modele-de-menace.md) | ¿Contra quién protege Hirzla y contra qué no protege? |
| [Servidor ciego y transparencia de claves](serveur-aveugle.md) | ¿Qué ve `hirzlad` y qué detecta el registro? |
| [Verificar una descarga](verifier.md) | ¿Cómo comprobar que un archivo procede realmente del editor? |
| [Pruebas, revisión y evaluación](evaluation.md) | ¿Qué se ha probado, revisado y evaluado? |
| [Comunicar una vulnerabilidad](signaler.md) | ¿Cómo comunicar una vulnerabilidad? |

Presentación general del producto: [hirzla.fr](https://hirzla.fr/es/).
