---
title: Modelo de amenazas y limitaciones
description: "Modelo de amenazas del gestor de contraseñas Hirzla: activos, atacantes, qué está protegido y qué no (equipo comprometido, SSD, revocación)."
---

# Modelo de amenazas y limitaciones

Esta página indica contra quién y contra qué protege Hirzla 2.3.0 sus secretos y, sobre todo,
contra qué no los protege. El punto de partida es pesimista: se supone que el disco, la red, el
servidor y un administrador aislado son hostiles, y que el tráfico de hoy se graba para
descifrarlo más adelante con un ordenador cuántico.

El documento de referencia es
[`docs/modele-de-menace.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/modele-de-menace.md)
(en francés), completado por la
[meta de seguridad](https://github.com/Phdhebde/Hirzla/blob/main/docs/cible-de-securite.md) (en
francés). Ambos documentos datan del 2026-11-15 y van por detrás del código en algunos puntos
(desde entonces se han entregado el desbloqueo por hardware, la congelación, las aprobaciones y la
cuarentena). Esta página refleja la versión 2.3.0.

## Lo que está protegido (los activos) { #ce-qui-est-protege-les-actifs }

- Los secretos, sus metadatos (títulos, direcciones, nombres de casillero) y su historial.
- Las claves: clave del dispositivo, clave de miembro, claves de los dispositivos, claves de
  casillero, claves del servidor, clave del editor.
- Los fragmentos del kit de recuperación y del sello del servidor.
- El registro de auditoría y el registro de transparencia.
- Las concesiones de rol y la lista de dispositivos de cada miembro.
- El estado del modo Servidor en el equipo (clave del servidor fijada, operaciones no enviadas).
- La cadena de entrega: binarios, manifiesto de clientes, paquetes de actualización.

## Los atacantes considerados { #les-attaquants-consideres }

| Atacante | Capacidad | Defensa principal |
| --- | --- | --- |
| Escucha de red, con capacidad cuántica futura | Grabar el tráfico y descifrarlo más tarde | Cifrado híbrido de extremo a extremo (ML-KEM-1024 + P-384), TLS 1.3 híbrido |
| Servidor comprometido, o restaurado desde una copia de seguridad | Leer y modificar todo lo que el servidor almacena; hacer olvidar una revocación | Servidor ciego, operaciones firmadas, registro de transparencia replicado por los equipos |
| Administrador del servidor malintencionado | Atribuirse un rol, sustituir una clave pública | Concesiones firmadas por un propietario, clave del servidor fijada, alerta al miembro |
| Ladrón de un equipo apagado | Copiar la bóveda en frío | Bóveda sellada, Argon2id; revocación solo de ese dispositivo |
| Software malicioso sin derechos de administración | Comunicarse con el núcleo, sustituir un cliente | Canal local autenticado, manifiesto de clientes firmado, núcleo reforzado |
| Sitio de phishing | Obtener un autorrelleno | Autorrelleno en el origen exacto, decidido por el núcleo |
| Miembro o dispositivo retirado | Seguir leyendo o escribiendo | Rotación de la clave del casillero, cuarentena de las escrituras concurrentes con la retirada |
| Propietario de casillero malintencionado | Retirar a los demás propietarios | Quórum para retirar a un propietario con más antigüedad |
| Atacante de la cadena de suministro | Entregar un binario o una actualización con trampa | Dependencias fijadas, `cargo deny`, manifiesto y paquetes con firma híbrida, procedencia Sigstore |
| Autor de un archivo con trampa (KeePass, CSV, exportación, bóveda, fragmento) | Bloquear o agotar el núcleo | Decodificadores estrictos y acotados, 17 objetivos de fuzzing |
| Ladrón de fragmentos | Abrir una bóveda o desellar el servidor | Umbral `t` de Shamir, fragmentos firmados y verificados, intentos frenados |

## Lo que Hirzla garantiza { #ce-que-hirzla-garantit }

- **Confidencialidad frente al servidor y la red**, incluso frente a un adversario cuántico en lo
  que respecta al contenido de los secretos.
- **Integridad y autenticidad** de las operaciones y de las concesiones de rol: se rechaza una
  operación que no esté firmada por un dispositivo admitido.
- **Detección de una clave sustituida** por el servidor, una vez recibido el registro de
  transparencia.
- **Bóveda copiada en frío**: hace falta la contraseña maestra (Argon2id) u otro método de
  desbloqueo inscrito.
- **Cliente no firmado rechazado** por el núcleo en una versión publicada.
- **Actualizaciones sin conexión firmadas**, sin vuelta a una versión anterior por esta vía.
- **Entradas mal formadas acotadas** antes de cualquier cálculo costoso.

## Lo que Hirzla no protege { #ce-que-hirzla-ne-protege-pas }

### El equipo comprometido mientras la bóveda está desbloqueada { #le-poste-compromis-pendant-que-le-coffre-est-ouvert }

Un atacante con derechos de administrador en el equipo, o un software malicioso activo en su
sesión mientras la bóveda está desbloqueada, lee lo que usted lee. Un software de su cuenta también
puede lanzar y controlar un cliente firmado auténtico. El aislamiento del núcleo y el bloqueo
automático reducen la ventana, pero no la cierran.

### Una contraseña maestra débil { #un-mot-de-passe-maitre-faible }

Salvo con una bóveda vinculada al equipo (solo macOS), una bóveda copiada solo está protegida por
Argon2id y por la robustez de su contraseña. Una llave FIDO2 inscrita también abre una copia de la
bóveda en otra máquina, con la llave física y su PIN.

### Windows Hello y Touch ID { #windows-hello-et-touch-id }

Estos dos métodos se basan en RSA y P-256, sin variante poscuántica. Están desactivados por
defecto y requieren aceptar expresamente el riesgo. Véase
[Criptografía poscuántica](cryptographie.md#ce-qui-nest-pas-post-quantique).

### El borrado físico { #leffacement-physique }

En un SSD o en un sistema de archivos con registro por diario, el borrado físico de un archivo no
está garantizado. Eliminar una bóveda del dispositivo retira el acceso a través de la aplicación,
pero no sobrescribe el archivo. La purga borra las claves de datos (borrado criptográfico), sin
garantía sobre las copias que conserve el soporte.

### La memoria { #la-memoire }

La memoria del núcleo no está bloqueada en macOS, en Windows, ni en Linux sin
`LimitMEMLOCK=infinity`. Durante una importación de KeePass, los búferes internos de dos
bibliotecas de análisis (`flate2`, `quick-xml`) no se borran. La vista web de la aplicación
conserva el secreto que usted muestra mientras está en pantalla.

### Lo que ya se ha leído { #ce-qui-a-deja-ete-lu }

Un miembro o un dispositivo retirado conserva lo que ya ha leído o copiado. Una versión escrita en
el mismo momento de su retirada puede seguir siéndole legible. Tras una revocación, cambie las
contraseñas sensibles: la aplicación enumera los secretos afectados.

### El dispositivo revocado sin conexión { #lappareil-revoque-hors-ligne }

El borrado de un dispositivo revocado (2.1.0) es **cooperativo**: el dispositivo borra sus
casilleros compartidos en su próxima conexión, tras verificar la revocación firmada con la clave
de miembro. Un dispositivo que permanece sin conexión, o un cliente modificado, no lo aplica. La
retirada de un miembro de un casillero aún no borra ese casillero de sus dispositivos.

### La confianza en el primer contacto { #la-confiance-au-premier-contact }

Antes de que el equipo haya recibido la primera cabeza del registro de transparencia, un servidor
malintencionado puede sustituir una clave: solo una comparación de huellas por un canal externo
(de viva voz, por teléfono) lo detecta. Compare la huella del servidor al vincularse, y la de un
miembro antes de confiarle un casillero sensible. Un equipo nuevo tampoco detecta un servidor
restaurado desde una copia de seguridad.

### La vuelta atrás de una bóveda local { #le-retour-en-arriere-dun-coffre-local }

Sustituir el archivo de la bóveda por una copia más antigua no se detecta sin conexión: no se usa
ningún contador de hardware. En modo Servidor, la sincronización lo pone de manifiesto.

### Los metadatos que ve el servidor { #les-metadonnees-vues-par-le-serveur }

Identificadores de los casilleros y de los miembros, tamaños (con relleno), horas de conexión,
grafo de las operaciones, acuses de compactación, fecha de la última autenticación con precisión
de un día. Véase [Servidor ciego](serveur-aveugle.md).

### Los propietarios de casillero { #les-proprietaires-de-casier }

Un propietario antiguo malintencionado que actúe primero se impone. Con dos propietarios y el
quórum por defecto de 2, el más reciente no puede retirar al más antiguo.

### Un dispositivo de certificación robado y desbloqueado { #un-appareil-de-certification-vole-et-deverrouille }

Puede certificar dispositivos fraudulentos en nombre del miembro. Esto se **detecta** (alerta
«dispositivo desconocido inscrito a su nombre»), pero no se impide. Revoque el dispositivo
fraudulento.

### La cadena de entrega { #la-chaine-de-livraison }

- La clave del editor firma los manifiestos de clientes en la cadena de integración de GitHub,
  donde se guarda como secreto (riesgo aceptado,
  [ADR 0073](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0073-signature-des-manifestes-dans-la-ci.md),
  en francés).
- Ninguna verificación en línea: un certificado o una clave revocados siguen aceptándose hasta la
  actualización siguiente.
- La búsqueda de nuevas versiones de la aplicación de escritorio
  ([ADR 0094](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0094-mise-a-jour-depuis-une-source-configuree.md),
  en francés) está desactivada por defecto. Cuando la activa el usuario, la política de la
  organización o el archivo de administración del equipo, solo confía en un aviso de versión
  firmado con la clave del editor y verifica la huella SHA-384 del instalador antes de
  ejecutarlo. Un origen cortado o desviado puede retener los nuevos avisos, pero no falsificar
  ninguno: se señala como «mudo» tras 30 días sin respuesta o cuando el aviso caduca.
- Quien pueda escribir en el directorio de instalación puede reinstalar una versión completa más
  antigua. Los instaladores (MSI, deb, rpm, pkg) no impiden una vuelta atrás.

### Señuelos y otras funciones anunciadas no programadas { #leurres-et-autres-fonctions-annoncees-non-codees }

!!! warning "Aún no disponible"
    Especificado pero aún no programado: las **credenciales señuelo** (trampas para ladrones),
    anunciadas en `docs/architecture.md`, no existen; solo hay reservado un tipo de evento de
    auditoría y nunca se emite. Del mismo modo, la aprobación de un dispositivo antes del
    desellado (ADR 0084, propuesto) y el asignador de memoria bloqueada (ADR 0060, propuesto) no
    tienen ningún código.

### El resto { #le-reste }

- **Denegación de servicio**: acotada por cuotas y plazos, sin garantía de resistencia.
- **Canales laterales físicos** (emanaciones, consumo): fuera del perímetro; el código compara
  los secretos en tiempo constante.
- **Dependencias sin auditoría publicada**: `argon2` y `vsss-rs`. SQLite, escrito en C, lee el
  archivo de la bóveda, que puede proceder de un tercero.
- **Aplicaciones móviles**: fuera de los archivos publicados. En iOS, el núcleo se ejecuta en el
  proceso de la aplicación (sin aislamiento por proceso).

!!! note "En desarrollo"
    Fuera de los archivos publicados: aplicaciones Android e iOS. Esta página no las cubre.

## Hipótesis de uso { #hypotheses-dusage }

Estas protecciones se mantienen si:

- el sistema del equipo no está comprometido a nivel de administrador mientras la bóveda está
  desbloqueada;
- solo el administrador puede escribir en el directorio de los ejecutables;
- usted elige una contraseña maestra robusta;
- los depositarios del kit o del sello guardan sus fragmentos por separado y sin conexión;
- las huellas se comparan por un canal externo antes del primer uso compartido sensible.

Véase también [Cuarentena, congelación, registro sospechoso](../equipe/alertes.md) y
[Sus dispositivos](../equipe/appareils.md).
