---
title: Unirse a un servidor
description: Conecte su bóveda de contraseñas Hirzla al servidor autoalojado hirzlad de su organización con un enlace de invitación y verifique la huella del servidor.
---

# Unirse a un servidor

En modo Servidor, su bóveda sincroniza **casilleros compartidos** con el servidor `hirzlad` de
su organización. El servidor es ciego: transporta operaciones selladas en su equipo y nunca
recibe un secreto en claro ni una clave capaz de desellarlo. Su **casillero personal** nunca
sale del equipo, y la bóveda sigue siendo utilizable sin conexión.

Necesita una bóveda ya creada y desbloqueada ([Primeros pasos](../utiliser/index.md)) y un
administrador del servidor. Para la diferencia entre ambos modos, consulte
[Modo Self y modo Servidor](../decouvrir/modes.md).

!!! warning "Sin vuelta al modo Self"
    Una bóveda vinculada a un servidor sigue vinculada: ni la aplicación ni la línea de
    comandos ofrecen «abandonar el servidor». Solo una revocación del dispositivo la desvincula
    (consulte [Sus dispositivos](appareils.md)). Para conservar una bóveda independiente aparte,
    use [varias bóvedas](../utiliser/plusieurs-coffres.md).

## 1. Transmitir su identidad { #1-transmettre-votre-identite }

El administrador crea su cuenta a partir de su clave pública de miembro. Esta clave no permite
desellar ningún secreto.

1. Abra **Serveur › Votre identité** (*Servidor › Su identidad*) y haga clic en **Enregistrer
   votre clé publique…** (*Guardar su clave pública…*). Entregue el archivo al administrador.
2. Léale la **Empreinte de votre clé** (*Huella de su clave*), que aparece en la misma tarjeta,
   por otro canal: de viva voz, por teléfono. El administrador la compara antes de crear su
   cuenta.

La huella demuestra que el archivo recibido es realmente el suyo. Si viajara con él, quien
sustituyera el archivo sustituiría también la huella.

## 2. Recibir la invitación { #2-recevoir-linvitation }

El administrador le entrega un **enlace de invitación**: un texto que empieza por
`hirzla-invitation:`. Contiene la dirección del servidor, el certificado de la autoridad del
sitio y la huella del servidor. Es el mismo para todos los miembros y no contiene ningún
secreto.

El administrador le transmite también, preferiblemente por otro canal, la **huella del
servidor**: 20 caracteres en mayúsculas y dígitos, mostrados en grupos de cinco, por ejemplo
`M7QKX R4PZD 2VNBT L6WEA`. Es la línea `fingerprint` que mostró `hirzlad init`. La larga
secuencia hexadecimal de 96 caracteres (`server_key_fingerprint`, que también muestra
`hirzlad admin etat`) **no** es la que espera la aplicación. Consulte
[Instalar e inicializar hirzlad](../administrer/installer.md).

## 3. Unirse con el enlace { #3-rejoindre-avec-le-lien }

1. Abra **Serveur › Rejoindre un serveur** (*Servidor › Unirse a un servidor*) (o, en la
   pantalla de inicio, la tarjeta **Votre organisation › Rejoindre** (*Su organización ›
   Unirse*)).
2. Pegue el enlace en **Lien d'invitation** (*Enlace de invitación*) y haga clic en
   **Rejoindre avec le lien** (*Unirse con el enlace*).

![Tarjeta Rejoindre un serveur, con el campo Lien d'invitation](/assets/captures/rejoindre-un-serveur-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Tarjeta Rejoindre un serveur, con el campo Lien d'invitation](/assets/captures/rejoindre-un-serveur-sombre.webp){ .capture .sombre width="1600" height="1030" loading="lazy" }

El núcleo compara la huella contenida en el enlace con la clave que presenta el servidor
**antes de enviarle nada**. Si coinciden, la aplicación indica:

- «Serveur rattaché par le lien d'invitation, empreinte vérifiée. Le serveur reconnaît votre
  compte.» (*servidor vinculado mediante el enlace de invitación, huella verificada; el
  servidor reconoce su cuenta*): ha terminado;
- o «… Le serveur ne connaît pas encore votre compte : transmettez votre identité à
  l'administrateur.» (*el servidor aún no conoce su cuenta: transmita su identidad al
  administrador*): realice el paso 1 y haga clic en **Synchroniser** (*Sincronizar*) una vez
  creada la cuenta.

![Servidor vinculado mediante el enlace de invitación, huella verificada](/assets/captures/rejoindre-par-lien-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Servidor vinculado mediante el enlace de invitación, huella verificada](/assets/captures/rejoindre-par-lien-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Se rechaza un enlace truncado, modificado o de una versión desconocida: «Lien d'invitation non
valide ou altéré. Demandez-le à nouveau à l'administrateur du serveur, ou saisissez l'adresse,
l'autorité et l'empreinte séparément.» (*enlace de invitación no válido o alterado; vuelva a
pedírselo al administrador del servidor o introduzca por separado la dirección, la autoridad y
la huella*).

![Enlace de invitación alterado rechazado](/assets/captures/lien-d-invitation-altere-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Enlace de invitación alterado rechazado](/assets/captures/lien-d-invitation-altere-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Sin enlace: los tres elementos { #sans-lien-les-trois-elements }

Bajo «ou, sans lien, saisissez les trois éléments» (*o, sin enlace, introduzca los tres
elementos*):

1. **Adresse du serveur** (*Dirección del servidor*), tal como figura en la invitación, por
   ejemplo `hirzla://coffre.exemple.fr` (puerto 7443 por defecto).
2. **Certificat de l'autorité du site** (*Certificado de la autoridad del sitio*): **Choisir
   le fichier…** (*Elegir el archivo…*) y, después, el archivo PEM entregado con la
   invitación. Sirve para abrir la conexión cifrada, no para confiar en el servidor.
3. **Empreinte du serveur (facultative)** (*Huella del servidor, opcional*): si la tiene,
   introdúzcala. El núcleo la compara antes de enviar nada, como con un enlace.
4. Haga clic en **Rejoindre le serveur** (*Unirse al servidor*).

Si no se introduce ninguna huella, aparece la tarjeta **Confirmer l'empreinte du serveur**
(*Confirmar la huella del servidor*), con el estado «Empreinte non vérifiée» (*huella no
verificada*) y la huella que ha presentado el servidor. No se envía nada al servidor antes de
su confirmación.

1. Compárela, carácter por carácter, con la que el administrador le transmitió por otro canal.
2. Copie la huella del administrador en **Recopiez l'empreinte transmise par
   l'administrateur** (*Copie la huella transmitida por el administrador*) (se ignoran los
   espacios y los guiones).
3. Haga clic en **Confirmer l'empreinte** (*Confirmar la huella*).

![Tarjeta Confirmer l'empreinte du serveur, huella no verificada](/assets/captures/confirmer-l-empreinte-clair.webp){ .capture width="1600" height="1031" loading="lazy" }

## Si la huella no coincide { #si-lempreinte-differe }

Con un enlace o una huella introducida, el núcleo rechaza la conexión: «Empreinte inattendue :
elle ne correspond pas à la clé présentée. Rien n'a été enregistré ni envoyé. Vérifiez
l'empreinte auprès de son détenteur par un autre canal ; si elle est exacte, quelqu'un
s'interpose peut-être entre vous et le serveur.» (*huella inesperada: no corresponde a la clave
presentada; no se ha guardado ni enviado nada; verifique la huella con su titular por otro
canal; si es correcta, quizá alguien se interpone entre usted y el servidor*).

![Rechazo Empreinte inattendue: no se ha guardado ni enviado nada](/assets/captures/empreinte-inattendue-clair.webp){ .capture width="1600" height="1031" loading="lazy" }

Qué hacer:

1. No confirme nada ni vuelva a intentarlo con otra huella.
2. Llame al administrador y relean juntos la huella, por un canal que usted conozca (teléfono,
   de viva voz), no por el mensaje que le hizo llegar el enlace.
3. Si la huella del administrador es exactamente la que introdujo, no se conecte desde esa
   red: puede que un intermediario esté presentando otra clave. El administrador verifica el
   servidor y la red.

Un simple error al copiar se corrige releyendo la huella: solo contiene las letras de la A a la
Z y los dígitos del 2 al 7 (nunca 0 ni 1).

## Después de la vinculación { #apres-le-rattachement }

La tarjeta **Connexion** (*Conexión*) muestra la **Adresse** (*Dirección*), la **Empreinte**
(*Huella*) («vérifiée», *verificada*) y la **Dernière synchronisation** (*Última
sincronización*). La barra superior muestra el estado («Synchronisé à 10:05», *sincronizado a
las 10:05*) y un botón **Synchroniser**.

![Vista Serveur tras la vinculación: conexión sincronizada y registro coherente](/assets/captures/serveur-synchronise-clair.webp){ .capture width="1600" height="1031" loading="lazy" }

- **Synchronisation automatique** (*Sincronización automática*): Désactivée (*Desactivada*),
  Toutes les minutes (*Cada minuto*), **Toutes les 5 minutes** (*Cada 5 minutos*, por
  defecto), Toutes les 15 minutes (*Cada 15 minutos*), Toutes les heures (*Cada hora*). Ajuste
  propio de este equipo.
- El núcleo solo se conecta durante una sincronización o una acción de compartición, y solo
  con el servidor vinculado.
- Sin conexión, sus casilleros siguen siendo legibles y modificables; las modificaciones se
  envían en la siguiente sincronización. Dos modificaciones concurrentes se fusionan sin
  intervención; el valor descartado queda en el historial del secreto.
- A continuación, inscriba su **Nom affiché** (*Nombre visible*) (Serveur › Votre identité):
  los demás miembros solo pueden encontrarle por ese nombre. Consulte
  [Casilleros compartidos y roles](casiers-partages.md).

## Por línea de comandos { #en-ligne-de-commande }

```sh
hirzla serveur identite --sortie ma-cle-de-membre       # archivo para el administrador
hirzla serveur rejoindre 'hirzla-invitation:…'          # o @archivo-del-enlace
hirzla serveur rejoindre hirzla://coffre.exemple.fr --ac autorite.pem --empreinte M7QKXR4PZD2VNBTL6WEA
hirzla serveur confirmer M7QKXR4PZD2VNBTL6WEA           # si se unió sin --empreinte
hirzla serveur etat
hirzla serveur sync
```

Para crear de entrada una nueva bóveda vinculada al servidor, junto a una bóveda existente:
`hirzla coffres rejoindre ALIAS LIEN`. Consulte
[Servidor, dispositivos, aprobaciones](../cli/serveur.md).

!!! info "Próxima versión"
    Disponible en la rama de desarrollo, todavía no en una versión publicada (2.2.0).

En la rama de desarrollo, `hirzlad` genera un enlace de invitación **versión 2** en cuanto la
organización ha registrado un casillero de política (consulte
[Tipos de cuenta y política de la organización](organisation.md)). Hirzla 2.2.0 rechaza ese
enlace como no válido; el administrador puede generar un enlace de la versión anterior con
`hirzlad invitation --v1`.
