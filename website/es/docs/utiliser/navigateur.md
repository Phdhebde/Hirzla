---
title: Rellenar y guardar en el navegador
description: Rellene una contraseña cuando lo pida en Firefox, Chrome o Edge con la extensión de Hirzla, solo en el sitio exacto por https, y guarde un usuario.
---

# Rellenar y guardar en el navegador

La extensión de Hirzla rellena un usuario guardado en su bóveda cuando usted lo pide, y solo en el
sitio exacto, por `https`, para el que se guardó. También permite guardar el usuario que acaba de
escribir en una página y generar una contraseña. No guarda nada y nunca desbloquea la bóveda: es
el núcleo quien lee y escribe.

Para instalar la extensión y su host nativo, consulte
[Instalar la extensión](../installer/extension.md). Las llaves de acceso (passkeys) tienen su
propia página: [Llaves de acceso](cles-d-acces.md).

## Antes de empezar { #avant-de-commencer }

- Desbloquee la bóveda con la aplicación o con `hirzla unlock`. Con la bóveda bloqueada, la
  ventana de la extensión muestra «Le coffre est verrouillé. Ouvrez-le avec l'application ou
  « hirzla unlock », puis rouvrez Hirzla.» (*La bóveda está bloqueada. Desbloquéela con la
  aplicación o con «hirzla unlock» y vuelva a abrir Hirzla.*) y un botón **Ouvrir Hirzla**
  (*Abrir Hirzla*).
- **Ouvrir Hirzla** trae la ventana de la aplicación al primer plano. No inicia la aplicación: si
  no está en ejecución, la extensión responde «Ouvrez Hirzla sur ce poste.» (*Abra Hirzla en este
  equipo.*).
- El botón del candado en la parte superior de la ventana (**Verrouiller le coffre**, *Bloquear la
  bóveda*) bloquea todas las bóvedas desbloqueadas en este equipo.

## Rellenar un usuario { #remplir-un-identifiant }

1. Vaya a la página de inicio de sesión del sitio.
2. Haga clic en el icono de Hirzla de la barra del navegador, o pulse ++alt+shift+h++ (atajo
   modificable en la configuración del navegador).
3. La ventana muestra el origen exacto de la página y «Site vérifié : domaine exact, en https»
   (*Sitio verificado: dominio exacto, por https*). En **Identifiants pour ce site** (*Usuarios
   para este sitio*), haga clic en **Remplir** (*Rellenar*) junto a la cuenta deseada.

La extensión rellena la contraseña, y el usuario si está visible en el mismo formulario, antes del
campo de la contraseña. No envía el formulario: es usted quien hace clic en el botón de inicio de
sesión. Nunca se rellena nada sin su clic.

Ningún usuario para esa dirección: «Aucun identifiant enregistré pour ce site exact.» (*Ningún
usuario guardado para este sitio exacto.*). Lista demasiado larga: «D'autres identifiants
existent : utilisez l'application.» (*Existen otros usuarios: use la aplicación.*).

### Qué se ofrece { #ce-qui-est-propose }

- Los secretos del tipo **Mot de passe** (*Contraseña*), fuera de la papelera, que tienen una
  dirección web.
- Desde la versión 2.2.0, los de los **casilleros compartidos** que usted puede leer (modo
  Servidor). Antes solo se ofrecía el casillero personal.
- Con varias bóvedas desbloqueadas (desde la 2.1.0), los usuarios de cada bóveda desbloqueada,
  cada uno marcado como «Coffre : alias» (*Bóveda: alias*). Una bóveda bloqueada nunca se
  consulta: la extensión lo indica («Coffre verrouillé : …», *Bóveda bloqueada: …*) y no ofrece
  sus usuarios. Consulte [Varias bóvedas](plusieurs-coffres.md).

## Las reglas del origen { #les-regles-de-lorigine }

Estas reglas protegen contra el phishing: a un sitio falso no se le ofrece ninguna contraseña.

| Regla | Efecto |
| --- | --- |
| `https` obligatorio | Una página por `http` se rechaza: «Hirzla ne remplit que les pages servies en https.» (*Hirzla solo rellena las páginas servidas por https.*) |
| Host exacto | El host de la página debe ser exactamente uno de los hosts guardados con el secreto. Ni subdominio, ni dominio superior, ni variante con `www.`: `compte.exemple.fr` no rellena `exemple.fr`, y viceversa. Un nombre internacionalizado se compara en su forma ASCII. |
| Puerto | El puerto no se tiene en cuenta: `https://exemple.fr:8443` y `https://exemple.fr` son el mismo sitio. |
| Origen releído | El origen leído al abrir la ventana se vuelve a leer justo antes de rellenar. Si la página ha cambiado entretanto: «La page a changé entre-temps. Rouvrez Hirzla sur la page voulue.» (*La página ha cambiado entretanto. Vuelva a abrir Hirzla en la página deseada.*) |
| Documento principal | Solo se rellena el documento principal de la página, nunca un marco (`iframe`) ni un componente cerrado (shadow DOM): «Remplissage refusé : seul le document principal de la page est rempli.» (*Autorrelleno rechazado: solo se rellena el documento principal de la página.*) |
| Campo visible | El campo de la contraseña debe mostrarse, ser suficientemente opaco, medir al menos 8 × 8 píxeles y no estar tapado: si no, «Remplissage refusé : le champ de mot de passe est masqué ou recouvert.» (*Autorrelleno rechazado: el campo de contraseña está oculto o tapado.*) |

Para que un secreto se ofrezca en un sitio, añada la dirección exacta en el campo **Adresses web
(une par ligne)** (*Direcciones web, una por línea*) del secreto, en la aplicación. Consulte
[Gestionar sus secretos](secrets.md).

## Guardar un usuario { #enregistrer-un-identifiant }

1. Escriba su usuario y su contraseña en la página, sin enviar todavía.
2. Abra la ventana de la extensión y haga clic en **Enregistrer l'identifiant saisi** (*Guardar
   el usuario escrito*).
3. El formulario **Nouvel identifiant** (*Nuevo usuario*) recoge lo escrito en la página.
   Compruebe el **Titre** (*Título*) y el **Identifiant** (*Usuario*). Con varias bóvedas
   desbloqueadas, elija la **Coffre** (*Bóveda*).
4. Haga clic en **Enregistrer** (*Guardar*). La extensión anuncia «Identifiant enregistré.»
   (*Usuario guardado.*).

El texto del formulario recuerda que la contraseña se guardará únicamente para el origen
mostrado. En la versión 2.2.0, el usuario va al casillero personal de la bóveda elegida, en la
raíz. Si no se elige bóveda, va a la bóveda predeterminada si está desbloqueada; si no, a la
primera bóveda desbloqueada.

- Un usuario que ya existe para ese sitio, con el mismo nombre de usuario, nunca se sustituye:
  «Un identifiant avec ce nom existe déjà pour ce site. Modifiez-le dans l'application.» (*Ya
  existe un usuario con este nombre para este sitio. Modifíquelo en la aplicación.*).
- La extensión no detecta el envío de un formulario: no ofrece nada por sí misma; es usted quien
  hace clic en **Enregistrer l'identifiant saisi**.

!!! info "Próxima versión"
    Disponible en la rama de desarrollo, todavía no en una versión publicada (2.2.0).

En la rama de desarrollo, el formulario **Nouvel identifiant** incorpora dos listas, **Casier**
(*Casillero*) y **Dossier** (*Carpeta*), con la opción «Racine du casier» (*Raíz del casillero*).
Ofrecen los casilleros en los que usted puede escribir, incluido un casillero compartido en el que
su rol sea Editor o superior. Con un núcleo más antiguo, las listas no aparecen y el usuario va al
casillero personal.

## Generar una contraseña { #generer-un-mot-de-passe }

La tarjeta **Générateur** (*Generador*) de la ventana genera una contraseña a través del núcleo:

1. Ajuste la **Longueur** (*Longitud*; 8 a 128, 20 de forma predeterminada) y la casilla
   **Symboles** (*Símbolos*; marcada de forma predeterminada).
2. Haga clic en **Générer** (*Generar*).
3. En una página de registro o de cambio de contraseña, haga clic en **Utiliser sur cette page**
   (*Usar en esta página*). En la versión 2.2.0, la extensión rellena los campos de nueva
   contraseña de la página y luego abre el formulario **Nouvel identifiant** para guardarla.

Este generador no tiene modos ni perfiles. Para una frase de contraseña, un PIN o un perfil, use
el [generador de la aplicación](generateur.md).

!!! info "Próxima versión"
    Disponible en la rama de desarrollo, todavía no en una versión publicada (2.2.0).

En la rama de desarrollo, **Utiliser sur cette page** abre primero el formulario («Le mot de passe
généré sera enregistré, puis rempli dans la page, pour …», *La contraseña generada se guardará y
luego se rellenará en la página, para …*) con el botón **Enregistrer et remplir** (*Guardar y
rellenar*). La contraseña se guarda en la bóveda antes de rellenarse: ya no puede perderse si se
cierra la página. Después, la extensión anuncia «Identifiant enregistré et rempli dans la page.»
(*Usuario guardado y rellenado en la página.*).

## Mensajes de error { #messages-derreur }

| Mensaje | Qué hacer |
| --- | --- |
| «L'hôte Hirzla n'est pas installé pour ce navigateur…» (*El host de Hirzla no está instalado para este navegador…*) | Falta el manifiesto del host nativo: consulte [Instalar la extensión](../installer/extension.md). |
| «Le noyau Hirzla n'est pas démarré…» (*El núcleo de Hirzla no está iniciado…*) | Desbloquee la bóveda con la aplicación o con `hirzla unlock`. |
| «Le processus à l'écoute n'est pas le noyau Hirzla attendu : connexion refusée.» (*El proceso a la escucha no es el núcleo de Hirzla esperado: conexión rechazada.*) | Otro programa se hace pasar por el núcleo. Detenga Hirzla y vuelva a instalarlo desde una fuente verificada. |
| «Aucun champ de mot de passe visible sur cette page.» (*No hay ningún campo de contraseña visible en esta página.*) | Abra el formulario de inicio de sesión del sitio y vuelva a intentarlo. |
| «Saisissez d'abord un mot de passe dans la page.» (*Escriba primero una contraseña en la página.*) | Para **Enregistrer l'identifiant saisi**, la página debe contener la contraseña escrita. |
| «Ce coffre n'est plus inscrit sur ce poste. Rouvrez Hirzla.» (*Esta bóveda ya no está registrada en este equipo. Vuelva a abrir Hirzla.*) | La bóveda se ha retirado o eliminado entretanto: cierre y vuelva a abrir la ventana. |

## Limitaciones { #limites }

!!! warning "Limitación"
    La extensión no actualiza una contraseña existente: modifíquela en la aplicación. No escribe
    códigos TOTP, no rellena marcos ni páginas por `http` y no memoriza una dirección nueva en el
    momento de rellenar (ADR 0092). No está publicada en ninguna tienda (Firefox Add-ons, Chrome
    Web Store): se instala manualmente.
