---
title: Modo Self y modo Servidor
description: Hirzla funciona por sí solo en un equipo (modo Self, sin conexión) o conectado a un servidor hirzlad autoalojado (modo Servidor) para compartir casilleros.
---

# Modo Self y modo Servidor

Hirzla tiene dos modos. En **modo Self**, su bóveda vive en su equipo, sin servidor ni cuenta, y
Hirzla no abre ninguna conexión de red. En **modo Servidor**, la misma bóveda está conectada a un
servidor `hirzlad` alojado por su organización, que sincroniza y comparte casilleros sin poder
leer su contenido.

La aplicación, el formato de la bóveda y el cifrado son los mismos en ambos modos.

| | Modo Self | Modo Servidor |
| --- | --- | --- |
| Para quién | Una persona, un equipo aislado | Un equipo de trabajo, una organización, un centro sensible |
| Dónde están los secretos | En la bóveda local del equipo | En la bóveda local de cada dispositivo; los **casilleros compartidos** tienen además una copia cifrada en el servidor |
| Casillero personal | En el equipo | En cada dispositivo, nunca se envía al servidor |
| Servidor | Ninguno | `hirzlad`, alojado por su organización (Linux x86-64) |
| Red | Ninguna | Solo hacia el servidor vinculado, durante una sincronización o una acción de uso compartido |
| Uso compartido | No | Casilleros compartidos, seis roles, aprobaciones de varias personas |
| Administración | Ninguna | Cuentas, invitaciones, sello del servidor, registro de auditoría |

## Modo Self: una bóveda para usted { #mode-self-un-coffre-pour-vous }

Usted instala la aplicación, elige una contraseña maestra y su bóveda se convierte en un archivo
cifrado en su equipo. No hay cuenta ni servidor. La copia de seguridad se hace como con
cualquier otro archivo, y usted prepara un kit de recuperación para el día en que olvide la
contraseña maestra.

Es el modo que debe elegir para un uso personal, o en un equipo que no debe comunicarse con el
exterior.

[Primeros pasos](../utiliser/index.md){ .md-button }

## Modo Servidor: compartir sin confiar sus secretos { #mode-serveur-partager-sans-confier-ses-secrets }

Su organización aloja un servidor `hirzlad`. Cada dispositivo conserva su bóveda completa y
sincroniza **casilleros compartidos** a través de ese servidor.

![Vista Servidor de Hirzla: la lista de casilleros compartidos, con su rol y el estado de cada casillero](/assets/captures/casiers-partages-clair.webp){ .capture .clair width="1600" height="1030" loading="lazy" }
![Vista Servidor de Hirzla: la lista de casilleros compartidos, con su rol y el estado de cada casillero](/assets/captures/casiers-partages-sombre.webp){ .capture .sombre width="1600" height="1030" loading="lazy" }

- **El servidor es ciego.** Recibe operaciones cifradas y firmadas, las almacena y las
  redistribuye. No posee ninguna clave capaz de desellar un secreto. En cambio, sí ve
  metadatos: tamaños, fechas, identificadores de los miembros y de los casilleros (consulte
  [Servidor ciego](../securite/serveur-aveugle.md)).
- **Los derechos son claves.** Dar acceso a un casillero consiste en cifrar la clave del
  casillero para esa persona. El servidor no puede hacerlo en su lugar.
- **Sin conexión ante todo.** Usted lee y modifica sus casilleros sin red. Los cambios se envían
  en la siguiente sincronización (cada 5 minutos por defecto) y se fusionan sin pantalla de
  conflicto. Una escritura simultánea a una retirada de derechos pasa a **cuarentena**, a la
  espera de la decisión de un propietario.
- **Todo queda registrado.** El servidor mantiene un registro de auditoría encadenado y firmado,
  sin ningún valor secreto, exportable a archivo (CEF, JSON) y verificable sin conexión con
  `hirzla-audit-verify`.

### Los roles de un casillero { #les-roles-dun-casier }

| Rol | Leer | Escribir | Compartir | Gestionar los roles |
| --- | --- | --- | --- | --- |
| Propietario | Sí | Sí | Todos los roles | Sí: cambia, retira, fija el quórum |
| Gestor | Sí | Sí | Editor, Lector, Usuario sin divulgación, Auditor | No, y no retira a nadie |
| Editor | Sí | Sí | No | No |
| Lector | Sí | No | No | No |
| Usuario sin divulgación | No | No | No | No |
| Auditor | No | No | No | No |

!!! warning "Limitación"
    El rol **Usuario sin divulgación** solo tiene utilidad con la pasarela del bastión Hornn,
    que aún no está integrada. El rol **Auditor** está previsto para ver el registro del
    casillero sin ningún valor, pero todavía ninguna pantalla lo muestra.

El administrador del servidor gestiona las cuentas y las invitaciones. No tiene acceso a ningún
casillero y no puede concedérselo. Consulte [Casilleros compartidos y roles](../equipe/casiers-partages.md).

### Varios dispositivos para una misma persona { #plusieurs-appareils-pour-une-meme-personne }

Desde la 2.1.0, un dispositivo adicional (un segundo equipo, por ejemplo) puede unirse a su
cuenta: recibe sus casilleros compartidos, no su casillero personal, y conserva su propia
contraseña maestra. En un equipo, el dispositivo que se une pasa por la línea de comandos
(`hirzla coffres enroler`); la aprobación se hace en la aplicación, **Serveur › Ajouter un
appareil** (*Servidor › Añadir un dispositivo*). Consulte [Sus dispositivos](../equipe/appareils.md).

## Pasar de un modo a otro { #passer-de-lun-a-lautre }

Una bóveda en modo Self se vincula a un servidor desde la aplicación (**Serveur › Rejoindre un
serveur**, *Servidor › Unirse a un servidor*), con el enlace de invitación que le entrega el
administrador. Sus secretos permanecen en su casillero personal, que no se envía al servidor;
los casilleros compartidos se añaden. Consulte [Unirse a un servidor](../equipe/index.md).

!!! warning "Limitación"
    No existe ninguna operación para abandonar un servidor y volver al modo Self. Para mantener
    ambos usos separados, registre una segunda bóveda en el mismo dispositivo
    ([Varias bóvedas](../utiliser/plusieurs-coffres.md)).

!!! info "Próxima versión"
    Disponible en la rama de desarrollo, todavía no en una versión publicada (2.2.0). Tipos de
    cuenta (interna, proveedor externo, máquina) y política de la organización firmada por los
    propietarios, solo en línea de comandos. Consulte
    [Tipos de cuenta y política de la organización](../equipe/organisation.md).

## ¿Cuál elegir? { #lequel-choisir }

- Trabaja solo, o su equipo está aislado: **modo Self**.
- Necesita compartir credenciales entre varias personas, saber quién tiene acceso a qué y
  conservar un registro: **modo Servidor**.
- Tiene ambas necesidades: una bóveda de cada tipo en el mismo dispositivo, cada una con su
  contraseña maestra.
