---
title: Escritura automática en las aplicaciones
description: Haga que Hirzla escriba un usuario o una contraseña en otra aplicación, en Windows o Linux X11, sin pulsar nunca Intro.
---

# Escritura automática en las aplicaciones

Hirzla puede escribir con el teclado, en su lugar, el usuario o la contraseña de un secreto en
otra aplicación: un cliente pesado, una consola de administración, una ventana de inicio de
sesión. El valor no pasa por el portapapeles. Hirzla le indica primero el nombre de la aplicación
que lo va a recibir, y nunca pulsa Intro.

Función disponible desde la versión 1.0.0 (ADR 0072), en **Windows** y en **Linux con sesión
X11**.

## Sistemas compatibles { #systemes-pris-en-charge }

| Sistema | Escritura automática |
| --- | --- |
| Windows | Sí |
| Linux, sesión X11 | Sí, si el servidor X tiene la extensión XTEST |
| Linux, sesión Wayland | No, ni siquiera con XWayland: una sesión Wayland oculta sus ventanas a los programas X |
| macOS | No |

En un sistema no compatible, el botón **Saisir dans une application…** (*Escribir en una
aplicación…*) no aparece en la ficha del secreto.

!!! warning "Aún no disponible"
    Especificado (ADR 0072) pero todavía no programado: la escritura automática en macOS.

## Escribir en una aplicación { #saisir-dans-une-application }

1. En la otra aplicación, coloque el cursor en el campo deseado.
2. Vuelva a Hirzla, abra la ficha del secreto y haga clic en **Saisir dans une application…**.
3. En **Que saisir ?** (*¿Qué escribir?*), elija el valor y haga clic en **Continuer**
   (*Continuar*).
4. La ventana de Hirzla se minimiza. Se identifica la aplicación que recupera el teclado en los
   3 segundos siguientes; luego Hirzla vuelve y muestra «Hirzla va saisir … de « titre » dans :»
   (*Hirzla va a escribir … de «título» en:*), seguido del nombre de la aplicación, de su ruta y
   del título de su ventana.
5. Compruebe que es realmente la aplicación esperada y haga clic en **Saisir** (*Escribir*). Si
   no, **Annuler** (*Cancelar*).
6. Hirzla escribe el valor y anuncia «Saisi dans … Validez vous-même dans l'application.»
   (*Escrito en … Confirme usted mismo en la aplicación.*). Confirme en la aplicación.

![Cuadro de diálogo Saisir dans une application: elección del valor que escribir](/assets/captures/saisie-choix-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Cuadro de diálogo Saisir dans une application: elección del valor que escribir](/assets/captures/saisie-choix-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Aviso que indica la aplicación y la ventana que recibirán lo escrito](/assets/captures/saisie-avertissement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Aviso que indica la aplicación y la ventana que recibirán lo escrito](/assets/captures/saisie-avertissement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Justo antes de la primera pulsación, Hirzla vuelve a comprobar que la ventana que tiene el teclado
es la misma que la anunciada. Si ha cambiado, no se escribe nada.

## Qué se puede escribir { #ce-qui-peut-etre-saisi }

| Tipo de secreto | Opciones ofrecidas en «Que saisir ?» |
| --- | --- |
| Mot de passe (*Contraseña*) | «L'identifiant, Tab, puis le mot de passe» (*El usuario, Tab y luego la contraseña*), «Le mot de passe» (*La contraseña*), «L'identifiant» (*El usuario*), «Le contenu ou les notes (une seule ligne)» (*El contenido o las notas, una sola línea*) |
| Note (*Nota*) | «Le contenu ou les notes (une seule ligne)» |
| Clé SSH (*Clave SSH*) | «La phrase de passe» (*La frase de contraseña*) |
| Code TOTP (*Código TOTP*) | «L'identifiant» (el código en sí no se ofrece) |
| Connexion SSH, Connexion RDP, Clé d'accès (*Conexión SSH, Conexión RDP, Llave de acceso*) | Ninguna: el botón no aparece |

Solo se ofrecen las opciones cuyo campo está rellenado. Un secreto en la papelera no se puede
escribir. El valor escrito no puede superar los 4096 caracteres ni contener caracteres de
control: una nota de varias líneas se rechaza.

!!! warning "Aún no disponible"
    Especificado (ADR 0072) pero todavía no programado: la escritura del código TOTP de un solo
    uso. Copie el código desde la ficha con **Copier le code TOTP** (*Copiar el código TOTP*).

## El aviso y los terminales { #lavertissement-et-les-terminaux }

- En el aviso, la casilla **Ne plus m'avertir pour cette application** (*No volver a avisarme
  para esta aplicación*) omite este paso la vez siguiente: Hirzla escribe en cuanto identifica la
  aplicación. La lista de estas aplicaciones es propia del equipo. Se gestiona en **Réglages ›
  Général › Sur ce poste › Applications sans avertissement de saisie** (*Ajustes › General
  › En este equipo › Aplicaciones sin aviso de escritura*), con **Avertir de nouveau** (*Volver a
  avisar*) y **Avertir de nouveau pour toutes** (*Volver a avisar para todas*). Consulte
  [Ajustes](reglages.md).
- Para un terminal o una consola (PowerShell, `cmd`, GNOME Terminal, Konsole, kitty…), el aviso
  se muestra siempre, con la mención «C'est un terminal : ce qui y est saisi peut rester dans
  l'historique des commandes.» (*Es un terminal: lo que se escribe en él puede quedar en el
  historial de comandos.*). La casilla no se ofrece en ese caso.

## Limitaciones { #limites }

!!! warning "Limitación"
    Una vez escrito, el valor es visible para la aplicación que lo recibe y para cualquier
    programa que observe el teclado, igual que una pulsación manual. El nombre de un programa es
    un indicio, no una prueba: un software malicioso puede llevar el nombre de un programa
    conocido. Hirzla nunca pulsa Intro: un campo mal elegido no confirma nada por sí solo.

En la línea de comandos no existe la escritura automática: la CLI copia al portapapeles. Consulte
[Secretos en la línea de comandos](../cli/secrets.md).
