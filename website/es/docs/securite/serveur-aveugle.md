---
title: Servidor ciego y transparencia de claves
description: "Lo que ve y lo que no ve el servidor hirzlad de Hirzla: cifrado de extremo a extremo, roles basados en claves, registro de transparencia de claves."
---

# Servidor ciego y transparencia de claves

Esta página explica lo que ve el servidor `hirzlad`, lo que no ve y cómo detectan los equipos un
servidor que hiciera trampa. En resumen: `hirzlad` retransmite operaciones cifradas y firmadas en
los equipos; no posee ninguna clave de casillero, no puede leer un secreto ni atribuirse un
derecho, y un registro de transparencia permite a los equipos detectar una clave sustituida.

## Lo que ve `hirzlad` y lo que no ve { #ce-que-voit-hirzlad-et-ce-quil-ne-voit-pas }

| El servidor ve | El servidor no ve |
| --- | --- |
| Los identificadores (aleatorios) de los miembros, de los dispositivos y de los casilleros | El contenido de los secretos, su historial |
| Los tamaños de las operaciones, con relleno | Los títulos, credenciales, direcciones, notas |
| Las horas de conexión, la fecha de la última autenticación (con precisión de un día) | Los nombres de los casilleros |
| El grafo de las operaciones (qué depende de qué), los acuses de compactación | Las claves de casillero y las claves de datos |
| El nombre visible que cada miembro ha elegido (facultativo) | La contraseña maestra, el kit de recuperación |
| Las claves **públicas** de los miembros y de los dispositivos | Las claves privadas |

Además, cada registro se sella por segunda vez con una clave de almacenamiento del servidor,
protegida a su vez por el sello (reparto de Shamir entre depositarios, véase
[Sello y desellado](../administrer/sceau.md)). Un registro desplazado, reordenado o copiado de otro
servidor no se abre. Este segundo sellado no es lo que protege los secretos: ya están cifrados en
el equipo. El registro de auditoría del servidor, en cambio, está en claro por diseño (verificable
sin clave) y no contiene ningún secreto.

Una prueba del repositorio simula un **compromiso total** del servidor (acceso a todo lo que
almacena y a sus claves) y verifica que no desella ningún secreto ni falsifica ninguna concesión.
Otra prueba verifica, bajo `strace`, que `hirzlad` no abre ninguna conexión saliente.

## Roles basados en claves { #des-roles-portes-par-des-cles }

Un derecho no es una fila en una base de datos del servidor: es una clave o una firma.

- **Leer** un casillero exige poseer un sobre de su clave, cifrado en híbrido
  (ML-KEM-1024 + P-384) para uno de sus dispositivos.
- **Escribir** exige una firma de dispositivo que los demás equipos admitan, en función de las
  concesiones ya recibidas.
- Las **concesiones** las firma un propietario del casillero. El servidor no puede fabricarlas.
- Existen seis roles: `Owner` (propietario), `Manager` (gestor), `Editor`, `Reader`,
  `BlindUser` (usuario sin divulgación, para el bastión Hornn) y `Auditor`, asignados casillero
  por casillero. Los niveles de organización y de secreto y los grupos están especificados
  (ADR 0020) y el motor de derechos los entiende, pero ningún cliente los asigna todavía.

El núcleo verifica los derechos antes de emitir una operación; el servidor filtra además, pero su
decisión no es la que protege. Véase [Casilleros compartidos y roles](../equipe/casiers-partages.md).

!!! warning "Limitación"
    La política de la organización (tipos de cuenta, reglas) está firmada, pero la aplica el
    núcleo del equipo: un cliente modificado puede ignorarla.

## El registro de transparencia de claves { #le-registre-de-transparence-des-cles }

En un sistema cifrado de extremo a extremo, el servidor distribuye las claves públicas. Si
sustituyera una, recibiría el siguiente uso compartido. El registro hace detectable esa
sustitución.

### Cómo funciona { #comment-il-fonctionne }

- `hirzlad` mantiene un registro **de solo adición**: clave de cada miembro, certificado de cada
  dispositivo, cada revocación de dispositivo, cada retirada de un miembro de un casillero,
  perfil (nombre visible) de cada miembro.
- Las entradas forman un árbol de Merkle (RFC 9162) en SHA-384. Tras cada adición, el servidor
  firma una **cabeza** (tamaño y raíz) con su clave híbrida, fijada por los equipos.
- Cada equipo en modo Servidor **replica todas las entradas**, recalcula por sí mismo la raíz y
  conserva la última cabeza. Verifica que un destinatario está inscrito, con la clave correcta,
  antes de envolverle una clave de casillero.

### Lo que detecta { #ce-quil-detecte }

| Situación | Lo que hace el equipo |
| --- | --- |
| Una clave de miembro usurpada, o un dispositivo, una revocación o un nombre visible inscritos a su nombre sin que usted los conozca | Alerta; la aplicación propone revocar el dispositivo desconocido |
| Una raíz recalculada distinta, un tamaño que disminuye, una entrada modificada, una regla del registro vulnerada, una cabeza de un par incompatible | Registro marcado como **sospechoso**: ningún nuevo uso compartido ni nueva concesión hasta una decisión del administrador. La lectura y la escritura continúan |
| Una vuelta atrás del servidor (restauración de una copia de seguridad) tras un reinicio | Registro sospechoso |
| Una clave recibida distinta de la inscrita | Sobre rechazado, alerta |
| Una revocación anunciada pero retenida más de una hora | El casillero pasa a solo lectura (congelación) |
| Su propio dispositivo no inscrito en el plazo de una hora | Alerta «inscripción retenida» |

Un registro sospechoso nunca vuelve a ser sano por sí solo. Véase
[Cuarentena, congelación, registro sospechoso](../equipe/alertes.md).

### Lo que no detecta { #ce-quil-ne-detecte-pas }

- **Antes de recibir la primera cabeza**, la verificación se basa en la confianza en el primer
  contacto: compare por un canal externo la huella del servidor al vincularse, y la de un miembro
  antes del primer uso compartido sensible.
- Un equipo nuevo no detecta un servidor restaurado desde una copia de seguridad.
- El registro no dice que el titular de una clave sea la persona que usted cree: solo la huella
  comparada por un canal externo lo demuestra.
- El registro es detección, no prevención: un dispositivo de certificación robado y desbloqueado
  puede inscribir un dispositivo fraudulento; usted recibe un aviso.

!!! warning "Limitación"
    **Intercambio de cabezas entre equipos: parcial.** La especificación prevé que cada equipo
    publique periódicamente su cabeza del registro en una operación `Checkpoint`, para que una
    bifurcación (dos registros distintos mostrados a dos equipos) se pueda demostrar. En la
    2.2.0, el núcleo **verifica** las cabezas `Checkpoint` que recibe, pero **no emite ninguna**.
    Por tanto, una vista divergente mostrada de forma duradera a dos equipos que no se comunican
    no se detecta por este medio. Ningún testigo externo cofirma las cabezas.

Especificación completa:
[`docs/transparence.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/transparence.md) (en
francés).

## Quórum, cuarentena y congelación { #quorum-quarantaine-et-gel }

| Mecanismo | En resumen |
| --- | --- |
| **Quórum** | Un propietario solo puede retirar por sí solo a un propietario más reciente. Retirar a un propietario con más antigüedad exige la aprobación de otros propietarios (2 por defecto, de 2 a 16). Las solicitudes de aprobación pasan por el servidor, selladas; la persona afectada recibe un paquete señuelo del mismo tamaño, para que el servidor no pueda saber a quién afecta |
| **Cuarentena** | Una escritura concurrente con una retirada (escrita «al mismo tiempo») se aparta. Un propietario puede aceptarla; si no, se rechaza automáticamente tras 7 días |
| **Congelación** | Si una revocación anunciada por el registro no llega en el plazo de una hora, el equipo suspende sus escrituras en el casillero y deja de envolver claves para el miembro afectado |

Detalles: [Aprobaciones y quórum](../equipe/accords.md) y
[Cuarentena, congelación, registro sospechoso](../equipe/alertes.md).

## Revocación { #revocation }

- **Revocar un dispositivo**: la clave de miembro firma la revocación, la clave de cada casillero
  afectado se rota, y la lista **Vos appareils** (*Sus dispositivos*) indica los secretos que el
  dispositivo podía leer y que hay que cambiar. En su próxima conexión, el dispositivo revocado
  verifica la revocación y borra sus casilleros compartidos y su vinculación. Este borrado es
  cooperativo: un dispositivo que permanece sin conexión o que ha sido modificado no lo aplica. El
  servidor no puede desencadenarlo sin una revocación firmada con la clave de miembro.
- **Retirar a un miembro de un casillero**: la clave del casillero se rota y los secretos se
  vuelven a sellar a medida que se escriben. Lo que ya ha leído sigue en su poder.

Véase [Sus dispositivos: añadir, revocar, dispositivo perdido](../equipe/appareils.md).
