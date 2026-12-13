---
title: Sello, depositarios y desellado
description: "Cómo protege el sello con quórum la clave raíz de hirzlad, servidor autoalojado de Hirzla: depositarios, custodia de los fragmentos, desellado."
---

# Sello, depositarios y desellado

Esta página explica el sello de `hirzlad` y el procedimiento de desellado que siguen los
depositarios en cada arranque del servidor.

El **sello** protege la clave raíz del servidor. Esta clave se reparte mediante el esquema de
Shamir entre `N` **depositarios**: `T` fragmentos de entre `N` bastan para reconstruirla. Cada fragmento
está firmado, y el servidor verifica la firma con una clave fijada en la inicialización. El sello
existe desde la versión 1.0.0.

## Lo que el sello protege y lo que no { #ce-que-le-sceau-protege-et-ce-quil-ne-protege-pas }

| La clave raíz del servidor abre | No abre |
| --- | --- |
| La clave de almacenamiento, que sella por segunda vez cada registro de `records.log` | Los secretos de los miembros: están cifrados de extremo a extremo con claves de casillero que el servidor nunca posee |
| La clave de firma del servidor (cabezas del registro de transparencia, puntos de control del registro de auditoría) | Las claves de los miembros y de sus dispositivos |

Sin quórum, una copia del directorio de datos solo muestra la cabecera `hirzlad.seal` y el
registro de auditoría, ambos en claro, y registros sellados.

## Elegir los depositarios y el umbral { #choisir-les-depositaires-et-le-seuil }

- El umbral `T` vale como mínimo 2; el número de fragmentos `N` va de `T` a 255.
- Elija un `N` mayor que `T` para tolerar la ausencia o la pérdida de depositarios: con 3 de 5,
  pueden faltar dos fragmentos.
- Elija personas localizables con rapidez: hacen falta `T` de ellas en **cada** reinicio,
  incluso tras una avería o una actualización.
- Un depositario no tiene por qué ser administrador, pero debe poder entregar su fragmento a través
  del puerto de administración, lo que requiere un certificado de administrador (véase más
  abajo).

El umbral y el número de fragmentos se fijan en la inicialización. Ningún comando permite rehacer los
fragmentos de un servidor existente.

!!! warning "Limitación"
    Un fragmento perdido no puede sustituirse, y un fragmento comprometido no puede revocarse. Si
    quedan disponibles menos de `T` fragmentos, el servidor ya no puede desellarse: hay que instalar
    uno nuevo, y cada miembro tendrá que unirse a él.

## Custodiar los fragmentos { #garder-les-parts }

- Un archivo `share-N.bin` es un fragmento **en claro**, sin contraseña. Guárdelo sin conexión,
  bajo la responsabilidad de su depositario (caja fuerte física, soporte cifrado).
- No reúna nunca `T` fragmentos en el mismo lugar fuera de un desellado.
- No almacene los fragmentos junto con las copias de seguridad del directorio de datos.
- Tras la inicialización, borre del servidor la carpeta `--shares-out`.

## Desellar el servidor { #desceller-le-serveur }

`hirzlad serve` siempre arranca **sellado**. Mientras lo está:

- el puerto de dispositivos responde «no disponible» a cualquier solicitud;
- el puerto de administración solo acepta de forma útil `etat`, `desceller` y `arreter`.

Cada depositario entrega su fragmento desde un equipo que posee un certificado de administrador
emitido por la autoridad `--admin-client-ca`. Prepare las opciones comunes una sola vez:

```sh
ADM="--serveur 10.0.0.10:7444 --nom hirzlad-admin.exemple.fr --ac ac-admin.pem \
     --certificat administrateur.pem --cle administrateur.key"
```

- `--serveur`: dirección IP y puerto de administración, nunca un nombre.
- `--nom`: nombre inscrito en el certificado del puerto de administración (nunca se resuelve).
- `--ac`: autoridad que emitió el certificado del puerto de administración.

1. Compruebe el estado:

    ```sh
    hirzlad admin etat $ADM
    ```

    ```text
    État : scellé
    Parts reçues : 0
    Serveur : c5ef0db49dc1d6c92d0c09314c1c3577
    Empreinte de la clé du serveur : 82d19af0…8410e9c
    ```

    La huella mostrada es el SHA-384 completo en hexadecimal (`server_key_fingerprint` en la
    inicialización). Compárela con la que anotó.

2. Cada depositario entrega su fragmento:

    ```sh
    hirzlad admin desceller $ADM --part share-2.bin
    ```

    ```text
    Part acceptée.
    État : scellé
    Parts reçues : 1 sur 3
    ```

    El umbral se muestra tras el primer fragmento aceptado.

3. Con el fragmento número `T`, el servidor se desella:

    ```text
    Part acceptée.
    État : descellé
    Parts reçues : 0
    ```

    Entonces vuelve a cargar todo su estado en memoria, abre el registro de auditoría (lo crea en
    el primer desellado), inscribe en él las conexiones de administración recibidas mientras
    estaba sellado y empieza a atender a los equipos. El tiempo de carga depende del volumen
    almacenado.

4. El depositario borra su fragmento del equipo de administración si no estaba en un soporte
   extraíble.

### Rechazos posibles { #refus-possibles }

| Mensaje | Causa |
| --- | --- |
| `part refusée : elle n'appartient pas à ce serveur, est altérée ou a déjà été remise.` | Fragmento de otro servidor, archivo modificado o fragmento ya recibido desde el arranque. |
| `le serveur n'a pas pu se desceller (stockage indisponible).` | Quórum alcanzado, pero no se pudo abrir el directorio de datos. Los fragmentos recibidos se olvidan: hay que volver a entregarlos. |
| `connexion impossible : serveur injoignable, certificat du serveur non reconnu ou certificat d'administrateur refusé.` | Dirección, `--nom`, `--ac` o certificado de cliente incorrectos, o filtrado de red. |
| `le serveur est scellé ou indisponible : descellez-le d'abord.` | Comando que requiere un servidor desellado (`creer-compte`, `point-de-controle`…). |

Un fragmento entregado durante un arranque solo cuenta para ese arranque. Tras una parada, el
recuento vuelve a cero.

## Conexiones de administración mientras está sellado { #connexions-dadministration-pendant-le-scellement }

El registro de auditoría solo se abre al desellar. Las conexiones al puerto de administración
recibidas antes (correctas y fallidas) se guardan en cola, como máximo 256 fallos y 256 éxitos, y
se inscriben al desellar. Por encima de ese número, el registro recibe el evento
`admin_events_dropped` con el número de eventos perdidos (versión 2.2.0). Anótelo: es señal de
intentos repetidos sobre el puerto de administración.

## Detener el servidor { #arreter-le-serveur }

| Medio | Efecto |
| --- | --- |
| `hirzlad admin arreter $ADM` | Parada ordenada: cesan las escuchas, las conexiones terminan su solicitud y el proceso sale. También funciona con el servidor sellado. |
| `SIGTERM` o `SIGINT` (`systemctl stop`, ++ctrl+c++) | Parada inmediata. Cada escritura confirmada ya está en disco; un registro incompleto se corta en el siguiente arranque. |

No se inscribe ningún evento de parada en el registro de auditoría; el siguiente arranque
inscribe `log_resumed`. En ambos casos, el servidor vuelve a arrancar sellado.

!!! warning "Aún no disponible"
    Especificado (ADR 0028) pero aún no programado: sello mediante módulo de hardware (HSM
    PKCS#11) o mediante TPM. Solo existe el sello con quórum; `init` siempre lo elige.

## Véase también { #voir-aussi }

- [Instalar e inicializar `hirzlad`](installer.md)
- [Referencia de `hirzlad admin`](reference.md)
- [ADR 0028, servidor `hirzlad`](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0028-serveur-hirzlad.md) (en francés)
