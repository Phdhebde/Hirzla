---
title: Kit de recuperación y contraseña maestra
description: Prevea el olvido de la contraseña maestra con un kit de recuperación en varios fragmentos, desbloquee la bóveda con el kit y cambie la contraseña.
---

# Kit de recuperación y contraseña maestra

Sin contraseña maestra ni kit de recuperación, una bóveda de Hirzla no se puede volver a
desbloquear: nadie, ni siquiera el editor, tiene una clave de emergencia. El kit de recuperación
reparte una clave de emergencia en varios fragmentos; un número elegido de esos fragmentos, reunidos,
vuelve a desbloquear la bóveda e impone una nueva contraseña maestra. Disponible desde la versión
1.0.0 (ADR 0034).

## Cómo funciona el kit { #comment-fonctionne-le-kit }

- Usted elige **n** fragmentos que crear y **t** fragmentos necesarios, de 2 a 16 (de forma
  predeterminada, 3 fragmentos, de los que se necesitan 2). Cualquier combinación de t fragmentos vuelve
  a desbloquear la bóveda; t − 1 fragmentos no revelan nada.
- Cada fragmento es un archivo `.hirzla-part`, propio de esta bóveda y de este kit. La bóveda no
  guarda la clave de emergencia en sí.
- Una bóveda tiene **un kit como máximo**. Crear uno nuevo sustituye al anterior: los fragmentos
  antiguos ya no desbloquean la bóveda.
- El kit sigue siendo válido después de usarse, y un cambio de contraseña maestra no lo modifica.
- La existencia de un kit y sus números t y n se pueden leer en la cabecera de la bóveda, sin
  desbloquearla: es lo que permite mostrar «Ouvrir avec le kit» (*Desbloquear con el kit*) en una
  bóveda bloqueada.

!!! warning "t fragmentos equivalen a la contraseña maestra"
    Reunidos, t fragmentos desbloquean la bóveda igual que la contraseña. Entregue cada fragmento a una
    persona de confianza distinta, o guárdelos en lugares distintos (memoria USB en una caja
    fuerte, sobre cerrado). No guarde t fragmentos en el mismo lugar, ni en el equipo.

## Crear el kit { #creer-le-kit }

El recorrido de creación de la bóveda lo propone en el paso «Prévoyez l'oubli du mot de passe
maître» (*Prevea el olvido de la contraseña maestra*), con **Créer le kit de recouvrement…**
(*Crear el kit de recuperación…*): 3 fragmentos, de los que se necesitan 2.

![Paso Prévoyez l'oubli du mot de passe maître del primer inicio](/assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Paso Prévoyez l'oubli du mot de passe maître del primer inicio](/assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Para elegir los números, o si hizo clic en «Plus tard, depuis les réglages» (*Más tarde, desde los
ajustes*):

1. Abra **Réglages › Sécurité › Kit de recouvrement** (*Ajustes › Seguridad › Kit de
   recuperación*).
2. Ajuste **Parts à créer** (*Fragmentos que crear*; n) y **Parts nécessaires** (*Fragmentos necesarios*;
   t).
3. Haga clic en **Créer le kit…** (*Crear el kit…*), o en **Remplacer le kit…** (*Sustituir el
   kit…*) si ya existe un kit, tras confirmar, y elija una carpeta.
4. La aplicación muestra «Kit N créé : t parts sur n rouvrent le coffre.» (*Kit N creado: t fragmentos
   de n vuelven a desbloquear la bóveda.*) y la lista de los archivos escritos, legibles solo por
   su cuenta.
5. Entregue cada fragmento a una persona distinta y luego borre los archivos de esa carpeta.

![Tarjeta Kit de recouvrement de los ajustes, con un kit activo](/assets/captures/kit-de-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Tarjeta Kit de recouvrement de los ajustes, con un kit activo](/assets/captures/kit-de-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La tarjeta indica «Kit N en place : t parts sur n rouvrent le coffre.» (*Kit N activo: t fragmentos de
n vuelven a desbloquear la bóveda.*) o, sin kit, «Aucun kit de recouvrement : sans le mot de passe
maître, le coffre ne peut pas être rouvert.» (*Ningún kit de recuperación: sin la contraseña
maestra, la bóveda no se puede volver a desbloquear.*). **Retirer le kit** (*Retirar el kit*) lo
elimina: sus fragmentos ya no desbloquean la bóveda.

## Desbloquear la bóveda con el kit { #ouvrir-le-coffre-avec-le-kit }

1. Reúna al menos t fragmentos y cópielos en el equipo.
2. En la pantalla «Ouvrir le coffre» (*Desbloquear la bóveda*), haga clic en **Mot de passe perdu ?
   Ouvrir avec le kit de recouvrement** (*¿Contraseña perdida? Desbloquear con el kit de
   recuperación*); el enlace solo aparece si existe un kit.
3. Haga clic en **Choisir les parts…** (*Elegir los fragmentos…*) y seleccione los archivos
   `.hirzla-part`.
4. Escriba una **Nouveau mot de passe maître** (*Nueva contraseña maestra*; 12 caracteres como
   mínimo) y su **Confirmation** (*Confirmación*).
5. Haga clic en **Ouvrir le coffre** (*Desbloquear la bóveda*). La aplicación anuncia «Coffre
   ouvert avec le kit de recouvrement. Votre nouveau mot de passe maître est en place.» (*Bóveda
   desbloqueada con el kit de recuperación. Su nueva contraseña maestra está activa.*).

![Cuadro de diálogo Ouvrir avec le kit de recouvrement: fragmentos elegidos y nueva contraseña](/assets/captures/ouvrir-avec-le-kit-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Cuadro de diálogo Ouvrir avec le kit de recouvrement: fragmentos elegidos y nueva contraseña](/assets/captures/ouvrir-avec-le-kit-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

El núcleo verifica cada fragmento antes de usarlo: se rechaza un fragmento de otra bóveda, de un kit
antiguo o modificado. Un fallo cuenta como un fallo de desbloqueo, con la misma espera impuesta
tras varios intentos. Después, borre los fragmentos del equipo.

## Cambiar la contraseña maestra { #changer-le-mot-de-passe-maitre }

1. Abra **Réglages › Sécurité › Mot de passe maître** (*Ajustes › Seguridad › Contraseña
   maestra*).
2. Escriba la **Mot de passe actuel** (*Contraseña actual*), la **Nouveau mot de passe** (*Nueva
   contraseña*; 12 caracteres como mínimo) y su **Confirmation**.
3. Haga clic en **Changer le mot de passe** (*Cambiar la contraseña*). La aplicación anuncia «Mot
   de passe maître changé.» (*Contraseña maestra cambiada.*).

El núcleo vuelve a sellar la clave de la bóveda con la nueva contraseña; sus secretos no se
vuelven a cifrar. La contraseña anterior ya no desbloquea la bóveda. El kit de recuperación sigue
siendo válido: si cambia de contraseña porque un fragmento puede haberse visto comprometido, cree
también un kit nuevo. Para elegir una buena contraseña, consulte la guía
[Elegir una contraseña maestra](../guides/mot-de-passe-maitre.md).

## En la línea de comandos { #en-ligne-de-commande }

```sh
hirzla recovery status                         # kit activo, t y n
hirzla recovery create 2 3 ~/parts-hirzla      # t = 2, n = 3, carpeta de salida
hirzla recovery unlock part1.hirzla-part part2.hirzla-part
hirzla recovery remove
hirzla passwd                                  # cambiar la contraseña maestra
```

Consulte [Bóvedas, desbloqueo, recuperación](../cli/coffre.md).

## Modo Servidor y bóveda vinculada al equipo { #mode-serveur-et-coffre-lie-au-poste }

- El kit vuelve a desbloquear la **bóveda local** de este equipo. Los casilleros compartidos de un
  servidor siguen sus propias reglas (roles, quórum): el kit no da ningún permiso adicional sobre
  ellos.
- Una bóveda vinculada a un equipo (`hirzla methods bind`, macOS) solo se desbloquea en otro
  dispositivo con el kit. Consulte [Bloquear y desbloquear](deverrouillage.md).
