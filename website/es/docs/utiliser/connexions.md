---
title: Conexiones SSH y RDP, claves SSH
description: "Guarde sus accesos SSH y RDP en Hirzla: host, puerto, usuario, contraseña, clave SSH, host de salto (bastión) y huella del host, sellados en la bóveda."
---

# Conexiones SSH y RDP, claves SSH

Una **conexión** guarda todo lo necesario para llegar a una máquina: host, puerto, usuario,
contraseña, clave SSH, host de salto (bastión) y huella del host. Una **clave SSH** guarda una clave
privada OpenSSH sellada. Hirzla las conserva y copia sus valores. Para SSH y SFTP, inicia el cliente
de su sistema. Presente en los archivos publicados desde la versión 1.0.0 (las notas de la
versión lo anuncian con la 1.1.0).

## Guardar una clave SSH { #ranger-une-cle-ssh }

1. Haga clic en **Añadir** y luego en **Clave SSH**.
2. Indique un **Título**.
3. «Archivo de la clave privada»: haga clic en **Choisir…**
   (*Elegir…*) y seleccione su clave (formato OpenSSH, que empieza por
   `-----BEGIN OPENSSH PRIVATE KEY-----`).
4. Si la clave está protegida, escriba su «Frase de contraseña de la clave (si tiene una)».
5. Añada si lo necesita un **Usuario** y etiquetas y, luego, **Enregistrer**
   (*Guardar*).

Si junto a la clave hay un archivo `.pub`, la clave pública se guarda con ella. El archivo
original no se modifica.

![Formulario Nouveau secret de tipo Clé SSH: archivo de la clave privada, frase de contraseña, usuario](/assets/captures/nouvelle-cle-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Formulario Nouveau secret de tipo Clé SSH: archivo de la clave privada, frase de contraseña, usuario](/assets/captures/nouvelle-cle-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La ficha de una clave SSH muestra la «Clave pública», con el botón **Copiar la clave pública**, y la «Frase de contraseña»,
sellada.

!!! warning "Limitación"
    La clave privada permanece sellada en la bóveda y **ningún comando la devuelve**: ni la
    aplicación ni la línea de comandos. Hirzla firma con ella cuando usted abre una conexión, y no genera claves. Conserve
    su archivo de clave: la bóveda no es una copia de seguridad utilizable de él. Una clave SSH no
    se puede modificar después de crearla.

## Crear una conexión SSH { #creer-une-connexion-ssh }

1. Haga clic en **Añadir** y luego en **Conexión SSH, SFTP o RDP**. SFTP funciona sobre SSH: la
   misma conexión sirve para ambos.
2. Rellene:

    | Campo | Contenido |
    | --- | --- |
    | Título | Obligatorio |
    | Hôte (nom ou adresse) (*Host, nombre o dirección*) | Obligatorio: nombre de la máquina o dirección IP |
    | Puerto | Opcional, de 1 a 65535; 22 de forma predeterminada |
    | Usuario | La cuenta en la máquina |
    | Conectarse con | Contraseña, clave SSH o ambas: solo se muestran los campos necesarios |
    | Contraseña | Opcional; **Generar** crea una |
    | Clave SSH de la bóveda | Una clave SSH ya guardada en la bóveda |
    | Rebond (connexion SSH par laquelle passer) (*Host de salto, conexión SSH por la que pasar*) | Otra conexión SSH que hace de bastión |
    | Huella de la clave del host | Opcional: `SHA256:` seguido de 43 caracteres |

3. Añada si lo necesita etiquetas y notas, marque **Favorito** y, luego,
   **Enregistrer**.

![Formulario de una conexión SSH: host, puerto, usuario, clave SSH de la bóveda y host de salto](/assets/captures/nouvelle-connexion-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Formulario de una conexión SSH: host, puerto, usuario, clave SSH de la bóveda y host de salto](/assets/captures/nouvelle-connexion-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Crear una conexión RDP { #creer-une-connexion-rdp }

El mismo formulario con el tipo **Conexión RDP**: «Host», «Puerto» (3389 de forma
predeterminada), «Usuario», **Dominio**, «Contraseña», un host de salto SSH si la
máquina solo es accesible a través de un bastión, y la huella del certificado del servidor. Una
conexión RDP no admite clave SSH.

## La ficha de una conexión { #la-fiche-dune-connexion }

La ficha muestra el host y el puerto («puerto 22 (predeterminado)»), el
usuario, el dominio (RDP), la contraseña sellada, la clave SSH vinculada, la cadena completa de
hosts de salto con la dirección de cada uno y la huella del host. Las acciones **Copiar la contraseña**, **Copiar el usuario** y **Saisir dans une
application…** (*Escribir en una aplicación…*; consulte [Escritura automática](saisie-automatique.md))
están arriba.

Haga clic en el nombre de la clave SSH o de un host de salto para abrir su ficha.

![Ficha de una conexión SSH: host, usuario, contraseña sellada, clave SSH, host de salto y huella](/assets/captures/connexion-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Ficha de una conexión SSH: host, usuario, contraseña sellada, clave SSH, host de salto y huella](/assets/captures/connexion-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Ficha de una conexión RDP: host, puerto 3389, usuario, dominio y host de salto](/assets/captures/connexion-rdp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Ficha de una conexión RDP: host, puerto 3389, usuario, dominio y host de salto](/assets/captures/connexion-rdp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Vínculos rotos { #liens-rompus }

La clave y el host de salto son **vínculos** hacia otros secretos: no otorgan ningún permiso. Si falta el
destino, la ficha lo indica:

| Mensaje | Causa |
| --- | --- |
| «Enlace roto: el destino no está en este equipo» | Secreto eliminado, o en un casillero que usted no puede leer |
| «Destino en la papelera» | Restaure el destino o elija otro |
| «Enlace rechazado: el destino no es del tipo esperado» | El vínculo no apunta a una clave SSH ni a una conexión SSH |
| «Cadena de hosts de salto demasiado larga o en bucle» | Más de 8 hosts de salto, o A pasa por B, que pasa por A |

En un casillero compartido se permite un vínculo hacia su casillero personal, pero los demás
miembros lo ven roto.

## Encontrar sus conexiones { #retrouver-vos-connexions }

La pastilla **Conexiones**, encima de la lista, reúne las conexiones SSH y RDP; la
pastilla **Claves SSH** reúne las claves.

## Modificar una conexión { #modifier-une-connexion }

Haga clic en **Modificar**. Deje la contraseña vacía para conservarla, o marque
**Borrar la contraseña actual**. Los demás campos se cambian
directamente.

## Abrir una conexión SSH o SFTP { #le-coffre-nouvre-pas-de-session }

En la ficha de una conexión SSH, **Abrir**, junto a «Terminal (SSH)» o «Archivos (SFTP)», inicia el
cliente OpenSSH de su sistema en un terminal. **Copiar** da el mismo comando, para que lo pegue usted.
No contiene ni la contraseña ni la clave.

1. Para una conexión con contraseña, cópiela desde la ficha y péguela cuando el cliente la pida.
2. Para una conexión con clave, en macOS y Linux, Hirzla firma con la **clave guardada en la bóveda**. El
   cliente solo recibe la firma, nunca la clave.
3. En la primera conexión, compare la huella que muestra el cliente con la de la ficha.

### Conectarse con una clave de la bóveda { #cle-du-coffre }

- **La huella del host está guardada**: hacer clic en **Abrir** vale como autorización para una
  conexión, durante un minuto. Cualquier otra solicitud se le pregunta.
- **No lo está**: Hirzla muestra la huella recibida. Compárela con la del servidor y elija
  **Autorizar**; una casilla permite guardarla en la conexión.
- **La máquina presenta otra huella**: Hirzla rechaza y se lo indica. No se firma nada.

«No volver a preguntar para esta máquina hasta el bloqueo» vale para esa clave y esa máquina. Sin
respuesta, la solicitud se rechaza al cabo de un minuto. Bloquear la bóveda retira todas las
autorizaciones y cierra el acceso a las claves; una sesión SSH ya abierta continúa.

La clave debe ser de tipo Ed25519, ECDSA P-256 o P-384, con su frase de contraseña en la ficha si tiene
una. Se requiere OpenSSH 8.9 o posterior. Hirzla rechaza las solicitudes de un agente reenviado a otra
máquina (`ssh -A`) y los certificados de host.

**Abrir** no aparece si un host de salto está roto, o si el host o el usuario contiene un espacio o un
carácter especial. El cliente OpenSSH debe estar instalado en el equipo.

En la línea de comandos, `hirzla connexion voir NOM` muestra el comando `ssh` correspondiente
(`ssh -p PORT -J REBOND identifiant@hôte`), para copiarlo.

!!! warning "Limitación"
    La clave solo sirve para las conexiones iniciadas con **Abrir**, no para un `ssh` escrito en otro
    lugar. En Windows, si el nombre de su carpeta de usuario contiene un espacio o un acento, el cliente
    usa su propio archivo de clave. Hirzla no inicia un cliente de Escritorio remoto ni le entrega la
    contraseña.

## En la línea de comandos { #en-ligne-de-commande }

```sh
hirzla cle-ssh ajouter "Clé d'administration" ~/.ssh/id_ed25519 --phrase
hirzla connexion ssh "Serveur de sauvegarde" --hote 10.20.0.14 --identifiant sauvegarde \
  --cle "Clé d'administration" --rebond "Bastion de l'atelier" --mot-de-passe
hirzla connexion rdp "Poste de comptabilité" --hote compta-01.atelier.lan --domaine ATELIER
hirzla connexion voir "Serveur de sauvegarde"
hirzla connexion modifier "Serveur de sauvegarde" --port 2222
```

Consulte [Secretos, TOTP, conexiones, generador](../cli/secrets.md) y el
[ADR 0067](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0067-connexions-ssh-et-rdp.md)
(en francés).
