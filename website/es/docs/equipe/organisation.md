---
title: Tipos de cuenta y política de la organización
description: "Tipos de cuenta (interna, proveedor externo, máquina) y política firmada de la organización en Hirzla, modo Servidor, desde la versión 2.3.0: reglas, casillero de política, pantallas y comandos."
---

# Tipos de cuenta y política de la organización

Los tipos de cuenta y la política de la organización permiten a los propietarios de una
organización imponer reglas a las bóvedas vinculadas a su servidor: plazo máximo de bloqueo,
métodos de desbloqueo permitidos, exportación prohibida, vencimiento de un proveedor externo,
origen de actualización. Estas funciones (ADR 0086, lote A, en francés) existen desde la versión
2.3.0 por línea de comandos, y desde la versión 2.4.0 en la aplicación.

La aplicación de escritorio tiene una pantalla **Organización**, en la página Servidor. Muestra el
tipo de la cuenta, su vencimiento, las reglas aplicadas y la huella del casillero de política, con
su confirmación. Un ajuste que la organización impone aparece atenuado, con «Impuesto por la
organización»; su propio ajuste se conserva y vuelve a aplicarse si la regla desaparece. Un
propietario del casillero de política también fija allí el tipo y el vencimiento de las cuentas,
retira una cuenta vencida de los casilleros compartidos y propone una política desde un
formulario. La creación del casillero de política sigue haciéndose por línea de comandos.

## Tipos de cuenta { #types-de-compte }

| Tipo | Para quién | Particularidades |
| --- | --- | --- |
| Interna | Miembro de la organización que gestiona el servidor | Sin vencimiento |
| Proveedor externo | Persona ajena, misión acotada | Vencimiento posible |
| Máquina | Agente automático (bastión Hornn, rotación) | Vencimiento posible; un equipo se niega a asignarle el rol Propietario o Gestor |

- Una cuenta sin tipo se trata como un **proveedor externo sin vencimiento**, el tipo más
  estricto.
- El tipo lo fija un **propietario de la organización**, no el administrador del servidor:
  este crea las cuentas (`hirzlad admin creer-compte`), pero no elige ni tipo ni regla.
- **Fecha de vencimiento**: pasada la fecha, el servidor rechaza las sesiones de la cuenta, y la bóveda
  de sus dispositivos se bloquea y se niega a desbloquearse. Solo retirar al miembro de sus
  casilleros (la clave rota) le quita realmente el acceso: el vencimiento no borra lo que ya ha
  leído.

## Casillero de política { #casier-de-politique }

Los tipos y la política residen en un **casillero de política**: un casillero compartido sin
secretos, cuyos propietarios son los de la organización y en el que cada cuenta es Lector.

1. Un propietario lo crea con `hirzla organisation creer-politique`. El comando muestra su
   identificador y su **huella**.
2. El administrador del servidor lo registra una sola vez:
   `hirzlad admin casier-de-politique --casier ID --empreinte EMPREINTE`.
3. Cada equipo lo recibe y lo **fija** en el primer contacto; se rechaza cualquier otro
   casillero de política recibido después.
4. Cada usuario compara la huella con un propietario o con el administrador, por otro canal, y
   la confirma: `hirzla organisation confirmer EMPREINTE`.

## Reglas de la política { #regles-de-la-politique }

Una política fija reglas por tipo de cuenta. La propone un propietario y debe reunir el quórum
de los propietarios del casillero de política, como las demás [aprobaciones](accords.md).

| Clave del archivo | Regla | Valores |
| --- | --- | --- |
| `verrouillage_max` | Plazo máximo de bloqueo automático | Segundos, de 30 a 86 400 |
| `verrouillage_veille` | Bloqueo obligatorio al suspender el sistema | `oui` o `non` |
| `verrouillage_session` | Bloqueo obligatorio con la sesión | `oui` o `non` |
| `methodes` | Métodos de desbloqueo permitidos | Lista entre `mot-de-passe`, `tpm`, `touchid`, `fido2`, `hello`, `kit`, `empreinte-android`, `poste` |
| `presse_papiers_max` | Plazo máximo de borrado del portapapeles | Segundos, de 5 a 600 |
| `copie_entre_coffres` | Copia de secretos a otra bóveda | `oui` o `non` |
| `export` | Exportación cifrada de un casillero | `oui` o `non` |
| `source_maj` | Origen de la búsqueda de actualizaciones (regla 11) | `aucune` (búsqueda prohibida) o una dirección `https://` (origen impuesto) |

- Para cada ajuste, el núcleo aplica el más estricto entre la regla y el ajuste local de la
  bóveda. El ajuste local no se sobrescribe: vuelve a tener efecto si la regla desaparece.
- La contraseña maestra y el kit de recuperación siempre están permitidos, para que una
  política nunca deje una bóveda imposible de desbloquear.
- Sin política, la copia entre bóvedas está prohibida; de todos modos, aún no existe en Hirzla.
- Una política que el equipo no sabe leer mantiene la bóveda bloqueada: «Esta versión de Hirzla no puede leer la política de la organización: la bóveda sigue bloqueada. Actualice Hirzla.»
- Una acción rechazada por la política muestra «Rechazado por la política de la organización.»
  (*rechazado por la política de la organización*); una cuenta vencida, «Su cuenta ha llegado a su fecha de vencimiento: la bóveda sigue bloqueada. Solicite una prórroga a un propietario de la organización.»
- Un equipo 2.2.0 o anterior no sabe leer la regla `source_maj` y se niega a abrir la bóveda:
  actualice todos los equipos antes de establecerla. Consulte
  [Actualizar](../installer/mise-a-jour.md#pour-un-administrateur).
- La política solo se aplica en modo Servidor. En modo Self, solo existen los ajustes locales.

Ejemplo de archivo para `hirzla organisation proposer`:

```ini
# Reglas por tipo de cuenta
[interne]
verrouillage_max = 900
presse_papiers_max = 30

[prestataire]
verrouillage_max = 300
verrouillage_veille = oui
verrouillage_session = oui
methodes = mot-de-passe, fido2, kit
export = non
```

## Comandos { #commandes }

| Comando | Efecto |
| --- | --- |
| `hirzla organisation politique` | Muestra la política aplicada a esta bóveda: tipo de cuenta, fecha de vencimiento, casillero de política, reglas, ajustes impuestos. |
| `hirzla organisation creer-politique` | Crea el casillero de política (una sola vez) y muestra su identificador y su huella. |
| `hirzla organisation confirmer EMPREINTE` | Confirma la huella del casillero de política, comparada fuera de banda. |
| `hirzla organisation comptes` | Lista las cuentas y sus tipos (propietarios). |
| `hirzla organisation type MEMBRE interne\|prestataire\|machine [--echeance DATE]` | Asigna su tipo a una cuenta. `DATE`: `AAAA-MM-JJ` (fin del día, UTC) o `AAAA-MM-JJTHH:MMZ`. |
| `hirzla organisation proposer FICHIER` | Prepara una política y escribe la solicitud `hirzla-demande:…` que deben firmar otros propietarios. |

Consulte [Servidor, dispositivos, aprobaciones](../cli/serveur.md).

## Compatibilidad { #compatibilite }

Una vez registrado el casillero de política, `hirzlad` genera enlaces de invitación versión 2,
que Hirzla 2.2.0 o anterior rechaza. El administrador todavía puede generar un enlace de la versión
anterior con `hirzlad invitation --v1`.

## Limitaciones { #limites }

!!! warning "Limitación"
    La política está firmada y verificada, pero es el núcleo de cada equipo el que la aplica:
    es una regla de cliente honesto, no una frontera de seguridad. Un cliente modificado la
    ignora.

!!! warning "Aún no disponible"
    Especificado (ADR 0084 y ADR 0086, lote B, en francés) pero todavía no programado: los
    dispositivos de aprobación y la aprobación de otro dispositivo antes de cada desellado. Las
    claves `approbation`, `approbateur_distinct` y `grace_max` del archivo se aceptan, pero no
    se aplican.
