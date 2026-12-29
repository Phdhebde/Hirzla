---
title: Gestionar sus secretos
description: "Crear, copiar, mostrar, ordenar y encontrar sus contraseñas en Hirzla: tipos de secretos, búsqueda, acciones Ctrl+K, historial y papelera."
---

# Gestionar sus secretos

Un secreto es una entrada de la bóveda: contraseña, nota, código TOTP, conexión, clave SSH, llave
de acceso, perfil. Permanece **sellado** (cifrado) mientras usted no lo revele ni lo copie, y cada
modificación conserva la versión anterior. Esta página describe la aplicación de escritorio en la
versión 2.6.1.

![Casillero personal: barra lateral, carpetas y secretos en el centro, ficha de una contraseña a la derecha](/assets/captures/liste-et-fiche-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Casillero personal: barra lateral, carpetas y secretos en el centro, ficha de una contraseña a la derecha](/assets/captures/liste-et-fiche-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Los tipos de secretos { #les-types-de-secrets }

| Tipo | Qué contiene | Crear en la aplicación | Modificar |
| --- | --- | --- | --- |
| Contraseña | Usuario, contraseña, TOTP opcional, direcciones web, notas | Sí | Sí |
| Nota | Un texto sellado | Sí | Sí |
| Código TOTP | Solo un código de doble autenticación. Consulte [Códigos TOTP](totp.md) | Sí | Sí |
| Conexión SSH, Conexión RDP | Host, puerto, usuario, contraseña, host de salto. Consulte [SSH y RDP](connexions.md) | Sí | Sí |
| Clave SSH | Una clave privada OpenSSH, su clave pública y su frase de contraseña | Sí, desde un archivo | No |
| Llave de acceso | Una passkey creada por la extensión. Consulte [Llaves de acceso](cles-d-acces.md) | No, solo mediante la extensión | No |

Cualquier secreto puede marcarse como **favorito** desde su ficha. Las **etiquetas** se escriben
en el formulario de creación o de modificación.

## Crear un secreto { #creer-un-secret }

Haga clic en **Añadir**, arriba a la derecha, y elija:

| Opción | Qué crea |
| --- | --- |
| Contraseña (++ctrl+n++) | Una contraseña. También es el camino hacia una nota o un código TOTP solo. |
| Conexión SSH, SFTP o RDP | Una conexión. Consulte [SSH y RDP](connexions.md). |
| Clave SSH | Una clave SSH, desde su archivo. |
| Perfil | Los datos de una persona. Consulte [Perfiles](#profils). |
| Casillero compartido | Un casillero compartido, si la bóveda está conectada a un servidor. Consulte [Casilleros y carpetas](casiers-et-dossiers.md). |
| Importar (++alt+i++) | Los secretos de un archivo. Consulte [Importar](importer.md). |

![Menú Añadir abierto: contraseña, conexión, clave SSH, perfil, importar](/assets/captures/ajouter-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Menú Añadir abierto: contraseña, conexión, clave SSH, perfil, importar](/assets/captures/ajouter-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

Para una contraseña basta lo esencial: título, usuario, contraseña y direcciones web. Hirzla
propone una contraseña ya generada («Generada para usted. Escriba la suya para sustituirla.»). El
enlace **Añadir una nota, una clave SSH, una conexión…** muestra la elección del tipo y los demás
campos. Termine con **Guardar**.

![Formulario Nuevo secreto: título, usuario, contraseña generada y direcciones web](/assets/captures/nouveau-secret-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Formulario Nuevo secreto: título, usuario, contraseña generada y direcciones web](/assets/captures/nouveau-secret-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

Los campos de una **contraseña**:

| Campo | Función |
| --- | --- |
| Título | Obligatorio. Es el nombre que se muestra en la lista. Una dirección web pegada aquí rellena también las direcciones. |
| Casillero | Solo aparece si puede escribir en varios casilleros. |
| Usuario | El nombre de usuario o la dirección de correo electrónico de la cuenta. |
| Contraseña | **Mostrar** muestra lo escrito; **Generar** abre el generador debajo del campo. |
| Direcciones web (una por línea) | Los sitios donde la extensión ofrecerá este usuario. |
| Autenticación en dos pasos (TOTP) | La dirección `otpauth://totp/…` o la clave base32 que da el sitio. |
| Etiquetas (separadas por comas) | Palabras para clasificar y encontrar el secreto. |
| Notas | Texto libre, sellado como la contraseña. |
| Favorito | Añade el secreto a los favoritos. |

**Generar** propone un valor generado según un perfil («Predeterminado», «Larga duración, 256
bits»…) con su entropía: **Otro valor** genera uno nuevo y **Usar** lo coloca en el campo. Consulte
[Generador](generateur.md).

### Varios usuarios para una misma cuenta { #plusieurs-identifiants }

A veces un sitio acepta una dirección de correo, un teléfono o un número de cliente con la misma
contraseña. Debajo de **Usuario**, haga clic en **Añadir un usuario**: cada uno puede llevar una
etiqueta y la flecha **Usar como principal** lo intercambia con el primero. Un secreto guarda ocho
además del
principal.

La ficha los muestra todos con su botón **Copiar** y la búsqueda los encuentra.

!!! warning "Actualice antes todos sus dispositivos"
    Un dispositivo con una versión anterior de Hirzla deja de ver los cambios de un secreto con
    varios usuarios, contraseña incluida, hasta que se actualice. Una versión anterior tampoco puede
    abrir el archivo de la bóveda donde lo creó.

Un secreto creado mientras se muestra una carpeta se guarda en esa carpeta. Si no, va a la raíz
del casillero personal (o del casillero elegido).

### Perfiles { #profils }

Un perfil guarda los datos de una persona: nombre, apellidos, correo, teléfono, dirección y, si hace
falta, tratamiento, otros nombres, fecha de nacimiento, empresa y región. **Añadir › Perfil** crea
uno; todo es opcional salvo el título.

En la ficha, cada línea tiene su botón **Copiar**, y **Copiar la dirección postal** copia la calle,
el código postal y la ciudad de una vez. En Android, un perfil se muestra y se copia; se crea y se
modifica desde un ordenador. Hirzla todavía no rellena los formularios de registro con un perfil.

!!! warning "Actualice primero todos sus dispositivos"
    Una versión anterior de Hirzla no puede abrir el archivo de una caja fuerte en la que haya
    creado
    un perfil.

### Direcciones web { #adresses-web }

La extensión de navegador solo ofrece un usuario en una página `https` cuyo host sea
**exactamente** una de las direcciones del secreto: ni subdominio, ni dominio superior. Indique,
por tanto, cada host útil, uno por línea (por ejemplo, `https://compte.exemple.fr` y
`https://www.exemple.fr`). Las direcciones se añaden a los tipos Contraseña y Código TOTP.
Consulte [Rellenar y guardar en el navegador](navigateur.md).

### Etiquetas { #etiquettes }

Separe las etiquetas con comas: `banque, famille`. Se muestran en la ficha y la búsqueda las tiene
en cuenta. Las direcciones y las etiquetas se pueden modificar desde la versión 1.2.0.

## La ficha de un secreto { #la-fiche-dun-secret }

Elija un secreto en la lista: su ficha aparece a la derecha. Debajo del título, se puede hacer clic
en la ubicación del secreto; después vienen los botones:

- el botón principal copia lo que se viene a buscar: **Copiar la contraseña** para una contraseña,
  **Copiar el código TOTP**, **Copiar el contenido** para una nota, **Copiar la clave pública**
  para una clave SSH. Cuando una contraseña tiene también un código TOTP, el botón ofrece ese
  código justo después de copiar la contraseña;
- **Abrir el sitio** abre la primera dirección del secreto en el navegador del sistema;
- **Modificar**;
- **Más** abre el menú de las demás acciones: copiar otro campo, **Añadir a favoritos**,
  **Mover…**, **Historial de versiones**, **Escribir en una aplicación…** cuando el sistema lo
  permite (consulte [Escritura automática](saisie-automatique.md)), **Mover a la papelera**. Un
  clic derecho en el secreto de la lista abre el mismo menú.

![Menú Más de una ficha, con cada acción y su atajo](/assets/captures/menu-de-la-fiche-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Menú Más de una ficha, con cada acción y su atajo](/assets/captures/menu-de-la-fiche-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

### Mostrar un campo { #reveler-un-champ }

Un campo secreto muestra puntos y el estado «Sellado». Haga clic en **Mostrar**: el estado pasa a
«Desellado» y se muestra una cuenta atrás «Se ocultará en 15 s». El campo se oculta solo al final
del plazo, configurable en **Ajustes › General** (5, 10, 15 o 30 segundos). **Ocultar** lo vuelve a
ocultar de inmediato.

![Ficha de una contraseña desellada, con la cuenta atrás «Se ocultará en 15 s»](/assets/captures/secret-revele-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Ficha de una contraseña desellada, con la cuenta atrás «Se ocultará en 15 s»](/assets/captures/secret-revele-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

### Copiar, y el portapapeles { #copier-et-le-presse-papiers }

Cada línea de la ficha tiene su botón **Copiar**. Hacer doble clic en un secreto de la lista, o
pulsar ++enter++, hace lo mismo que el botón principal.

- El valor pasa del núcleo al portapapeles sin atravesar la página de la aplicación.
- Se marca para quedar fuera del historial del portapapeles y de su sincronización en la nube
  (Windows), o como contenido oculto (macOS).
- Se borra tras el plazo, **solo si** el portapapeles todavía lo contiene: lo que haya copiado
  entretanto no se toca. También se borra al bloquear la bóveda y al salir de Hirzla.

El plazo se ajusta en **Ajustes › Seguridad**: 10, 15, 20 o 30 segundos, 1, 2 o 5 minutos; 30
segundos de forma predeterminada.

## Modificar un secreto { #modifier-un-secret }

Haga clic en **Modificar**. El formulario «Modificar el secreto» recoge el
título, el usuario, las direcciones y las etiquetas. Los valores sellados (contraseña, TOTP,
notas) no se vuelven a mostrar:

- deje el campo vacío para conservar el valor actual;
- escriba un valor nuevo para sustituirlo;
- marque **Borrar la contraseña actual**, **Quitar el TOTP actual** o **Borrar las notas actuales**
  para eliminarlo.

La clave SSH y la llave de acceso no se pueden modificar: el botón **Modificar** no aparece.

## Encontrar un secreto { #retrouver-un-secret }

### Búsqueda { #recherche }

Escriba: esté donde esté en la lista, el texto va a la búsqueda, en la parte superior de la
ventana. ++ctrl+f++ también coloca allí el cursor. El núcleo busca en el título, el usuario, las
direcciones y las etiquetas, en toda la bóveda, incluidos los casilleros compartidos que puede
leer. No se busca en el contenido de las notas ni de las contraseñas.

También aparecen los casilleros y las carpetas cuyo nombre coincide, así como los secretos de las
demás bóvedas desbloqueadas. En la papelera, la búsqueda solo abarca la papelera. ++escape++ la
vacía.

![Búsqueda «routeur»: un solo secreto encontrado, con su ficha a la derecha](/assets/captures/recherche-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Búsqueda «routeur»: un solo secreto encontrado, con su ficha a la derecha](/assets/captures/recherche-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

### Lista y filtros { #liste-et-filtres }

**Todos los secretos** enumera los secretos activos de la bóveda. Un casillero muestra primero sus
carpetas y después los secretos guardados directamente en ese lugar. El menú «Todos los tipos»,
encima de la lista, deja un solo tipo.

++arrow-up++ y ++arrow-down++ recorren la lista, ++arrow-right++ entra en una carpeta,
++arrow-left++ sale de ella.

### Favoritos { #favoris }

**Añadir a favoritos**, en el menú **Más** (++ctrl+d++), marca el secreto con una estrella. Los
favoritos se reúnen en **Favoritos**, en la barra lateral.

### Todas las acciones: Ctrl+K { #toutes-les-actions-ctrlk }

++ctrl+k++ muestra todo lo que se puede hacer con el secreto o la carpeta elegidos, con los atajos,
y después las acciones generales. Escriba para filtrar y pulse ++enter++ para ejecutar. **Asignar
un atajo…** da un atajo propio a ese secreto o carpeta. Consulte [Atajos de
teclado](raccourcis.md).

## Mover un secreto { #deplacer-un-secret }

1. En el menú **Más**, elija **Mover…** (++ctrl+shift+m++).
2. Busque un casillero o una carpeta por su nombre, o elíjalo en la lista. **Nueva carpeta** crea
   una sin salir de la ventana.
3. Compruebe el destino mostrado y haga clic en **Mover**.

Si el destino cambia quién puede leer el secreto, la ventana nombra a las personas que ganan o
pierden el acceso, y el botón pasa a ser **Compartir y mover** cuando otras personas obtienen
acceso. Un secreto con un archivo adjunto no cambia de casillero. Consulte [Casilleros y
carpetas](casiers-et-dossiers.md).

![Ventana Mover: búsqueda «infra», carpeta encontrada y destino mostrado](/assets/captures/deplacer-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Ventana Mover: búsqueda «infra», carpeta encontrada y destino mostrado](/assets/captures/deplacer-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

Para actuar sobre varios secretos, abra un casillero y haga clic en **Seleccionar**, márquelos y
elija **Mover…** o **Mover a la papelera**. **Terminar** sale de este modo.

## Historial y restauración { #historique-et-restauration }

Cada modificación conserva la versión anterior.

1. En el menú **Más**, elija **Historial de versiones** (++ctrl+shift+h++).
2. La página enumera las versiones a la izquierda, la más reciente primero, con su fecha. Elija
   una: sus campos modificados están señalados.
3. Muestre o copie sus valores antiguos con los botones de cada campo.
4. **Restablecer esta versión** la convierte en el estado actual del secreto, tras confirmación.

Restablecer una versión crea una versión nueva: no se borra nada, y la versión anterior permanece
en el historial.

![Página Historial de un secreto: versiones a la izquierda, versión elegida a la derecha y botón Restablecer esta versión](/assets/captures/historique-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Página Historial de un secreto: versiones a la izquierda, versión elegida a la derecha y botón Restablecer esta versión](/assets/captures/historique-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Papelera { #corbeille }

- **Mover a la papelera**: última opción del menú **Más**, o ++ctrl+backspace++. El secreto sale de
  la lista. **Deshacer**, en el mensaje mostrado, o ++ctrl+z++ lo devuelve a su sitio.
- **Devolver a la bóveda**: abra **Papelera** en la barra lateral, elija el secreto y haga clic en
  este botón.
- **Eliminar definitivamente**: en la papelera, menú **Más**. Esta acción no se puede deshacer.

Eliminar una carpeta también envía a la papelera los secretos que contiene. La papelera no se vacía
sola.

![Papelera con un secreto y su botón Devolver a la bóveda](/assets/captures/corbeille-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Papelera con un secreto y su botón Devolver a la bóveda](/assets/captures/corbeille-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Archivos adjuntos { #fichiers-joints }

Una importación de KeePass (KDBX) o la importación de una exportación de casillero recupera los
archivos adjuntos: se conservan sellados en la bóveda, con el secreto al que pertenecen, y el
informe de importación los contabiliza. Una exportación de casillero también los incluye.

!!! warning "Limitación"
    La aplicación y la línea de comandos no tienen ninguna interfaz para los archivos adjuntos: en
    la versión 2.6.1 es imposible añadirlos, verlos o guardarlos en el disco. Un secreto del tipo
    «Archivo» muestra «Este tipo de secreto se mostrará en una próxima versión de la aplicación.»

## En la línea de comandos { #en-ligne-de-commande }

```sh
hirzla ls banque                     # lista, con una búsqueda
hirzla get "Messagerie Proton"       # copia la contraseña (se borra tras el plazo)
hirzla set "Wi-Fi maison" --generer  # crea o modifica, con un valor generado
hirzla history "Messagerie Proton"   # versiones
hirzla restore "Messagerie Proton" --version 2
hirzla rm "Ancien forum"             # papelera; --purger para eliminar definitivamente
```

Consulte [Secretos, TOTP, conexiones, generador](../cli/secrets.md).
