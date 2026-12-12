---
title: Cuentas e invitaciones
description: Crear las cuentas de los miembros en hirzlad, servidor autoalojado de Hirzla, verificar su huella y generar el enlace de invitación para sus equipos.
---

# Cuentas e invitaciones

Esta página crea la cuenta de un miembro en `hirzlad` y genera el enlace de invitación que
vincula su equipo al servidor.

Una **cuenta** es la clave pública de miembro de una persona, inscrita en el registro de
transparencia del servidor. El administrador nunca ve una contraseña ni una clave privada:
recibe un archivo de claves públicas, verifica su huella por otro canal y después lo inscribe.

## Visión general { #vue-densemble }

| Paso | Quién | Cómo |
| --- | --- | --- |
| 1. Exportar su identidad | El miembro | **Serveur › Votre identité › Enregistrer votre clé publique…** (*Servidor › Su identidad › Guardar su clave pública…*), o `hirzla serveur identite --sortie membre.pub` |
| 2. Transmitir el archivo y la huella de su clave | El miembro | El archivo por cualquier medio; la huella (20 caracteres) por **otro canal** (teléfono, en persona) |
| 3. Crear la cuenta | El administrador | `hirzlad admin creer-compte` |
| 4. Generar el enlace de invitación | El administrador | `hirzlad invitation` (una vez para todos) |
| 5. Transmitir el enlace y la huella del servidor | El administrador | El enlace por mensajería interna, la huella del servidor por otro canal |
| 6. Unirse | El miembro | **Serveur › Rejoindre un serveur** (*Servidor › Unirse a un servidor*), o `hirzla serveur rejoindre LIEN` ([Unirse a un servidor](../equipe/index.md)) |

El orden de los pasos 3 y 6 puede invertirse: un equipo que se une antes de que se cree su
cuenta queda vinculado, pero el servidor solo lo reconoce una vez creada la cuenta.

## Crear una cuenta { #creer-un-compte }

El servidor debe estar desellado ([Sello](sceau.md)). Con las opciones comunes `$ADM`:

```sh
hirzlad admin creer-compte $ADM --membre membre.pub --empreinte "ABCDE FGHIJ KLMNO PQRS2"
```

```text
Compte créé.
Membre : 3f9c…
Empreinte de la clé de membre : ABCDE FGHIJ KLMNO PQRS2
Compte : 59eb…
Rang dans le journal des clés : 4
```

- `--membre`: el archivo generado por `hirzla serveur identite --sortie` (64 KiB como máximo).
- `--empreinte`: la huella de la clave del miembro, leída por otro canal. Se escribe con
  20 caracteres (letras de la A a la Z, cifras del 2 al 7); se aceptan espacios, guiones y
  minúsculas. La opción es facultativa para el comando, pero **indíquela siempre**: `hirzlad`
  compara la huella del archivo antes de cualquier conexión y, si difieren, se niega sin crear
  nada.

| Mensaje | Causa |
| --- | --- |
| `empreinte différente : le fichier porte la clé … Aucun compte n'a été créé ; vérifiez le fichier avec le membre.` | El archivo no corresponde a la huella indicada: archivo sustituido o error al teclear. |
| `compte refusé : clé de membre non valide ou déjà inscrite.` | El miembro ya tiene una cuenta o la clave no es válida. |
| `fichier de clé de membre non valide (attendu : « hirzla serveur identite --sortie »).` | No es un archivo de identidad de Hirzla. |

La inscripción es pública dentro del servidor: los equipos verifican cada clave en el registro
de transparencia antes de compartir un casillero con ella.

## Generar el enlace de invitación { #produire-le-lien-dinvitation }

El enlace de invitación reúne lo que un equipo necesita para unirse al servidor: la dirección,
el certificado de la autoridad del sitio y la huella del servidor. Es **idéntico para todos**
los miembros y no contiene **ningún secreto**.

```sh
/opt/hirzlad/hirzlad invitation --data /var/lib/hirzlad \
    --address hirzla://coffre.exemple.fr --ca ac-site.pem > invitation.txt
```

- El enlace (`hirzla-invitation:…`) se escribe en la salida estándar.
- `--address`: `hirzla://HÔTE` o `hirzla://HÔTE:PORT`, sin `/`, `@`, `?` ni `#`. El host puede
  ser un nombre DNS (el equipo lo resuelve) o una dirección IP; debe figurar en el certificado
  del puerto de dispositivos. Sin puerto, el equipo usa el 7443.
- `--ca`: el certificado PEM de la autoridad que emitió el certificado del puerto de
  dispositivos (64 KiB como máximo).
- El comando lee la cabecera en claro del directorio de datos. No desella nada, no toma el
  bloqueo y funciona mientras el servidor está en marcha. Ejecútelo con una cuenta que pueda
  leer `hirzlad.seal` (por ejemplo, `sudo -u hirzlad`).

## Transmitir la huella del servidor { #transmettre-lempreinte-du-serveur }

El enlace ya contiene la huella del servidor, y el equipo la compara con la clave presentada
antes de autenticarse. Aun así, transmítala por otro canal, para que un miembro pueda verificar
un enlace recibido por mensajería o unirse sin enlace (dirección, certificado de la AC y huella
introducidos por separado).

La huella que debe transmitir es la línea **`fingerprint`** que muestra `hirzlad init`:
20 caracteres en base32, por ejemplo `QLIZV4AESMWUVWVR3JJ3`. Es la única forma que aceptan los
equipos.

!!! warning "No transmita `server_key_fingerprint`"
    `server_key_fingerprint` (96 caracteres hexadecimales) y la «Empreinte de la clé du
    serveur» de `hirzlad admin etat` son el SHA-384 completo de la misma clave. Los equipos no
    la aceptan.

Ningún comando vuelve a mostrar la línea `fingerprint`. Si la ha perdido, se deduce de la forma
larga, tomada de `hirzlad admin etat`: son los 20 primeros caracteres del base32 del mismo
SHA-384.

```sh
printf %s "EMPREINTE_HEXADECIMALE_DE_96_CARACTERES" | tr a-f A-F \
    | basenc --base16 -d | base32 -w0 | cut -c1-20
```

## Cuando un miembro deja la organización { #quand-un-membre-quitte-lorganisation }

`hirzlad admin` no tiene **ningún comando para listar, desactivar o eliminar una cuenta**. La
salida se gestiona desde los equipos:

1. Los propietarios de cada casillero compartido retiran al miembro; la clave del casillero se
   rota ([Casilleros compartidos y roles](../equipe/casiers-partages.md)).
2. Si colabora, el miembro revoca sus dispositivos desde su dispositivo de certificación
   ([Sus dispositivos](../equipe/appareils.md)): una revocación se firma con su clave de
   miembro y nadie más puede hacerla. A partir de entonces, el servidor rechaza cualquier sesión
   de un dispositivo revocado.
3. Cambie las contraseñas de los secretos que el miembro podía leer.

!!! warning "Limitación"
    La retirada de un casillero aún no borra la copia que los dispositivos del miembro
    conservan (ADR 0089, cuestión abierta). Un dispositivo revocado borra su bóveda en su
    próxima conexión (versión 2.1.0, servidor 2.1 o posterior), pero un dispositivo que no
    vuelve a conectarse nunca conserva lo que ya había leído.

## Tipos de cuenta y casillero de política { #types-de-compte-et-casier-de-politique }

!!! info "Próxima versión"
    Disponible en la rama de desarrollo, aún no en una versión publicada (2.2.0).

La próxima versión introduce tipos de cuenta (interna, proveedor externo, máquina) y una
política de la organización, publicados por un propietario en un **casillero de política**
(ADR 0086). El administrador no elige ni cambia el tipo de una cuenta; su papel se limita a:

1. Registrar **una sola vez** el casillero de política, con el identificador (32 caracteres
   hexadecimales) y la huella que el propietario le comunica por un canal externo:

    ```sh
    hirzlad admin casier-de-politique $ADM --casier ID --empreinte EMPREINTE
    ```

    Un segundo registro se rechaza: cambiar de casillero de política equivale a cambiar de
    organización.

2. Generar después enlaces de invitación en **versión 2**, que llevan ese casillero. `hirzlad
   invitation` lo hace automáticamente en cuanto está registrado. Un equipo con la versión 2.2.0
   o anterior rechaza un enlace versión 2: la opción `--v1` sigue generando un enlace versión 1.

En esta versión, el servidor también rechaza la sesión de una cuenta cuyo vencimiento ha pasado.
El registro del casillero de política hace pasar el directorio de datos a la versión 6, sin
vuelta atrás posible ([Actualizar `hirzlad`](mise-a-jour.md)). Véase también
[Tipos de cuenta y política de la organización](../equipe/organisation.md).
