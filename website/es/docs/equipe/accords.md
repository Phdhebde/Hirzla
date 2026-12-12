---
title: Aprobaciones y quórum
description: "Apruebe entre varios propietarios la retirada de un propietario o un cambio de quórum en un casillero compartido de Hirzla: preparar, firmar, aplicar."
---

# Aprobaciones y quórum

En un casillero compartido, las acciones que podrían privar a un propietario de su casillero
exigen la aprobación firmada de varios propietarios: es el **quórum**. Así, un solo equipo
comprometido no puede expulsar a los demás propietarios. Las solicitudes y las aprobaciones
viajan selladas a través del servidor, que no puede ni leerlas ni firmarlas; cada equipo
verifica cada firma. Disponible desde la versión 1.0.0 (ADR 0044 y 0070, en francés).

## Las acciones que exigen una aprobación { #les-actions-qui-exigent-un-accord }

| Acción | Aprobación exigida |
| --- | --- |
| Retirar a un propietario con **más antigüedad** que usted en el casillero | Sí |
| Cambiar el rol de un propietario con más antigüedad que usted | Sí |
| Cambiar el quórum del casillero | Sí, según el quórum vigente |
| Retirar a un propietario con menos antigüedad, o cambiar su rol | No: el de más antigüedad actúa solo |
| Cualquier otra acción (añadir un miembro, cambiar el rol de alguien que no es propietario…) | No |

## El quórum { #le-quorum }

- El quórum es el número de propietarios que deben aprobar la acción, **usted incluido**. Vale
  **2** por defecto y se ajusta de 2 a 16, casillero por casillero.
- Una aprobación solo puede proceder de **otro propietario** del casillero, que no sea ni el
  solicitante ni el miembro afectado.
- Con solo dos propietarios, el de menos antigüedad no puede, por tanto, retirar al de más
  antigüedad: hace falta un tercer propietario que firme.
- El panel de miembros recuerda el quórum vigente: «Quorum : N propriétaires doivent agréer le
  retrait d'un propriétaire plus ancien, un changement de son rôle ou du quorum.» (*quórum: N
  propietarios deben aprobar la retirada de un propietario con más antigüedad, un cambio de su
  rol o del quórum*).

## Preparar una solicitud { #preparer-une-demande }

1. Abra el casillero y, después, **Membres et rôles** (*Miembros y roles*).
2. En la línea del propietario afectado, haga clic en **Demander l'accord pour le retirer…**
   (*Solicitar la aprobación para retirarlo…*) o **Demander l'accord pour changer son rôle…**
   (*Solicitar la aprobación para cambiar su rol…*) (aparecen cuando la acción exige una
   aprobación; **Retirer** (*Retirar*) aparece entonces atenuado, con el motivo). Para el
   quórum, haga clic en **Changer le quorum…** (*Cambiar el quórum…*) e introduzca el **Nouveau
   quorum (propriétaires qui doivent agréer)** (*Nuevo quórum, propietarios que deben
   aprobar*).
3. En **Demander l'accord des propriétaires** (*Solicitar la aprobación de los propietarios*),
   haga clic en **Préparer la demande** (*Preparar la solicitud*).

![Panel Membres: la retirada de un propietario con más antigüedad requiere una aprobación](/assets/captures/membres-accord-requis-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Panel Membres: la retirada de un propietario con más antigüedad requiere una aprobación](/assets/captures/membres-accord-requis-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La aplicación muestra «Demande préparée : 1 accord sur N (le vôtre).» (*solicitud preparada:
1 aprobación de N, la suya*) y, a continuación, cómo se envía:

- «Elle est envoyée aux autres propriétaires par le serveur.» (*se envía a los demás
  propietarios a través del servidor*);
- o, si el servidor no está accesible, «elle partira à la prochaine synchronisation» (*se
  enviará en la próxima sincronización*);
- o, en caso de fallo, una invitación a transmitirla por copia (botón **Copier la demande**,
  *Copiar la solicitud*).

![Solicitud preparada y enviada a los demás propietarios a través del servidor](/assets/captures/demande-preparee-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Solicitud preparada y enviada a los demás propietarios a través del servidor](/assets/captures/demande-preparee-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

El servidor no avisa al miembro afectado.

## Examinar y firmar una solicitud recibida { #examiner-et-signer-une-demande-recue }

Las solicitudes llegan con la sincronización, en **Serveur › Accords entre propriétaires ›
Demandes à examiner** (*Servidor › Aprobaciones entre propietarios › Solicitudes por
examinar*). Cada una indica el casillero, la acción, «Demandée par …» (*solicitada por…*) con
la huella del solicitante, y el «Membre visé» (*miembro afectado*).

![Solicitudes por examinar en la vista Serveur](/assets/captures/demandes-a-examiner-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Solicitudes por examinar en la vista Serveur](/assets/captures/demandes-a-examiner-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

1. **Verifique de viva voz** con el solicitante que la solicitud procede realmente de él:
   llámelo o reúnase con él.
2. Haga clic en **Examiner et signer** (*Examinar y firmar*), relea la acción y confirme. La
   aplicación indica «Accord signé et renvoyé à … par le serveur.» (*aprobación firmada y
   devuelta a … a través del servidor*).
3. Para rechazarla, haga clic en **Refuser** (*Rechazar*): el servidor avisa al solicitante de
   su rechazo.

![Examen de una solicitud antes de firmarla](/assets/captures/examiner-une-demande-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Examen de una solicitud antes de firmarla](/assets/captures/examiner-une-demande-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Su aprobación se firma con la clave de su equipo y solo vale para esa solicitud. Si usted es el
miembro afectado, o si ya no es propietario del casillero, la solicitud se muestra sin botón de
firma.

## Seguir y aplicar su solicitud { #suivre-et-appliquer-votre-demande }

**Serveur › Accords entre propriétaires › Vos demandes** (*Sus solicitudes*) lista sus
solicitudes en curso:

- «Il manque N accord(s)» (*faltan N aprobaciones*) mientras no se alcance el quórum y, después,
  «Quorum atteint» (*quórum alcanzado*);
- «Refusée par …» (*rechazada por…*) si un propietario la ha rechazado;
- el estado del envío («Envoyée …», *enviada…*; «Pas encore envoyée par le serveur», *aún no
  enviada por el servidor*; «En attente d'envoi : le serveur n'est pas joignable», *pendiente de
  envío: el servidor no está accesible*);
- los botones **Copier la demande**, **Envoyer** (*Enviar*) o **Renvoyer** (*Reenviar*),
  **Appliquer** (*Aplicar*) y **Abandonner** (*Abandonar*).

Cuando se alcanza el quórum:

1. Haga clic en **Appliquer** y confirme. La operación se firma en su equipo con las
   aprobaciones obtenidas y se envía al servidor de inmediato.
2. La aplicación indica «Demande appliquée avec les accords des propriétaires.» (*solicitud
   aplicada con las aprobaciones de los propietarios*).

![Vos demandes: quórum alcanzado, la solicitud puede aplicarse](/assets/captures/accords-quorum-atteint-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Vos demandes: quórum alcanzado, la solicitud puede aplicarse](/assets/captures/accords-quorum-atteint-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

**Abandonner** descarta la solicitud y las aprobaciones ya obtenidas. Una solicitud no caduca;
el servidor conserva el correo de las aprobaciones 30 días como máximo.

## Intercambiar por copia, sin pasar por el servidor { #echanger-par-copie-sans-passer-par-le-serveur }

Las solicitudes y las aprobaciones también son textos que puede transmitir por otro medio
(mensajería, memoria USB). Despliegue **Échanger par copie, sans passer par le serveur**
(*Intercambiar por copia, sin pasar por el servidor*):

| Paso | Quién | Dónde |
| --- | --- | --- |
| Copiar la solicitud | Solicitante | **Copier la demande**: un texto que empieza por `hirzla-demande:` |
| Firmar | Otro propietario | **Signer une demande reçue…** (*Firmar una solicitud recibida…*) › pegar la **Demande reçue** (*Solicitud recibida*) › **Examiner** (*Examinar*) (casillero, acción, solicitante, miembro afectado) › **Signer** (*Firmar*) › **Copier l'accord** (*Copiar la aprobación*) |
| Devolver la aprobación | Otro propietario | Un texto que empieza por `hirzla-accord:`, devuelto al solicitante |
| Añadir la aprobación | Solicitante | Pegar en **Ajouter un accord reçu** (*Añadir una aprobación recibida*) › **Ajouter l'accord** (*Añadir la aprobación*) y, después, **Appliquer** |

![Diálogo Signer une demande d'accord, tras el examen](/assets/captures/signer-une-demande-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Diálogo Signer une demande d'accord, tras el examen](/assets/captures/signer-une-demande-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Aprobación firmada, para devolver al solicitante](/assets/captures/accord-signe-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Aprobación firmada, para devolver al solicitante](/assets/captures/accord-signe-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Se rechaza una aprobación alterada, firmada por alguien que no es propietario, ya contabilizada
o destinada a otra solicitud: «Accord refusé : …» (*aprobación rechazada: …*).

## Por línea de comandos { #en-ligne-de-commande }

```sh
hirzla accord preparer Atelier retrait MEMBRE      # o: role MEMBRE ROLE, quorum 3
hirzla accord envoyer ID
hirzla accord recues                               # solicitudes por examinar
hirzla accord repondre ID accepter                 # o refuser
hirzla accord liste Atelier
hirzla accord appliquer ID
hirzla accord voir 'hirzla-demande:…'              # por copia
hirzla accord signer 'hirzla-demande:…'
hirzla accord ajouter 'hirzla-accord:…'
hirzla accord annuler ID
```

`accord signer` firma sin pedir confirmación: examine antes con `accord voir`. Consulte
[Servidor, dispositivos, aprobaciones](../cli/serveur.md).

!!! info "Próxima versión"
    Disponible en la rama de desarrollo, todavía no en una versión publicada (2.2.0).

En la rama de desarrollo, una política de la organización también se somete a la aprobación de
los propietarios. Consulte [Tipos de cuenta y política de la organización](organisation.md).
