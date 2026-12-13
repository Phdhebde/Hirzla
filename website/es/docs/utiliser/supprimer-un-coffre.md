---
title: Eliminar una bóveda
description: Borre una bóveda de contraseñas Hirzla de un equipo, desde la aplicación o la línea de comandos, y sepa qué queda en el disco y en el servidor.
---

# Eliminar una bóveda

Desde la versión 2.2.0 (ADR 0091), Hirzla borra por sí mismo una bóveda de su equipo: su archivo,
todos sus secretos y las claves de sus métodos de desbloqueo. Sin copia de seguridad ni otro
dispositivo, lo que se elimina no se puede recuperar.

!!! warning "Antes de eliminar"
    Haga una [exportación cifrada](exporter-un-casier.md) de los casilleros que quiera conservar,
    o una copia del archivo de la bóveda, si pudiera necesitarlos. La eliminación es
    irreversible.

## Desde la aplicación { #depuis-lapplication }

1. Muestre la bóveda que desea eliminar (su pestaña, si tiene varias) y desbloquéela.
2. Abra **Réglages › Données › Supprimer ce coffre** (*Ajustes › Datos › Eliminar esta
   bóveda*) y haga clic en **Supprimer ce coffre…** (*Eliminar esta bóveda…*).
3. El cuadro de diálogo **Supprimer « alias »** (*Eliminar «alias»*) recuerda lo que se perderá.
   El botón muestra **Supprimer (5)** (*Eliminar (5)*) y permanece atenuado durante 5 segundos;
   luego pasa a **Supprimer** (*Eliminar*). Haga clic en él.
4. Segunda confirmación: escriba la **Mot de passe maître** (*Contraseña maestra*) y haga clic en
   **Supprimer avec le mot de passe** (*Eliminar con la contraseña*), o use un método registrado
   (**Supprimer avec Windows Hello**, *Eliminar con Windows Hello*; **Supprimer avec Touch ID**,
   *Eliminar con Touch ID*; **Supprimer avec Clé de sécurité FIDO2**, *Eliminar con llave de
   seguridad FIDO2*).
5. La aplicación anuncia «Coffre supprimé de ce poste.» (*Bóveda eliminada de este equipo.*) y
   luego muestra la bóveda predeterminada, o la pantalla de creación si no queda ninguna.

Si falla (contraseña incorrecta, gesto cancelado), el mensaje termina con «Rien n'a été
supprimé.» (*No se ha eliminado nada.*) y puede volver a intentarlo.

### La prueba de 60 segundos { #la-preuve-de-60-secondes }

La segunda confirmación es un desbloqueo real: la aplicación bloquea la bóveda y luego hace que la
desbloquee con su contraseña o su método. El núcleo solo borra si la bóveda se desbloqueó **hace
menos de 60 segundos** respecto a la solicitud; si no, la bloquea y lo rechaza. Así, un cliente
que se haya quedado abierto no puede eliminar la bóveda por error, y se aplica el freno habitual
de los fallos de desbloqueo.

## En la línea de comandos { #en-ligne-de-commande }

```sh
hirzla coffres supprimer ALIAS
```

El comando muestra la advertencia, espera 5 segundos, le hace **volver a escribir el alias** y
luego pide la contraseña maestra. Requiere un terminal: ninguna opción permite ejecutarlo en un
script. Responde «Coffre « ALIAS » supprimé de cet appareil.» (*Bóveda «ALIAS» eliminada de este
dispositivo.*).

No lo confunda con `hirzla coffres retirer ALIAS`, que solo retira la bóveda de la lista y
**conserva** su archivo. Consulte [Varias bóvedas](plusieurs-coffres.md).

## Qué se borra y qué no { #ce-qui-est-efface-et-ce-qui-ne-lest-pas }

| Lo borra Hirzla | No se borra |
| --- | --- |
| El archivo de la bóveda | Las copias hechas en otros lugares: copias de seguridad, exportaciones, sincronización de archivos (OneDrive, Dropbox, Nextcloud…) |
| Las claves de hardware de sus métodos (Windows Hello, Touch ID, llave FIDO2, vinculación al equipo) | Los fragmentos del kit de recuperación entregados a terceros (sin el archivo ya no desbloquean nada) |
| El anexo del modo Servidor y la copia local de los casilleros compartidos | La inscripción del dispositivo en el servidor (vea más abajo) |
| La entrada de la bóveda en la lista de bóvedas | |

!!! warning "Limitación"
    Hirzla elimina el archivo sin sobrescribirlo. En un disco SSD o un sistema de archivos con
    registro en diario, sobrescribir con ceros no garantiza nada: algunos bloques del archivo
    antiguo pueden seguir siendo legibles en el soporte. Siguen cifrados y solo se desbloquean con
    la contraseña maestra o con t fragmentos del kit. Para un soporte que se vaya a destruir, cifre
    todo el disco (BitLocker, FileVault, LUKS) y bórrelo con las herramientas del sistema.

## Bóveda conectada a un servidor { #coffre-relie-a-un-serveur }

En modo Servidor, la eliminación también borra la copia local de los casilleros compartidos y la
vinculación al servidor. Pero el dispositivo **sigue inscrito** en el servidor y en los casilleros
compartidos. El cuadro de diálogo lo dice: «Ce poste reste inscrit au serveur. Révoquez-le depuis
un autre appareil de certification (Serveur › Vos appareils) pour que les casiers partagés
changent de clé.» (*Este equipo sigue inscrito en el servidor. Revóquelo desde otro dispositivo
de certificación, Servidor › Sus dispositivos, para que los casilleros compartidos cambien de
clave.*)

1. En otro de sus dispositivos de certificación, abra **Serveur › Vos appareils** (*Servidor ›
   Sus dispositivos*).
2. Haga clic en **Révoquer** (*Revocar*) en la fila del dispositivo eliminado. Los casilleros
   compartidos cambian de clave.

Consulte [Sus dispositivos](../equipe/appareils.md). Si el equipo eliminado era su único
dispositivo de certificación, ya no puede revocarlo usted mismo: pida a los propietarios de sus
casilleros compartidos que le retiren de ellos y avise al administrador del servidor.

!!! warning "Aún no disponible"
    Propuesto (ADR 0091, parte B) pero todavía no programado: la baja del dispositivo en el
    servidor en el momento de la eliminación, sin pasar por otro dispositivo.
