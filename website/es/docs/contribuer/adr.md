---
title: Decisiones de arquitectura (ADR)
description: "Todas las decisiones de arquitectura (ADR) de Hirzla, gestor de contraseñas poscuántico: número, título, estado real, enlace y resumen."
---

# Decisiones de arquitectura (ADR)

Esta página enumera todas las decisiones de arquitectura (ADR) del repositorio de Hirzla, con su
estado real a 22 de diciembre de 2026 y un resumen de una línea. Cada ADR es un archivo de
[`docs/adr/`](https://github.com/Phdhebde/Hirzla/tree/main/docs/adr) (en francés): contexto,
decisión, consecuencias y alternativas descartadas. Los títulos de la tabla están traducidos;
los documentos enlazados solo existen en francés.

Un ADR «aceptado» no está necesariamente programado ni distribuido: el
[estado de las funciones](../decouvrir/fonctions.md) indica lo que está disponible en una versión
publicada.

## Estados { #statuts }

| Estado | Significado |
| --- | --- |
| propuesto | Redactado, todavía no decidido por el mantenedor. No hay nada garantizado. |
| aceptado | Decisión tomada. El texto precisa a veces una reserva («en principio», «pendiente de confirmar»). |
| sustituido | Decisión abandonada en favor de un ADR más reciente, conservada como historial. |

## Decisiones pendientes { #decisions-en-attente }

Estos ADR no están decididos, o no del todo:

| ADR | Objeto | Estado |
| --- | --- | --- |
| 0050 | Alcance de la evaluación CSPN | propuesto |
| 0060 | Asignador bloqueado y borrado para el núcleo | propuesto, no hay nada programado |
| 0083 | Firma de la aplicación Android | propuesto |
| 0091 | Eliminar una bóveda, parte B (salida del servidor) | parte A aceptada y distribuida, parte B propuesta |
| 0093 | Cuotas y parada de `hirzlad` | propuesto; puntos 1 a 3, 6 y 7 programados, puntos 4 y 5 por decidir |
| 0097 | Código no conectado, prueba de coherencia, longitud de la contraseña maestra | punto 4 (12 caracteres, exigidos por el núcleo) aceptado y programado; puntos 1 a 3 propuestos |
| 0098 | Android: abrir «Unirme a mi cuenta» con el enlace de invitación leído en un código QR | aceptado y programado; apertura desde la cámara y lectura de un código denso **sin verificar** en un teléfono real |

Aceptados con reserva: 0011 y 0088 «en principio»; 0051 a 0056 y 0061 «recomendación
implementada, pendiente de confirmación por el mantenedor». Aceptados pero no programados: 0017,
0022 (transporte TLS), 0029, 0030, 0084.

## Todos los ADR { #tous-les-adr }

| N.º | Título | Estado | Resumen |
| --- | --- | --- | --- |
| [0000](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0000-modele.md) | Modelo | plantilla | Se copia para proponer una decisión. |
| [0001](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0001-rust-et-tauri.md) | Rust para todo el producto, Tauri para la interfaz | aceptado | Todo código que toca los secretos está en Rust; Tauri 2 para la aplicación. |
| [0002](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0002-suite-hybride.md) | Suite criptográfica híbrida V1 | aceptado, por revalidar frente a las guías de la ANSSI (la agencia nacional de ciberseguridad de Francia) antes de congelarla | P-384 + ML-KEM-1024, P-384 + ML-DSA-87, AES-256-GCM, HKDF-SHA-512, Argon2id. |
| [0003](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0003-serveur-aveugle.md) | Cifrado de extremo a extremo, servidor ciego | aceptado | Todo cifrado y descifrado tiene lugar en el núcleo; `hirzlad` no tiene ninguna clave útil. |
| [0004](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0004-roles-portes-par-des-cles.md) | Los roles se materializan en claves | aceptado | Leer es poseer la clave del casillero; escribir y gestionar es firmar operaciones admitidas. |
| [0005](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0005-synchronisation-par-operations.md) | Sincronización «local primero» mediante un registro de operaciones cifradas | aceptado, protocolo por especificar | Operaciones cifradas y firmadas, fusión determinista en cada equipo. |
| [0006](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0006-deverrouillage-materiel.md) | Desbloqueo vinculado al hardware | aceptado, por prototipar; completado por 0011 | Chip del equipo o llave FIDO2, contraseña y Argon2id como recurso. |
| [0007](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0007-noyau-isole.md) | El núcleo se ejecuta en su propio proceso | aceptado | Núcleo aislado, canal local autenticado, memoria protegida. |
| [0008](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0008-transparence-des-cles.md) | Transparencia de claves | aceptado, enmendado | Registro en el que solo se añaden entradas, verificado antes de todo envoltorio de clave. |
| [0009](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0009-bibliotheques-cryptographiques.md) | Bibliotecas criptográficas | aceptado | AWS-LC mediante `aws-lc-rs` como base. |
| [0010](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md) | Mecanismos criptográficos impuestos por terceros | aceptado | TOTP, llaves de acceso y otros mecanismos de interoperabilidad siguen siendo clásicos, como excepción declarada. |
| [0011](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0011-cles-par-appareil.md) | Claves por dispositivo, certificadas por la clave del miembro | aceptado en principio, detalles por revisar | Cada dispositivo tiene sus pares híbridos, certificados por la clave del miembro. |
| [0012](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0012-argon2id-et-partage-de-secret.md) | Bibliotecas para Argon2id y la compartición de secretos de Shamir | aceptado | RustCrypto `argon2` y una biblioteca de Shamir. |
| [0013](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0013-dependances-du-coffre.md) | Dependencias de `hirzla-vault`: SQLite, CBOR, Unicode y URL | aceptado | SQLite incrustado, CBOR canónico, normalización Unicode, análisis de URL. |
| [0014](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0014-cle-materielle.md) | Custodia por hardware de la clave del dispositivo y contador monótono | aceptado, enmendado por 0075 | Reglas de combinación del hardware y de la contraseña. |
| [0015](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0015-canal-local-et-appels-systeme.md) | Canal local del núcleo y llamadas al sistema de refuerzo | aceptado | Socket Unix privado o tubería con nombre restringida, refuerzo del proceso. |
| [0016](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0016-presse-papiers-de-la-cli.md) | Portapapeles y escritura en el terminal en la CLI | aceptado | Copia excluida del historial, borrada tras un plazo si no ha cambiado. |
| [0017](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0017-souches-et-passe-causal.md) | Remanentes y pasado causal tras la compactación | aceptado (el texto se declara no implementado) | Lo que una compactación conserva del pasado podado. |
| [0018](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0018-frontiere-synchronisation-autorisation.md) | Frontera entre sincronización y autorización, anclaje de la génesis | aceptado | Reparto de los controles entre `hirzla-sync` y `hirzla-access`. |
| [0019](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0019-construction-du-registre-de-transparence.md) | Construcción del registro de transparencia | aceptado | Árbol de Merkle según la RFC 9162. |
| [0020](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0020-roles-a-trois-niveaux-et-groupes.md) | Roles en tres niveles, grupos y acciones sensibles | aceptado | Organización, casillero, secreto; grupos; acciones entre varios. |
| [0021](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0021-journal-d-audit.md) | Registro de auditoría: cadena, guardianes, puntos de control y uso de los secretos | aceptado | Registro encadenado y firmado, puntos de control verificables sin conexión. |
| [0022](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0022-transport-syslog-tls.md) | Transporte syslog sobre TLS hacia el SIEM | aceptado, transporte no programado | Formato syslog escrito; el envío TLS queda a cargo del sitio. |
| [0023](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0023-choix-du-lot-d-integration-sync-access.md) | Elección del lote de integración de `hirzla-sync` y `hirzla-access` | aceptado | Orden de integración, revocación de dispositivo monótona. |
| [0024](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0024-application-de-poste.md) | Aplicación de escritorio: envoltorio Tauri, interfaz sin framework | aceptado, enmendado por 0071 | Proceso Rust cliente del núcleo y vista web aislada. |
| [0025](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0025-import-keepass.md) | Importación de las bases de KeePass (KDBX) | aceptado | Importación CSV en la aplicación, base KDBX leída por el propio núcleo. |
| [0026](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0026-extension-et-verification-de-l-origine.md) | Extensión de navegador: gesto, marco principal y verificación del origen | aceptado, § 1 enmendado por 0079 | Autorrelleno solo tras un gesto, marco principal, origen exacto en https. |
| [0027](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0027-json-de-l-hote-natif.md) | JSON del host de mensajería nativa, escrito a mano | aceptado | Subconjunto estricto de JSON, sin dependencias. |
| [0028](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0028-serveur-hirzlad.md) | Servidor `hirzlad`: TLS, dependencias, almacenamiento, sello, administración | aceptado | Base del servidor; TLS híbrido en X25519MLKEM768, desviación declarada. |
| [0029](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0029-replication-trois-noeuds.md) | Replicación de `hirzlad` en tres nodos | aceptado, no programado | Replicación Raft de los registros. |
| [0030](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0030-transport-ssh-de-la-rotation.md) | Transporte SSH del agente de rotación | aceptado (el texto se declara no implementado) | Interfaz de transporte de la rotación de contraseñas. |
| [0031](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0031-membre-machine-et-autorisation-hornn.md) | Miembro máquina y autorización de sesión Hornn | aceptado | Un agente es un miembro ordinario, autorizado sesión a sesión por Hornn. |
| [0032](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0032-client-serveur-du-noyau.md) | Cliente del servidor en el núcleo y API local v4 | aceptado | El propio núcleo se comunica con el servidor. |
| [0033](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0033-verrouillage-veille-et-session.md) | Bloqueo al suspender y al bloquear la sesión | aceptado | La bóveda se bloquea al suspender el equipo y al bloquear la sesión. |
| [0034](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0034-kit-de-recouvrement.md) | Kit de recuperación con quórum en modo Self | aceptado | Fragmentos de Shamir firmados; un umbral vuelve a abrir la bóveda. |
| [0040](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0040-persistance-du-mode-serveur.md) | Persistencia del modo Servidor: registro local, pasado podado, compactación estable | aceptado | Lo que el equipo conserva del modo Servidor. |
| [0041](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0041-ecrans-du-mode-serveur.md) | Pantallas del modo Servidor: estado del registro, derechos mostrados, API v4 ampliada | aceptado | Los derechos mostrados son los que calcula el núcleo. |
| [0042](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0042-signature-des-clients-du-noyau.md) | Verificación de la firma de los clientes del núcleo | aceptado | El núcleo solo sirve a los clientes del manifiesto firmado por el editor. |
| [0043](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0043-mises-a-jour-hors-ligne-signees.md) | Actualizaciones sin conexión firmadas | aceptado | Paquete único firmado con la clave híbrida del editor, sin red. |
| [0044](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0044-accords-et-quorum-du-mode-serveur.md) | Aprobaciones y quórum del modo Servidor | aceptado | Solicitudes y aprobaciones en texto para retirar a un propietario más antiguo. |
| [0045](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0045-quarantaine-gel-et-delais.md) | Cuarentena, congelación de escrituras y plazos de una hora en el núcleo | aceptado | Operaciones sospechosas apartadas, escrituras congeladas si falta una revocación. |
| [0046](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0046-lien-d-invitation.md) | Enlace de invitación al servidor y envoltorio de texto | aceptado | Un enlace `hirzla-invitation:` contiene dirección, autoridad y huella. |
| [0047](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0047-purge-des-operations-tardives.md) | `hirzlad`: borrado de los cuerpos de operaciones tardías al cabo de 30 días | aceptado, duración configurable desde 0058 | Purga de las operaciones que llegan demasiado tarde. |
| [0048](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0048-synchronisation-de-fond-de-l-application.md) | Sincronización en segundo plano en la aplicación de escritorio | aceptado | Sincronización periódica gestionada por la aplicación. |
| [0050](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0050-perimetre-et-configuration-evaluee-cspn.md) | Alcance y configuración evaluada de la CSPN | **propuesto** | Evaluar lo que existe y está probado, y decirlo. |
| [0051](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0051-bornes-de-connexion-de-hirzlad.md) | Límites de conexión de `hirzlad` | aceptado, pendiente de confirmar | Límites de conexiones por puerto y por origen. |
| [0052](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0052-prototypes-materiels-hors-des-binaires-livres.md) | Prototipo TPM fuera de los binarios distribuidos | aceptado, pendiente de confirmar | El TPM sigue siendo un prototipo desactivado. |
| [0053](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0053-outil-d-administration-de-hirzlad.md) | Herramienta de administración de `hirzlad` en línea de comandos | aceptado, pendiente de confirmar | Subcomando `hirzlad admin`. |
| [0054](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0054-verrouillage-memoire-du-noyau-sous-linux.md) | Bloqueo de la memoria del núcleo en Linux sin privilegios | aceptado, pendiente de confirmar | Memoria bloqueada si el límite del sistema lo permite; advertencia en caso contrario. |
| [0055](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0055-verification-du-noyau-par-ses-clients.md) | Verificación de la firma del núcleo por sus clientes | aceptado, pendiente de confirmar | Cada cliente verifica el núcleo antes de comunicarse con él. |
| [0056](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0056-nomenclature-et-compilation-reproductible.md) | Lista de materiales de software (SBOM) y compilación reproducible | aceptado, pendiente de confirmar | CycloneDX y doble compilación comparada. |
| [0057](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0057-stable-pousse-aux-sessions-ouvertes.md) | `hirzlad` envía `Stable` a las sesiones ya abiertas | aceptado | El servidor señala el estado estable a los equipos conectados. |
| [0058](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0058-retention-des-operations-tardives-configurable.md) | Duración de retención de las operaciones tardías configurable | aceptado | `--late-retention-days`, de 8 a 365 días, 30 por defecto. |
| [0059](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0059-revocation-d-un-appareil-depuis-une-alerte.md) | Revocar un dispositivo desde una alerta de seguridad | aceptado, partes 1 y 2; parte 3 aplazada | Botón de revocación desde la alerta del registro. |
| [0060](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0060-allocateur-verrouille.md) | Asignador bloqueado y borrado para el núcleo | **propuesto** | Elección de un asignador que bloquee y borre la memoria. |
| [0061](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0061-nomenclature-des-paquets-npm.md) | Lista de materiales de los paquetes npm de la interfaz y de la extensión | aceptado, pendiente de confirmar | SBOM de los paquetes npm. |
| [0062](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0062-licence-apache-2.md) | Licencia del producto: Apache 2.0 | sustituido por 0074 | Apache 2.0 del 2026-11-15 al 2026-11-17. |
| [0063](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0063-signature-des-livraisons-sans-certificat-payant.md) | Firma de las distribuciones sin certificado de pago | aceptado | La raíz de confianza es la clave híbrida del editor, no un certificado comercial. |
| [0064](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0064-flux-de-livraison-en-deux-temps.md) | Flujo de distribución en dos fases | aceptado, sustituido en parte por 0073 | Compilación y, después, publicación de un borrador de versión. |
| [0065](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0065-manifeste-des-clients-hors-du-paquet-macos.md) | Manifiesto de clientes fuera del paquete de la aplicación en macOS | aceptado | Manifiesto en `/Library/Application Support/Hirzla/`, solo paquete `.pkg`. |
| [0066](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0066-revocation-d-un-appareil-sans-casier-porteur.md) | Revocar un dispositivo que no figura en ningún casillero que tenga el equipo | aceptado (opción B) | Mensaje de equipo que deposita la revocación. |
| [0067](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0067-connexions-ssh-et-rdp.md) | Conexiones SSH y RDP: formato de la bóveda v2 y API local v6 | aceptado | Secretos de tipo conexión, con host de salto y huella del host. |
| [0068](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0068-generateur-de-mots-de-passe.md) | Generador de contraseñas: modos, reglas, entropía, perfiles | aceptado | Sorteo uniforme por rechazo, cinco modos, perfiles, entropía mostrada. |
| [0069](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0069-nom-affiche-des-membres.md) | Nombre visible de un miembro | aceptado | Perfil firmado inscrito en el registro; no prueba nada. |
| [0070](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0070-demandes-d-accord-transportees-par-le-serveur.md) | Solicitudes de aprobación transportadas selladas por el servidor | aceptado | Correo de aprobaciones sellado, con paquetes de cobertura. |
| [0071](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0071-zone-de-notification-et-fenetre-de-deverrouillage.md) | Área de notificación y ventana de desbloqueo | aceptado | Cerrar la ventana ya no bloquea; la ventana reducida no está programada. |
| [0072](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0072-saisie-automatique-dans-les-applications.md) | Escritura automática en las aplicaciones del equipo | aceptado | Pulsaciones simuladas en la ventana en primer plano (Windows, X11). |
| [0073](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0073-signature-des-manifestes-dans-la-ci.md) | Firma de los manifiestos de clientes en la CI | aceptado, riesgo aceptado | La clave del editor firma en el flujo de GitHub, sobre la etiqueta de versión. |
| [0074](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0074-double-licence-agpl-et-commerciale.md) | Doble licencia: AGPL 3.0 o posterior, y licencia comercial | sustituido por 0095 | Vigente del 2026-11-17 al 2026-12-12. |
| [0075](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0075-deverrouillage-par-windows-hello-touch-id-et-fido2.md) | Desbloqueo con Windows Hello, Touch ID y llave FIDO2 | aceptado, enmienda 0014 y 0071 | Métodos de hardware; Windows Hello y Touch ID desactivados por defecto. |
| [0076](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0076-dossiers-dans-les-casiers.md) | Carpetas en los casilleros: formato de la bóveda v3 y API local v11 | aceptado | Árbol de organización sin claves ni derechos. |
| [0077](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0077-export-chiffre-d-un-casier.md) | Exportación cifrada de un casillero, sin modo Servidor | aceptado | Archivo cifrado con contraseña, importado como nuevo casillero. |
| [0078](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md) | Códigos TOTP: cálculo en el núcleo y API local v13 | aceptado | El núcleo calcula los códigos; la semilla no sale. |
| [0079](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0079-cles-d-acces-passkeys.md) | Llaves de acceso (passkeys): cálculo en el núcleo, API local v14 y extensión | aceptado | El núcleo firma los desafíos; modo desactivado por defecto en la extensión. |
| [0080](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0080-application-android.md) | Aplicación Android | aceptado | Tauri 2 y servicio `:core` separado; en desarrollo. |
| [0081](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0081-enrolement-d-un-appareil.md) | Registro de un dispositivo a través del servidor | aceptado | Punto de encuentro identificado por el código de control; cada dispositivo conserva su casillero personal. |
| [0082](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0082-modifier-les-adresses-et-les-etiquettes.md) | Modificar las direcciones y las etiquetas de un secreto: API local v15 | aceptado (función distribuida en la 1.2.0) | Direcciones web y etiquetas modificables. |
| [0083](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0083-signature-de-l-application-android.md) | Firma y distribución de la aplicación Android | **propuesto** | Clave de firma Android dedicada. |
| [0084](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0084-accord-d-un-appareil-avant-descellement.md) | Aprobación de un dispositivo antes del desellado, activación por el servidor | aceptado, no hay nada programado | Un segundo dispositivo aprueba cada desellado. |
| [0085](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0085-plusieurs-coffres-par-appareil.md) | Varias bóvedas por dispositivo, un núcleo por bóveda | aceptado | Hasta 16 bóvedas, cada una con su núcleo. |
| [0086](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0086-types-de-compte-et-politique-d-organisation.md) | Tipos de cuenta, política de la organización, dispositivos de aprobación | aceptado (2026-12-03) | Tipos de cuenta y política firmados por los propietarios de la organización; lote A distribuido en la 2.3.0. |
| [0087](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0087-coffre-lie-au-poste.md) | Bóveda vinculada al equipo: contraseña combinada con el hardware | aceptado (opción C) | La contraseña por sí sola ya no abre la bóveda; macOS y Android primero. |
| [0088](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0088-une-version-d-api-locale-par-livraison.md) | Una sola versión de la API local por distribución | aceptado en principio, no aplicado | Un número de API único por versión publicada. |
| [0089](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0089-effacement-d-un-appareil-revoque.md) | Borrado de un dispositivo revocado | aceptado | El dispositivo revocado borra sus casilleros compartidos tras la verificación. |
| [0090](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0090-application-ios.md) | Aplicación iOS | aceptado | SwiftUI nativo, núcleo en un hilo, ABI C; en desarrollo. |
| [0091](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0091-suppression-d-un-coffre.md) | Eliminar una bóveda del dispositivo | parte A aceptada; **parte B propuesta** | Eliminación local distribuida en la 2.2.0; salida del servidor no programada. |
| [0092](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0092-memoriser-la-cible-d-un-remplissage.md) | Memorizar el destino de un autorrelleno confirmado | aceptado | Casilleros compartidos ofrecidos al rellenar. |
| [0093](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0093-quotas-des-morceaux-trames-et-arret-de-hirzlad.md) | Cuotas de fragmentos, tramas previas a la autenticación, bloqueo y parada de `hirzlad` | **propuesto** (puntos 1 a 3, 6 y 7 programados) | Límites de recursos del servidor; parada limpia y purga por decidir. |
| [0094](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0094-mise-a-jour-depuis-une-source-configuree.md) | Actualización desde una fuente configurada | aceptado (2026-12-08) | Desactivada de forma predeterminada; aviso de versión firmado con la clave del editor; distribuida en la 2.3.0. |
| [0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md) | Licencia: solo AGPL 3.0 o posterior, fin de la licencia comercial | aceptado (2026-12-12), sustituye a 0074 | Una sola licencia; se mantiene el CLA. |
| [0096](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0096-langues-de-l-interface.md) | Idiomas de la interfaz | aceptado (2026-12-12) | Francés, inglés, español, italiano y alemán; distribuido en la 2.3.0, aplicaciones móviles en francés. |
| [0097](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0097-code-non-branche-et-longueur-du-mot-de-passe-maitre.md) | Código especificado pero no conectado, prueba de coherencia y longitud de la contraseña maestra | **aceptado en parte** | Sacar de las compilaciones el código sin llamadas y exigir 12 caracteres como mínimo en el núcleo. |
| [0098](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0098-ouvrir-rejoindre-par-le-lien-d-invitation.md) | Android: abrir «Unirme a mi cuenta» con el enlace de invitación leído en un código QR | aceptado | La cámara lee el código QR del equipo y abre Hirzla con el enlace ya rellenado. |
| [0099](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0099-lecture-de-la-boite-aux-lettres-avant-auth.md) | Leer el buzón antes de `Auth` sin vaciarlo | aceptado (2026-12-23) | Un par no autenticado ya no puede retirar el mensaje de un dispositivo. |
| [0102](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0102-journal-d-audit-du-serveur-rotation-et-echecs-regroupes.md) | Registro de auditoría del servidor: rotación y fallos agrupados | aceptado (2026-12-23) | El registro cambia de archivo a partir de cierto tamaño; un desconocido ya no puede llenarlo. |

## Huecos en la numeración { #trous-de-numerotation }

Los números **0035 a 0039** y **0049** nunca se han utilizado: no hay rastro de ellos en el
historial ni en los documentos. Simplemente se saltaron.

## Proponer un ADR { #proposer-un-adr }

El procedimiento está en [Contribuir](index.md#quand-proposer-un-adr).
