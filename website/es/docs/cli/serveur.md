---
title: Servidor, dispositivos y aprobaciones por línea de comandos
description: "Conecte una bóveda a un servidor hirzlad con hirzla: invitación, sincronización, casilleros compartidos y roles, aprobaciones, cuarentena y dispositivos."
---

# Servidor, dispositivos, aprobaciones y organización

Esta página describe los comandos de `hirzla` del modo Servidor: vincular la bóveda a un
servidor `hirzlad`, sincronizar, compartir casilleros, obtener la aprobación de otros
propietarios, tratar la cuarentena y gestionar sus dispositivos. El servidor es ciego:
transporta operaciones cifradas y no ve ningún secreto. Para los conceptos, consulte
[Unirse a un servidor](../equipe/index.md) y
[Casilleros compartidos y roles](../equipe/casiers-partages.md).

Estos comandos se dirigen a la bóveda elegida (`--coffre`, consulte [Primeros pasos](index.md)),
que debe estar desbloqueada.

## Notación { #notations }

| Notación | Significado |
| --- | --- |
| `CASIER` | Nombre de un casillero compartido, o comienzo de su identificador (al menos 4 dígitos hexadecimales). |
| `MEMBRE` | Identificador de un miembro del servidor (32 dígitos hexadecimales), mostrado por `serveur identite` o `serveur chercher`. |
| `ROLE` | `proprietaire`, `gestionnaire`, `editeur`, `lecteur`, `sans-divulgation`, `auditeur` (se aceptan las formas con acento `propriétaire` y `éditeur`). |
| `DEMANDE`, `ACCORD`, `LIEN` | El propio texto (`hirzla-demande:…`, `hirzla-accord:…`, `hirzla-invitation:…`), o `@FICHIER` para leerlo desde un archivo. |
| `ID` | Comienzo del identificador de una solicitud de aprobación (al menos 4 dígitos hexadecimales). |
| `OP` | Comienzo del identificador de una operación en cuarentena (al menos 8 dígitos hexadecimales). |
| `APPAREIL` | Identificador de un dispositivo (32 dígitos hexadecimales), mostrado por `appareil liste`. |

## Vincular la bóveda a un servidor { #rattacher-le-coffre-a-un-serveur }

### `serveur identite` { #serveur-identite }

Muestra su identificador de miembro, su nombre visible, la huella de su clave de miembro
(grupos de 5 caracteres), el equipo y su código de control.

```text
hirzla serveur identite [--sortie FICHIER]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--sortie` | archivo | ninguno | Escribe su clave pública de miembro en FICHIER, para entregarla al administrador del servidor. |

```sh
hirzla serveur identite --sortie ma-cle.pub
```

Transmita también la huella mostrada al administrador por otro canal (de viva voz, por
ejemplo): este la compara antes de crear su cuenta.

### `serveur rejoindre` { #serveur-rejoindre }

Vincula la bóveda al servidor. Forma habitual, con el enlace de invitación entregado por el
administrador (dirección, autoridad del sitio y huella del servidor en un solo texto):

```text
hirzla serveur rejoindre LIEN
hirzla serveur rejoindre ADRESSE --ac PEM [--empreinte E]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `LIEN` | `hirzla-invitation:…` o `@FICHIER` | ninguno | Enlace de invitación. La huella que contiene se compara con la clave que presenta el servidor antes de enviar nada. |
| `ADRESSE` | `hirzla://hôte[:port]` | ninguna | Dirección del servidor, sin enlace de invitación. |
| `--ac` | archivo PEM | obligatorio con ADRESSE | Certificado de la autoridad del sitio. |
| `--empreinte` | 20 caracteres | ninguna | Huella del servidor. Sin ella, el servidor se registra como no verificado y no se le envía nada antes de `serveur confirmer`. |

```sh
hirzla serveur rejoindre @invitation.txt
```

Para crear directamente una nueva bóveda vinculada, o añadir este dispositivo a su cuenta,
consulte [`coffres rejoindre` y `coffres enroler`](coffre.md#coffres-rejoindre).

### `serveur confirmer` { #serveur-confirmer }

Confirma la huella del servidor, verificada fuera de banda con el administrador. Solo es
necesario después de `serveur rejoindre ADRESSE` sin `--empreinte`.

```text
hirzla serveur confirmer EMPREINTE
```

EMPREINTE: 20 caracteres (letras de la A a la Z y dígitos del 2 al 7).

```sh
hirzla serveur confirmer ABCDEFGHIJKLMNOPQRST
```

Si la huella mostrada difiere de la que le transmitió el administrador, no confirme y avísele.

### `serveur invitation` { #serveur-invitation }

Desde 2.1.0. Muestra el enlace de invitación del servidor vinculado. En un terminal, muestra
también su código QR, para escanearlo con el dispositivo que se va a añadir.

```text
hirzla serveur invitation
```

```sh
hirzla serveur invitation
```

## Sincronizar { #synchroniser }

### `serveur etat` y `serveur sync` { #serveur-etat-et-serveur-sync }

```text
hirzla serveur etat
hirzla serveur sync
```

| Comando | Efecto |
| --- | --- |
| `serveur etat` | Dirección del servidor, huella (verificada o no), estado del registro de claves y, para cada casillero compartido: identificador, nombre, su rol, modificaciones por enviar, pendientes, en cuarentena, acceso retirado, escrituras congeladas. En modo Self: «Aucun serveur rattaché (mode Self).» (*ningún servidor vinculado, modo Self*) |
| `serveur sync` | Sincroniza los casilleros compartidos y muestra, por casillero, las operaciones recibidas, enviadas y rechazadas, y un posible acceso retirado. |

```sh
hirzla serveur sync
```

Solo los casilleros compartidos van al servidor; el casillero personal nunca se sincroniza.
Consulte [Cuarentena, congelación, registro sospechoso](../equipe/alertes.md) para los estados
señalados.

## Identificar a los demás miembros { #identifier-les-autres-membres }

### `serveur nom` { #serveur-nom }

Asigna a su clave de miembro el nombre visible para los demás miembros (64 bytes como máximo),
firmado con su clave e inscrito en el registro. Un miembro solo aparece en la búsqueda después
de haber inscrito su nombre.

```text
hirzla serveur nom NOM
```

`""` retira el nombre.

```sh
hirzla serveur nom "Camille Martin"
```

### `serveur chercher` { #serveur-chercher }

Busca miembros por su nombre visible. Cada línea indica el identificador del miembro, su
huella, si se ha comparado, y su nombre.

```text
hirzla serveur chercher TEXTE
```

```sh
hirzla serveur chercher camille
```

Un nombre no prueba nada: compare la huella con la persona antes de compartir.

### `serveur verifier` { #serveur-verifier }

Registra que ha comparado fuera de banda la huella de un miembro.

```text
hirzla serveur verifier MEMBRE EMPREINTE
```

```sh
hirzla serveur verifier 0f3c5a7e9b1d2c4f6a8e0b3d5f7a9c1e ABCDE-FGHIJ-KLMNO-PQRST
```

## Casilleros compartidos { #casiers-partages }

### `casier creer`, `casier membres`, `casier ajouter`, `casier retirer` { #casier-creer-casier-membres-casier-ajouter-casier-retirer }

```text
hirzla casier creer NOM
hirzla casier membres CASIER
hirzla casier ajouter CASIER MEMBRE ROLE [--empreinte E]
hirzla casier retirer CASIER MEMBRE
```

| Comando | Efecto |
| --- | --- |
| `casier creer` | Crea un casillero compartido. |
| `casier membres` | Lista los miembros del casillero, su rol y sus equipos. |
| `casier ajouter` | Asigna un rol a un miembro, o cambia su rol. |
| `casier retirer` | Retira a un miembro del casillero. |

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--empreinte` | huella | ninguna | Solo `casier ajouter`: huella esperada de la clave del miembro. |

```sh
hirzla casier creer "Exploitation"
hirzla casier ajouter Exploitation 0f3c5a7e9b1d2c4f6a8e0b3d5f7a9c1e editeur
```

Roles y derechos: [Casilleros compartidos y roles](../equipe/casiers-partages.md). Un casillero
compartido no se puede exportar: solo se exportan el casillero personal y los casilleros
locales (importados) ([`casier exporter`](secrets.md#casier-exporter)).

### `quarantaine` { #quarantaine }

Lista las operaciones en cuarentena de un casillero (escritas mientras su autor estaba
retirado, o rama divergente), o las acepta o rechaza. Reservado a los propietarios.

```text
hirzla quarantaine CASIER
hirzla quarantaine CASIER accepter OP…
hirzla quarantaine CASIER rejeter OP…
```

```sh
hirzla quarantaine Exploitation rejeter 9a1b2c3d
```

## Aprobaciones entre propietarios { #accords-entre-proprietaires }

Algunas acciones sobre un casillero compartido exigen la aprobación de otros propietarios
(quórum): retirar a un propietario con más antigüedad, cambiar su rol, cambiar el quórum.
Consulte [Aprobaciones y quórum](../equipe/accords.md).

### `accord preparer` { #accord-preparer }

Prepara la solicitud y la escribe en la salida estándar (`hirzla-demande:…`).

```text
hirzla accord preparer CASIER retrait MEMBRE
hirzla accord preparer CASIER role MEMBRE ROLE
hirzla accord preparer CASIER quorum N
```

```sh
hirzla accord preparer Exploitation quorum 3 > demande.txt
```

### `accord envoyer`, `accord recues`, `accord repondre` { #accord-envoyer-accord-recues-accord-repondre }

Intercambia solicitudes a través del servidor, que las transporta selladas y no puede ni
leerlas ni firmarlas.

```text
hirzla accord envoyer ID
hirzla accord recues
hirzla accord repondre ID accepter|refuser
```

| Comando | Efecto |
| --- | --- |
| `accord envoyer` | Envía la solicitud a los demás propietarios. |
| `accord recues` | Lista las solicitudes recibidas, para examinarlas. |
| `accord repondre` | Firma (`accepter`, tras escribir `oui`) o rechaza una solicitud recibida, y devuelve la respuesta. |

Se aceptan las formas con acento `reçues` y `répondre`.

```sh
hirzla accord recues
hirzla accord repondre 7c41 accepter
```

Antes de aceptar, verifique de viva voz que la solicitud procede realmente de su autor. Tras
`accord envoyer`, la CLI 2.2.0 aconseja «hirzla sync»: el comando exacto es `hirzla serveur sync`
(corregido en la próxima versión).

### `accord voir`, `accord signer`, `accord ajouter` { #accord-voir-accord-signer-accord-ajouter }

Intercambio por copia, sin pasar por el servidor.

```text
hirzla accord voir DEMANDE
hirzla accord signer DEMANDE
hirzla accord ajouter ACCORD
```

| Comando | Efecto |
| --- | --- |
| `accord voir` | Muestra lo que haría la solicitud (casillero, acción, solicitante) y si puede firmarla, sin firmarla. |
| `accord signer` | Firma la solicitud y escribe la aprobación (`hirzla-accord:…`) que debe devolverse al solicitante. No pide **ninguna confirmación**: ejecute antes `accord voir`. |
| `accord ajouter` | Adjunta una aprobación recibida a su solicitud. |

```sh
hirzla accord voir @demande.txt
hirzla accord signer @demande.txt > accord.txt
```

### `accord liste`, `accord appliquer`, `accord annuler` { #accord-liste-accord-appliquer-accord-annuler }

```text
hirzla accord liste [CASIER]
hirzla accord appliquer ID
hirzla accord annuler ID
```

| Comando | Efecto |
| --- | --- |
| `accord liste` | Solicitudes en curso y aprobaciones obtenidas, para todos los casilleros o para uno solo. |
| `accord appliquer` | Publica la acción cuando se alcanza el quórum. |
| `accord annuler` | Abandona una solicitud. |

```sh
hirzla accord appliquer 7c41
```

## Sus dispositivos { #vos-appareils }

Consulte [Sus dispositivos](../equipe/appareils.md).

### `appareil liste` { #appareil-liste }

Desde 2.1.0. Lista sus dispositivos: identificador, estado (revocado o no), código mostrado al
unirse a la cuenta, fecha de inscripción y número de casilleros. Útil para localizar un
teléfono perdido o robado.

```text
hirzla appareil liste
```

```sh
hirzla appareil liste
```

### `appareil ajouter` { #appareil-ajouter }

Desde 2.1.0. Certifica un nuevo dispositivo en su cuenta, desde un dispositivo de certificación
vinculado al servidor. Exige un terminal.

```text
hirzla appareil ajouter CODE
```

CODE: código de 20 caracteres mostrado por el nuevo dispositivo (`hirzla coffres enroler`).
Compare la huella de su clave de miembro mostrada en ambos dispositivos y escriba `oui`; la CLI
espera entonces 10 minutos como máximo a que el nuevo dispositivo termine. Su equipo debe tener
al menos un casillero compartido; el nuevo dispositivo recibe los casilleros compartidos, no su
casillero personal.

```sh
hirzla appareil ajouter ABCD2EFGH3IJKL4MNOP5
```

### `appareil revoquer` { #appareil-revoquer }

Revoca otro dispositivo inscrito a su nombre (perdido, robado o desconocido), desde un
dispositivo de certificación. Las claves de los casilleros afectados se renuevan. La revocación
es definitiva.

```text
hirzla appareil revoquer APPAREIL [--oui]
```

| Opción | Valor | Por defecto | Efecto |
| --- | --- | --- | --- |
| `--oui` | ninguno | ausente | Sin solicitud de confirmación. Obligatoria fuera de un terminal. |

```sh
hirzla appareil revoquer 5e0d1f2a3b4c5d6e7f8091a2b3c4d5e6
```

## Organización { #organisation }

!!! info "Próxima versión"
    Disponible en la rama de desarrollo, todavía no en una versión publicada (2.2.0).

Los comandos `organisation` gestionan los tipos de cuenta (interna, proveedor externo,
máquina) y la política de la organización de un servidor. No figuran en ninguna versión
publicada; su forma aún puede cambiar. Consulte
[Tipos de cuenta y política de la organización](../equipe/organisation.md).

```text
hirzla organisation politique
hirzla organisation creer-politique
hirzla organisation confirmer EMPREINTE
hirzla organisation comptes
hirzla organisation type MEMBRE interne|prestataire|machine [--echeance DATE]
hirzla organisation proposer FICHIER
```

| Comando | Efecto previsto |
| --- | --- |
| `organisation politique` | Política aplicada a la bóveda: tipo de cuenta, fecha de vencimiento, casillero de política, reglas y ajustes impuestos. |
| `organisation creer-politique` | Crea el casillero de política (una sola vez) y escribe su identificador y su huella, que deben transmitirse al administrador del servidor. |
| `organisation confirmer` | Confirma la huella del casillero de política, comparada fuera de banda. |
| `organisation comptes` | Cuentas y tipos (propietarios del casillero de política). |
| `organisation type` | Asigna su tipo a una cuenta. `--echeance`: `AAAA-MM-JJ` (fin del día, UTC) o `AAAA-MM-JJTHH:MMZ`, solo para `prestataire` o `machine`. |
| `organisation proposer` | Lee un archivo de reglas (secciones `[interne]`, `[prestataire]`, `[machine]`, líneas `clé = valeur`) y prepara una solicitud de aprobación que deben firmar otros propietarios. |
