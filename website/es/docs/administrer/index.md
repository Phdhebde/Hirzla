---
title: Administrar hirzlad, visión general
description: Qué hace y qué no hace hirzlad, el servidor autoalojado y ciego del gestor de contraseñas Hirzla, y los requisitos de Linux para instalarlo.
---

# Administrar `hirzlad`: visión general

`hirzlad` es el servidor del modo Servidor de Hirzla, un gestor de contraseñas poscuántico
autoalojado. Retransmite y ordena operaciones que los equipos ya han cifrado, mantiene el registro
de claves públicas y un registro de auditoría firmado. Es **ciego**: no recibe, no almacena ni
registra ningún secreto en claro ni ninguna clave capaz de descifrarlo.

Esta sección está dirigida al administrador del servidor. Describe la versión publicada 2.4.0;
lo que solo existe en la rama de desarrollo se indica expresamente.

## Lo que hace `hirzlad` { #ce-que-fait-hirzlad }

| Función | Detalle |
| --- | --- |
| Sincronización | Recibe, ordena y redistribuye las operaciones cifradas y firmadas de los casilleros compartidos. El casillero personal de cada equipo nunca se sincroniza. |
| Directorio y registro de transparencia | Mantiene las claves públicas de los miembros y de sus dispositivos en un registro de solo adición, cuya cabeza firmada verifican los equipos cada vez. |
| Correo entre equipos | Transporta las solicitudes de aprobación entre propietarios y los paquetes de registro de un nuevo dispositivo, sellados de extremo a extremo. |
| Registro de auditoría | Escribe un registro encadenado y firmado de las conexiones, de las operaciones aceptadas y de los actos de administración ([Registro de auditoría](audit.md)). |
| Sello con quórum | Protege su propia clave raíz mediante un reparto entre depositarios; siempre arranca sellado ([Sello](sceau.md)). |
| Límites y cuotas | Limita las conexiones, el tamaño de las tramas y el volumen almacenado por casillero ([Límites](limites.md)). |

## Lo que `hirzlad` no hace { #ce-que-hirzlad-ne-fait-pas }

| Lo que no hace | Consecuencia para usted |
| --- | --- |
| Leer un secreto | Ninguna clave de casillero le llega. Un servidor totalmente comprometido no desella nada. |
| Abrir una conexión saliente | Sin telemetría, sin verificación en línea, sin resolución de nombres. Funciona en red aislada. |
| Leer un archivo de configuración | Todo pasa por las opciones de la línea de comandos. No lee ninguna variable de entorno. |
| Elegir un puerto por defecto | `--listen` y `--admin-listen` son obligatorios. |
| Generar certificados TLS | Usted proporciona los certificados y las autoridades en formato PEM ([Instalar](installer.md)). |
| Crear su usuario del sistema o una unidad systemd | No se entrega ningún script ni ninguna unidad. La página [Instalar](installer.md) ofrece un ejemplo. |
| Desactivar o eliminar una cuenta | Ningún comando lo permite ([Cuentas](comptes.md)). |
| Exportar el registro a un SIEM de forma continua | La exportación se hace sin conexión con `hirzla-audit-verify` ([Registro de auditoría](audit.md)). |
| Replicarse | Un solo nodo, sin alta disponibilidad ([Límites](limites.md)). |
| Actualizarse | Usted mismo sustituye el binario ([Actualización](mise-a-jour.md)). |

## Esquema de despliegue { #schema-de-deploiement }

`hirzlad` escucha en dos puertos TCP distintos, ambos en TLS 1.3 con un intercambio de claves
híbrido (`SecP384r1MLKEM1024`, clásico y poscuántico):

| Quién se conecta | Puerto | Opción | Autenticación |
| --- | --- | --- | --- |
| Equipos de los miembros (aplicación, línea de comandos, extensión a través del núcleo) | Puerto de dispositivos | `--listen IP:PORT` | Certificado de servidor emitido por la autoridad de su sitio; después, cada dispositivo demuestra su clave |
| Administradores y depositarios (`hirzlad admin`) | Puerto de administración | `--admin-listen IP:PORT` | Certificado de servidor, más un **certificado de cliente** obligatorio emitido por `--admin-client-ca` |

```text
 Equipos de los miembros                    Equipo de administración
 (Windows, macOS, Linux)                    (hirzlad admin)
        |                                          |
        | TLS 1.3 híbrido                          | TLS 1.3 híbrido
        |                                          | + certificado de cliente
        v                                          v
 +--------------------------------------------------------------+
 |  puerto de dispositivos        puerto de administración      |
 |  --listen 192.0.2.10:7443      --admin-listen 10.0.0.10:7444 |
 |                                                              |
 |                          hirzlad                             |
 |                                                              |
 |  directorio de datos (--data):                               |
 |  hirzlad.seal, records.log, audit/server.log, hirzlad.lock   |
 +--------------------------------------------------------------+
                  ninguna conexión saliente
```

Las direcciones de este esquema son ejemplos. El equipo usa el puerto 7443 cuando el enlace
`hirzla://HÔTE` no indica ninguno; elegir 7443 para `--listen` evita, por tanto, tener que
escribirlo en el enlace de invitación.

## Requisitos { #prerequis }

| Elemento | Requisito |
| --- | --- |
| Sistema | Linux x86-64 con la biblioteca C glibc. El binario se compila en Ubuntu 22.04 y se enlaza dinámicamente con la glibc: utilice una distribución al menos igual de reciente. La versión mínima exacta no está documentada. |
| Archivo | `hirzlad-<version>-linux-x86_64.tar.gz`, desde la [página de versiones](https://github.com/Phdhebde/Hirzla/releases/latest), [verificado](../securite/verifier.md). |
| Memoria RAM | Dimensiónela según el volumen almacenado: al desellar, `hirzlad` vuelve a cargar todo su estado en memoria, incluidos los fragmentos de archivos adjuntos. La cuota es de 4 GiB de operaciones y 1 GiB de fragmentos por casillero ([Límites](limites.md)). |
| Disco | El volumen de los datos, más otro tanto para la reescritura periódica del registro (`records.log.tmp` y después renombrado): calcule aproximadamente el doble del tamaño de `records.log`. |
| Red | Una dirección IP accesible para los equipos y otra (o una interfaz dedicada) para la administración. Las opciones de escucha solo aceptan **direcciones IP literales**. |
| Certificados | Una autoridad de certificación para el puerto de dispositivos y otra para la administración, en formato PEM ([Instalar](installer.md)). |
| Depositarios | Varias personas de confianza que custodien los fragmentos del sello ([Sello](sceau.md)). |
| Acceso saliente | Ninguno. |

!!! warning "Limitación"
    El servidor no tiene supervisión dedicada: ni métricas, ni sonda de estado, ni registro de
    explotación. Sus únicas salidas son dos líneas en la salida de error al arrancar,
    `hirzlad admin etat` y el registro de auditoría.

## Páginas de esta sección { #pages-de-cette-partie }

1. [Instalar e inicializar `hirzlad`](installer.md)
2. [Sello, depositarios y desellado](sceau.md)
3. [Cuentas e invitaciones](comptes.md)
4. [Registro de auditoría y SIEM](audit.md)
5. [Copia de seguridad y restauración](sauvegarde.md)
6. [Actualizar `hirzlad`](mise-a-jour.md)
7. [Límites, cuotas y retención](limites.md)
8. [Referencia de comandos](reference.md)

Para el funcionamiento del lado de los miembros, consulte [Unirse a un servidor](../equipe/index.md) y
[Servidor ciego y transparencia de claves](../securite/serveur-aveugle.md).
