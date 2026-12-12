---
title: Casilleros compartidos y roles
description: "Comparta contraseñas en equipo con Hirzla: cree un casillero compartido cifrado, añada miembros, elija su rol y compare su huella."
---

# Casilleros compartidos y roles

Un casillero compartido es un conjunto de secretos que varios miembros de un mismo servidor
leen o modifican, cada uno según su rol. Está sellado en los equipos de los miembros; el
servidor `hirzlad` lo transporta sin poder leerlo. Los casilleros compartidos solo existen en
modo Servidor (consulte [Unirse a un servidor](index.md)). Disponible desde la versión 1.0.0.

## Crear un casillero compartido { #creer-un-casier-partage }

1. Haga clic en **Nouveau casier partagé…** (*Nuevo casillero compartido…*), en la barra
   lateral (sección **Casiers**, *Casilleros*) o en **Serveur › Casiers partagés** (*Servidor ›
   Casilleros compartidos*).
2. Introduzca el **Nom du casier** (*Nombre del casillero*) y haga clic en **Créer le casier**
   (*Crear el casillero*).
3. La aplicación indica «Casier partagé « … » créé. Vous en êtes le propriétaire.» (*casillero
   compartido «…» creado; usted es su propietario*).

El casillero se crea en este equipo, sellado solo para sus dispositivos, y después se envía al
servidor. Para guardar un secreto en él, elíjalo en el campo **Casier** (*Casillero*) del
formulario **Nouveau secret** (*Nuevo secreto*).

**Serveur › Casiers partagés** lista sus casilleros, su rol en cada uno y su estado, con los
botones **Membres** (*Miembros*) y, si procede, **Quarantaine** (*Cuarentena*).

![Vista Serveur: tabla de casilleros compartidos con rol y estado](/assets/captures/casiers-partages-clair.webp){ .capture .clair width="1600" height="1030" loading="lazy" }
![Vista Serveur: tabla de casilleros compartidos con rol y estado](/assets/captures/casiers-partages-sombre.webp){ .capture .sombre width="1600" height="1030" loading="lazy" }

## Su nombre visible { #votre-nom-affiche }

Los demás miembros le encuentran por su **nombre visible**. Mientras no tenga uno, no aparecerá
en sus búsquedas.

1. Abra **Serveur › Votre identité** (*Servidor › Su identidad*).
2. Introduzca su **Nom affiché** (*Nombre visible*) («Nombre Apellido», 64 bytes como máximo)
   y haga clic en **Enregistrer le nom** (*Guardar el nombre*). Deje el campo vacío para
   retirarlo.

El nombre se firma con su clave y se inscribe en el registro de claves; el servidor puede
leerlo. Un nombre no prueba nada por sí solo: lo que da fe es la huella de la clave.

![Tarjeta Votre identité: miembro, huella de la clave y nombre visible](/assets/captures/nom-affiche-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Tarjeta Votre identité: miembro, huella de la clave y nombre visible](/assets/captures/nom-affiche-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Añadir un miembro { #ajouter-un-membre }

Los propietarios y los gestores añaden miembros.

1. Abra el casillero y haga clic en **Membres et rôles** (*Miembros y roles*) (o en **Membres**
   en su línea de la vista Serveur). El panel **Membres de « … »** (*Miembros de «…»*) lista
   cada miembro, su rol y la **Empreinte de sa clé** (*Huella de su clave*).
2. En **Ajouter un membre** (*Añadir un miembro*), escriba al menos dos caracteres de su nombre
   en **Nom d'un membre du serveur** (*Nombre de un miembro del servidor*) y haga clic en
   **Rechercher** (*Buscar*). Elija a la persona entre los resultados.
3. Elija el **Rôle** (*Rol*) y haga clic en **Ajouter** (*Añadir*). La aplicación indica el rol
   asignado y la huella de la clave del miembro.

Sin nombre visible, un miembro no aparece en la búsqueda: despliegue **Ajouter par
identifiant de membre** (*Añadir por identificador de miembro*), introduzca su **Identifiant du
membre** (*Identificador del miembro*) (32 caracteres hexadecimales, que figura en su tarjeta
Votre identité) y la **Empreinte de sa clé (recommandée)** (*Huella de su clave,
recomendada*).

![Panel Membres de un casillero visto por un propietario](/assets/captures/membres-proprietaire-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Panel Membres de un casillero visto por un propietario](/assets/captures/membres-proprietaire-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Comparar la huella de un miembro { #comparer-lempreinte-dun-membre }

Antes de compartir, verifique que la clave es realmente la de la persona. Una clave no
comparada se marca como «Clé à vérifier» (*clave por verificar*).

1. Haga clic en **Comparer l'empreinte…** (*Comparar la huella…*) junto al miembro.
2. Llame a la persona o reúnase con ella, y pídale que lea la huella de su clave, que aparece
   en su equipo en **Serveur › Votre identité**.
3. Si son idénticas carácter por carácter, haga clic en **Elles sont identiques** (*Son
   idénticas*). Si no, en **Elles diffèrent, ou je n'ai pas pu comparer** (*Son distintas, o
   no he podido compararlas*), y no comparta nada con esa clave.

La clave queda entonces marcada como «Clé vérifiée» (*clave verificada*) en este equipo. La
mención «Sans preuve d'inscription au registre» (*sin prueba de inscripción en el registro*)
señala una clave cuya inscripción el registro de transparencia aún no prueba; el núcleo se niega
a compartir un casillero con una clave que no esté inscrita en él.

## Los roles { #les-roles }

| Rol | Leer | Escribir | Añadir miembros | Cambiar o retirar roles | Quórum |
| --- | --- | --- | --- | --- | --- |
| **Propriétaire** (*Propietario*) | Sí | Sí | Todos los roles | Sí | Ajusta el quórum |
| **Gestionnaire** (*Gestor*) | Sí | Sí | Editor, Lector, Usuario sin divulgación, Auditor | No | No |
| **Éditeur** (*Editor*) | Sí | Sí | No | No | No |
| **Lecteur** (*Lector*) | Sí | No | No | No | No |
| **Utilisateur sans divulgation** (*Usuario sin divulgación*) | No | No | No | No | No |
| **Auditeur** (*Auditor*) | No | No | No | No | No |

- Solo un propietario nombra a un propietario o a un gestor, cambia un rol o retira a otro
  miembro. Un gestor no retira a nadie.
- Cualquier miembro puede abandonar un casillero, salvo el último propietario. Tampoco se puede
  degradar al último propietario: nombre antes a otro propietario.
- Retirar a un propietario con más antigüedad que usted, cambiar su rol o cambiar el quórum
  exige la aprobación de otros propietarios. Consulte [Aprobaciones y quórum](accords.md).

!!! warning "Limitación"
    - **Usuario sin divulgación**: previsto para usar los secretos a través del bastión Hornn
      sin ver nunca su valor. El rol se puede asignar, pero la integración con Hornn no se
      distribuye: hoy no da acceso a nada.
    - **Auditor**: previsto para ver el registro del casillero, sin ningún valor. El rol se
      puede asignar, pero ninguna pantalla muestra todavía ese registro.

!!! warning "Aún no disponible"
    Especificado (ADR 0020, en francés) pero todavía no programado en la aplicación ni en la
    línea de comandos: los grupos de miembros y los derechos por secreto. El motor de
    autorización los conoce, pero ningún cliente permite crearlos.

## Cambiar un rol { #changer-un-role }

En el panel de miembros, elija el nuevo rol en la lista de la línea y confirme **Donner le rôle
… ?** (*¿Asignar el rol …?*) con **Changer le rôle** (*Cambiar el rol*). La concesión se firma
en este equipo y se envía al servidor de inmediato.

Un cambio de rol no retira la lectura: para quitarle la lectura a alguien, retírelo y vuelva a
añadirlo con otro rol.

## Retirar a un miembro o abandonar un casillero { #retirer-un-membre-ou-quitter-un-casier }

- Para otro miembro (solo propietarios): **Retirer** (*Retirar*) en su línea y, después,
  confirme. La aplicación indica «Membre retiré. La clé du casier a tourné.» (*miembro
  retirado; la clave del casillero ha rotado*).
- Para usted: **Quitter le casier** (*Abandonar el casillero*). Un propietario tendrá que
  volver a añadirle.

Tras una retirada, la clave del casillero rota: el miembro retirado ya no lee las nuevas
versiones.

!!! warning "Limitación"
    Un miembro retirado **conserva su copia** del casillero tal como la había leído: sus
    dispositivos no la borran (ADR 0089, en francés, punto abierto). Lo que leyó pudo copiarlo:
    cambie las contraseñas sensibles en sus sitios y sus máquinas. Cuando alguien deja la
    organización, retírelo de cada casillero; `hirzlad` no tiene un comando para eliminar
    cuentas.

## Sin conexión y sincronización { #hors-ligne-et-synchronisation }

- Sin conexión, un casillero compartido sigue siendo legible y modificable en su equipo; las
  modificaciones se envían en la siguiente sincronización.
- Dos modificaciones concurrentes del mismo secreto se fusionan sin intervención: el valor
  descartado queda en el historial del secreto.
- Su **casillero personal** nunca se envía al servidor; solo se envían los casilleros
  compartidos.

## Otras limitaciones { #autres-limites }

!!! warning "Limitación"
    - Un casillero compartido todavía no se puede exportar como
      [exportación cifrada](../utiliser/exporter-un-casier.md).
    - Cuando el registro de claves es sospechoso, no es posible crear ningún casillero
      compartido nuevo ni ninguna concesión nueva. Consulte [Alertas del modo Servidor](alertes.md).

Desde la versión 2.2.0, la extensión de navegador también ofrece los nombres de usuario de los
casilleros compartidos que usted lee. Consulte
[Rellenar y guardar en el navegador](../utiliser/navigateur.md).

## Por línea de comandos { #en-ligne-de-commande }

```sh
hirzla casier creer Atelier
hirzla serveur chercher "Durand"
hirzla serveur verifier MEMBRE EMPREINTE
hirzla casier ajouter Atelier MEMBRE editeur --empreinte EMPREINTE
hirzla casier membres Atelier
hirzla casier retirer Atelier MEMBRE
hirzla serveur nom "Camille Durand"
hirzla set "Routeur de l'atelier" --casier Atelier
```

Roles en la línea de comandos: `proprietaire`, `gestionnaire`, `editeur`, `lecteur`,
`sans-divulgation`, `auditeur`. Consulte [Servidor, dispositivos, aprobaciones](../cli/serveur.md).
