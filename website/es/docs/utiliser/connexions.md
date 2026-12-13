---
title: Conexiones SSH y RDP, claves SSH
description: "Guarde sus accesos SSH y RDP en Hirzla: host, puerto, usuario, contraseña, clave SSH, host de salto (bastión) y huella del host, sellados en la bóveda."
---

# Conexiones SSH y RDP, claves SSH

Una **conexión** guarda todo lo necesario para llegar a una máquina: host, puerto, usuario,
contraseña, clave SSH, host de salto (bastión) y huella del host. Una **clave SSH** guarda una clave
privada OpenSSH sellada. Hirzla las conserva, las muestra y copia sus valores; **no abre ninguna
sesión** por sí mismo. Presente en los archivos publicados desde la versión 1.0.0 (las notas de la
versión lo anuncian con la 1.1.0).

## Guardar una clave SSH { #ranger-une-cle-ssh }

1. Haga clic en **Nouveau secret** (*Nuevo secreto*), tipo **Clé SSH** (*Clave SSH*).
2. Indique un **Titre** (*Título*).
3. «Fichier de la clé privée» (*Archivo de la clave privada*): haga clic en **Choisir…**
   (*Elegir…*) y seleccione su clave (formato OpenSSH, que empieza por
   `-----BEGIN OPENSSH PRIVATE KEY-----`).
4. Si la clave está protegida, escriba su «Phrase de passe de la clé (si elle en a une)» (*Frase
   de contraseña de la clave, si tiene una*).
5. Añada si lo necesita un **Identifiant** (*Usuario*) y etiquetas y, luego, **Enregistrer**
   (*Guardar*).

Si junto a la clave hay un archivo `.pub`, la clave pública se guarda con ella. El archivo
original no se modifica.

![Formulario Nouveau secret de tipo Clé SSH: archivo de la clave privada, frase de contraseña, usuario](/assets/captures/nouvelle-cle-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Formulario Nouveau secret de tipo Clé SSH: archivo de la clave privada, frase de contraseña, usuario](/assets/captures/nouvelle-cle-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La ficha de una clave SSH muestra la «Clé publique» (*Clave pública*), con el botón **Copier la
clé publique** (*Copiar la clave pública*), y la «Phrase de passe» (*Frase de contraseña*),
sellada.

!!! warning "Limitación"
    La clave privada permanece sellada en la bóveda y **ningún comando la devuelve**: ni la
    aplicación ni la línea de comandos. Hirzla no actúa como agente SSH ni genera claves. Conserve
    su archivo de clave: la bóveda no es una copia de seguridad utilizable de él. Una clave SSH no
    se puede modificar después de crearla.

## Crear una conexión SSH { #creer-une-connexion-ssh }

1. Haga clic en **Nouveau secret**, tipo **Connexion SSH** (*Conexión SSH*).
2. Rellene:

    | Campo | Contenido |
    | --- | --- |
    | Titre (*Título*) | Obligatorio |
    | Hôte (nom ou adresse) (*Host, nombre o dirección*) | Obligatorio: nombre de la máquina o dirección IP |
    | Port (*Puerto*) | Opcional, de 1 a 65535; 22 de forma predeterminada |
    | Identifiant (*Usuario*) | La cuenta en la máquina |
    | Mot de passe (*Contraseña*) | Opcional; **Générer** (*Generar*) crea una |
    | Clé SSH du coffre (*Clave SSH de la bóveda*) | Una clave SSH ya guardada en la bóveda |
    | Rebond (connexion SSH par laquelle passer) (*Host de salto, conexión SSH por la que pasar*) | Otra conexión SSH que hace de bastión |
    | Empreinte de la clé de l'hôte (*Huella de la clave del host*) | Opcional: `SHA256:` seguido de 43 caracteres |

3. Añada si lo necesita etiquetas y notas, marque **Favori** (*Favorito*) y, luego,
   **Enregistrer**.

![Formulario de una conexión SSH: host, puerto, usuario, clave SSH de la bóveda y host de salto](/assets/captures/nouvelle-connexion-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Formulario de una conexión SSH: host, puerto, usuario, clave SSH de la bóveda y host de salto](/assets/captures/nouvelle-connexion-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Crear una conexión RDP { #creer-une-connexion-rdp }

El mismo formulario con el tipo **Connexion RDP** (*Conexión RDP*): «Hôte», «Port» (3389 de forma
predeterminada), «Identifiant», **Domaine** (*Dominio*), «Mot de passe», un host de salto SSH si la
máquina solo es accesible a través de un bastión, y la huella del certificado del servidor. Una
conexión RDP no admite clave SSH.

## La ficha de una conexión { #la-fiche-dune-connexion }

La ficha muestra el host y el puerto («port 22 (par défaut)», *puerto 22, predeterminado*), el
usuario, el dominio (RDP), la contraseña sellada, la clave SSH vinculada, la cadena completa de
hosts de salto con la dirección de cada uno y la huella del host. Las acciones **Copier le mot de passe**
(*Copiar la contraseña*), **Copier l'identifiant** (*Copiar el usuario*) y **Saisir dans une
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
| «Lien rompu : la cible est absente de ce poste» (*Vínculo roto: el destino no está en este equipo*) | Secreto eliminado, o en un casillero que usted no puede leer |
| «Cible à la corbeille» (*Destino en la papelera*) | Restaure el destino o elija otro |
| «Lien refusé : la cible n'est pas du type attendu» (*Vínculo rechazado: el destino no es del tipo esperado*) | El vínculo no apunta a una clave SSH ni a una conexión SSH |
| «Chaîne de rebonds trop longue ou qui boucle» (*Cadena de hosts de salto demasiado larga o en bucle*) | Más de 8 hosts de salto, o A pasa por B, que pasa por A |

En un casillero compartido se permite un vínculo hacia su casillero personal, pero los demás
miembros lo ven roto.

## Encontrar sus conexiones { #retrouver-vos-connexions }

La pastilla **Connexions** (*Conexiones*), encima de la lista, reúne las conexiones SSH y RDP; la
pastilla **Clés SSH** (*Claves SSH*) reúne las claves.

## Modificar una conexión { #modifier-une-connexion }

Haga clic en **Modifier** (*Modificar*). Deje la contraseña vacía para conservarla, o marque
**Effacer le mot de passe actuel** (*Borrar la contraseña actual*). Los demás campos se cambian
directamente.

## La bóveda no abre sesiones { #le-coffre-nouvre-pas-de-session }

Hirzla no inicia ningún cliente SSH ni de Escritorio remoto, no mantiene un agente SSH y no entrega
la contraseña al cliente RDP. Para conectarse:

1. copie el usuario y la contraseña desde la ficha, o use **Saisir dans une application…** en la
   ventana del cliente;
2. compare la huella que muestra su cliente con la de la ficha;
3. para una conexión con clave, use su propio archivo de clave.

En la línea de comandos, `hirzla connexion voir NOM` muestra el comando `ssh` correspondiente
(`ssh -p PORT -J REBOND identifiant@hôte`), para copiarlo.

!!! warning "Limitación"
    La apertura de sesión desde la bóveda (cliente del sistema, agente SSH mantenido por el
    núcleo, entrega de la contraseña al cliente RDP) no está programada ni especificada todavía:
    el ADR 0067 la deja para una decisión posterior.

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
