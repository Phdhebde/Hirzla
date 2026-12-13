---
title: Alertas del modo Servidor
description: "Alertas de Hirzla en modo Servidor: cuarentena, escrituras congeladas, registro de claves sospechoso, acceso perdido, servidor inaccesible y qué hacer."
---

# Alertas del modo Servidor

En modo Servidor, cada equipo verifica lo que le transmite el servidor: firmas, derechos,
registro de transparencia de claves. Cuando algo no cuadra, Hirzla no lo aplica en silencio:
pone una modificación en cuarentena, congela las escrituras de un casillero o suspende la
compartición, y se lo indica. Esta página explica cada alerta y lo que debe hacer. Estas
protecciones existen desde la versión 1.0.0 (ADR 0045, 0059, en francés).

Las alertas se muestran en un banner en la parte superior de la aplicación (botón **Voir le
détail**, *Ver el detalle*), en el indicador de estado de la barra superior y en la vista
**Serveur** (*Servidor*).

## Vista general { #vue-densemble }

| Alerta | Qué ocurre | Qué hace usted |
| --- | --- | --- |
| Modificación en cuarentena | Una modificación sospechosa espera la decisión de un propietario | Propietario: aceptarla o rechazarla (si no, rechazo automático a los 7 días) |
| «Écritures gelées» (*escrituras congeladas*) | Una retirada anunciada no se ha recibido desde hace más de una hora | Sincronizar; si la congelación persiste, avisar al responsable de seguridad |
| «Registre suspect : partage suspendu» (*registro sospechoso: compartición suspendida*) | El registro de claves es incoherente | Avisar al responsable de seguridad |
| «Accès perdu» (*acceso perdido*) | El servidor ya no le sirve un casillero | Pedir acceso a su propietario |
| «Serveur injoignable» (*servidor inaccesible*) | No hay conexión segura con el servidor | Comprobar la red; trabajar sin conexión mientras tanto |
| «Empreinte à confirmer» (*huella por confirmar*) | La huella del servidor aún no está confirmada | Compararla con el administrador ([Unirse a un servidor](index.md)) |
| Alertas del registro (clave usurpada, dispositivo desconocido, nombre visible desconocido…) | Una inscripción a su nombre no procede de usted | Véase más abajo |

## Cuarentena { #quarantaine }

Una modificación pasa a cuarentena cuando se escribió **mientras su autor estaba retirado**
(por ejemplo, desde un dispositivo que aún no había recibido su retirada), o cuando pertenece a
una **rama divergente** de la historia del casillero. No se aplica ni se muestra a los miembros
que no son propietarios.

1. En **Serveur › Casiers partagés** (*Servidor › Casilleros compartidos*), haga clic en
   **Quarantaine** (*Cuarentena*) en la línea del casillero.
2. El cuadro **Quarantaine de « … »** (*Cuarentena de «…»*) lista cada modificación:
   **Modification** (*Modificación*), **Auteur** (*Autor*), **Cause** (*Causa*) («Écrite
   pendant le retrait de son auteur», *escrita mientras su autor estaba retirado*, o «Branche
   divergente», *rama divergente*) y fecha de **Rejet automatique** (*Rechazo automático*).
3. Marque las modificaciones y haga clic en **Accepter** (*Aceptar*) o **Rejeter**
   (*Rechazar*). La decisión se firma en su equipo y se envía al servidor.
4. Si el autor ya no debería escribir, haga clic en **Retirer ce membre du casier** (*Retirar a
   este miembro del casillero*): todos sus dispositivos se retiran del casillero, cuya clave
   rota. Para retirar solo el dispositivo en cuestión, pídale que lo revoque (consulte
   [Sus dispositivos](appareils.md)).

![Cuadro Quarantaine de un casillero: modificación, autor, causa y fecha de rechazo automático](/assets/captures/quarantaine-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Cuadro Quarantaine de un casillero: modificación, autor, causa y fecha de rechazo automático](/assets/captures/quarantaine-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

- Solo un **propietario** del casillero acepta o rechaza; los demás ven «Seul un propriétaire
  du casier peut accepter ou rejeter ces modifications.» (*solo un propietario del casillero
  puede aceptar o rechazar estas modificaciones*).
- Solo se pueden aceptar las modificaciones de datos. Una operación de control (rol, miembro)
  puesta en cuarentena no se acepta: se rehace.
- Sin decisión, la modificación se **rechaza automáticamente a los 7 días**, a cargo del primer
  equipo de un propietario que sincronice tras el vencimiento. Este plazo no se puede ajustar
  en ningún cliente.

Por línea de comandos: `hirzla quarantaine CASIER` y, después,
`hirzla quarantaine CASIER accepter OP…` o `rejeter OP…`.

## Escrituras congeladas { #ecritures-gelees }

El registro de claves anuncia la retirada de un miembro de un casillero, pero el servidor no le
ha transmitido la operación correspondiente desde hace **más de una hora**. Para no escribir
secretos que un miembro retirado aún podría leer, el equipo **congela las escrituras** de ese
casillero: el estado del casillero pasa a «Écritures gelées» (*escrituras congeladas*) y el
banner muestra «Écritures gelées dans un casier partagé.» (*escrituras congeladas en un
casillero compartido*).

- La lectura y la sincronización continúan; se rechazan las escrituras y la administración del
  casillero.
- La congelación se levanta sola en cuanto llega la operación.
- Haga clic en **Synchroniser** (*Sincronizar*). Si la congelación persiste, avise a su
  responsable de seguridad: quizá el servidor esté reteniendo la operación.

![Casillero compartido con las escrituras congeladas, con el banner de alerta](/assets/captures/casier-gele-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Casillero compartido con las escrituras congeladas, con el banner de alerta](/assets/captures/casier-gele-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Registro sospechoso { #registre-suspect }

La tarjeta **Registre de transparence des clés** (*Registro de transparencia de claves*) muestra
«Registre suspect : partage suspendu» cuando el servidor presenta un registro incoherente: raíz
recalculada distinta de la firmada, registro más corto que un registro ya verificado (copia de
seguridad antigua o historia reescrita), entrada que infringe las reglas, cabeza distinta de la
vista por otro equipo o prueba contradictoria.

- Sus casilleros siguen siendo legibles y modificables.
- El núcleo rechaza cualquier nueva concesión de rol y cualquier nuevo casillero compartido.
- El estado no vuelve a ser normal por sí solo. Avise a su responsable de seguridad.

## Alertas del registro de claves { #alertes-du-registre-des-cles }

La tarjeta **Registre de transparence des clés** también lista estas alertas:

| Alerta | Significado | Qué hacer |
| --- | --- | --- |
| «Clé de membre usurpée» (*clave de miembro usurpada*) | Una clave que no es la suya está inscrita a su nombre | Avisar al responsable de seguridad |
| «Appareil inconnu inscrit à votre nom» (*dispositivo desconocido inscrito a su nombre*) | Un dispositivo que usted no ha registrado figura a su nombre | Botón **Révoquer cet appareil** (*Revocar este dispositivo*) si no lo reconoce y, después, avisar al responsable de seguridad |
| «Révocation inconnue» (*revocación desconocida*) | Una revocación que usted no ha hecho está inscrita a su nombre | Comprobar sus dispositivos, avisar al responsable de seguridad |
| «Nom affiché inconnu inscrit à votre nom» (*nombre visible desconocido inscrito a su nombre*) | Un nombre visible que usted no ha elegido está inscrito a su nombre | Comprobar su nombre en **Serveur › Votre identité** (*Servidor › Su identidad*), avisar al responsable de seguridad |
| «Retrait annoncé, non reçu» (*retirada anunciada, no recibida*) | Véase «Écritures gelées» más arriba | Sincronizar |
| «Retrait non inscrit au registre» (*retirada no inscrita en el registro*) | Una retirada que usted publicó no está inscrita en el registro desde hace más de una hora | Sincronizar; si persiste, avisar al administrador |
| «Poste non inscrit au registre» (*equipo no inscrito en el registro*) | El certificado de este equipo no está inscrito en el registro desde hace más de una hora | Sincronizar; si persiste, avisar al administrador |
| «Opérations retenues» (*operaciones retenidas*) | Hay operaciones que esperan desde hace más de una hora una dependencia que el servidor no transmite | Sincronizar; si persiste, avisar al administrador |

Para revocar un dispositivo desconocido, consulte también [Sus dispositivos](appareils.md).

## Acceso perdido { #acces-perdu }

«Accès perdu : le serveur ne vous sert plus ce casier. Demandez l'accès à son propriétaire.»
(*acceso perdido: el servidor ya no le sirve este casillero; pida acceso a su propietario*).
Ha sido retirado del casillero, o el servidor ya no se lo transmite. Pida a un propietario del
casillero que vuelva a añadirle.

## Servidor inaccesible { #serveur-injoignable }

«Serveur injoignable, ou connexion sécurisée impossible. Vérifiez l'adresse et le réseau, puis
réessayez. Vos secrets restent disponibles sur ce poste.» (*servidor inaccesible, o conexión
segura imposible; compruebe la dirección y la red y vuelva a intentarlo; sus secretos siguen
disponibles en este equipo*)

No se pierde nada: sus casilleros siguen siendo legibles y modificables, y las modificaciones
se envían en la siguiente sincronización. Si la conexión falla en una red que funciona, avise
al administrador del servidor.

## El servidor rechaza este equipo { #le-serveur-refuse-ce-poste }

«Le serveur refuse ce poste. Si votre compte n'existe pas encore, transmettez votre identité à
son administrateur, puis synchronisez. Si ce poste a été révoqué depuis un autre de vos
appareils, c'est définitif : il ne recevra plus rien.» (*el servidor rechaza este equipo; si su
cuenta aún no existe, transmita su identidad a su administrador y sincronice; si este equipo ha
sido revocado desde otro de sus dispositivos, es definitivo: ya no recibirá nada*)

El servidor no indica a propósito cuál de las dos causas se aplica. Si acaba de solicitar su
cuenta, espere a que se cree; si el dispositivo ha sido revocado, vuelva a añadirlo a su cuenta
(consulte [Sus dispositivos](appareils.md)).

## Otros estados de la sincronización { #autres-etats-de-la-synchronisation }

El indicador de la barra superior también puede mostrar «Refusé par le serveur» (*rechazado por
el servidor*) o «Synchronisation impossible» (*sincronización imposible*); el detalle aparece
en la tarjeta **Connexion** (*Conexión*) de la vista Serveur. Una cuota superada aparece en ella
como «Quota du serveur dépassé. Prévenez son administrateur.» (*cuota del servidor superada;
avise a su administrador*).
