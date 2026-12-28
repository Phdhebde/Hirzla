---
title: Gestionar sus secretos
description: "Cree, copie, revele y encuentre sus contraseñas en Hirzla: tipos de secretos, búsqueda, paleta Ctrl+K, favoritos, historial y papelera."
---

# Gestionar sus secretos

!!! info "Desde la versión 2.6.0"

    La aplicación de escritorio tiene una nueva presentación: una barra lateral muestra los
    casilleros, sus carpetas, la papelera y los ajustes, y la ficha tiene un único botón principal.
    Las capturas y parte de los textos y atajos de esta página muestran todavía la anterior.

Un secreto es una entrada de la bóveda: contraseña, nota, código TOTP, conexión, clave SSH, llave
de acceso. Permanece **sellado** (cifrado) mientras usted no lo revele ni lo copie, y cada
modificación conserva la versión anterior. Esta página describe la aplicación de escritorio en la
versión 2.3.0.

![Lista de secretos a la izquierda y ficha de una contraseña a la derecha](/assets/captures/liste-et-fiche-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Lista de secretos a la izquierda y ficha de una contraseña a la derecha](/assets/captures/liste-et-fiche-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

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

1. Haga clic en **Nuevo secreto**, o pulse ++ctrl+n++.
2. Elija el **Tipo**: **Contraseña**, **Nota**, **Conexión SSH**, **Conexión RDP**, **Clave SSH** o **Código TOTP**. Los campos se adaptan al tipo.
3. Rellene los campos y haga clic en **Guardar**.

![Formulario Nouveau secret: usuario, contraseña con el generador abierto, TOTP, direcciones web y etiquetas](/assets/captures/nouveau-secret-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Formulario Nouveau secret: usuario, contraseña con el generador abierto, TOTP, direcciones web y etiquetas](/assets/captures/nouveau-secret-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Los campos de una **contraseña**:

| Campo | Función |
| --- | --- |
| Título | Obligatorio. Es el nombre que se muestra en la lista. |
| Casillero | Solo aparece si puede escribir en varios casilleros. |
| Usuario | El nombre de usuario o la dirección de correo electrónico de la cuenta. |
| Contraseña | **Mostrar** muestra lo escrito; **Generar** abre el generador debajo del campo. |
| Double authentification (TOTP) (*Doble autenticación, TOTP*) | La dirección `otpauth://totp/…` o la clave base32 que da el sitio. |
| Adresses web (une par ligne) (*Direcciones web, una por línea*) | Los sitios donde la extensión ofrecerá este usuario. |
| Étiquettes (séparées par des virgules) (*Etiquetas, separadas por comas*) | Palabras para clasificar y encontrar el secreto. |
| Notas | Texto libre, sellado como la contraseña. |
| Favorito | Añade el secreto a los favoritos. |

Debajo del campo de la contraseña, **Generar** propone un valor generado según un perfil («Par
défaut», *Predeterminado*; «Larga duración, 256 bits», *Larga duración, 256 bits*…) con su
entropía: **Otro valor** genera uno nuevo y **Usar** lo coloca en el
campo. Consulte [Generador](generateur.md).

### Varios usuarios para una misma cuenta { #plusieurs-identifiants }

A veces un sitio acepta una dirección de correo, un teléfono o un número de cliente con la misma
contraseña. Debajo de **Usuario**, haga clic en **Añadir un usuario**: cada uno puede llevar una
etiqueta y la flecha **Usar como principal** lo intercambia con el primero. Un secreto guarda ocho además del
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
    Una versión anterior de Hirzla no puede abrir el archivo de una caja fuerte en la que haya creado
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

Haga clic en un secreto de la lista para abrir su ficha. Arriba aparecen el tipo, el casillero y
la carpeta y, luego, el título. A la derecha:

- la estrella **Añadir a favoritos** / **Quitar de favoritos**;
- **Modificar**;
- el menú **⋯** («Más acciones»): **Déplacer…** (*Mover…*; si el casillero
  tiene carpetas), **Historial**, **Mover a la papelera**.

Debajo del título, las acciones más frecuentes del tipo: **Copiar la contraseña**, **Copiar el usuario**, **Copiar el código TOTP**, **Copier le contenu** (*Copiar el contenido*; nota) o **Copier la clé publique**
(*Copiar la clave pública*; clave SSH), y **Escribir en una aplicación…** cuando el sistema lo permite (consulte [Escritura automática](saisie-automatique.md)).

### Revelar un campo { #reveler-un-champ }

Un campo secreto muestra puntos y el estado «Sellado». El botón con forma de ojo
(«Revelar: contraseña») lo desella: el estado pasa a «Desellado» y se muestra una cuenta atrás «Se ocultará en 15 s». El campo
se oculta solo al final del plazo, configurable en **Réglages › Général › Affichage**
(*Ajustes › General › Visualización*; 5, 10, 15 o 30 segundos). El mismo botón («Ocultar: contraseña») lo vuelve a ocultar de inmediato.

![Ficha de una contraseña desellada, con la cuenta atrás «Se ocultará en 15 s»](/assets/captures/secret-revele-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Ficha de una contraseña desellada, con la cuenta atrás «Se ocultará en 15 s»](/assets/captures/secret-revele-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Copiar, y el portapapeles { #copier-et-le-presse-papiers }

Cada campo tiene su botón de copia («Copiar: contraseña»). La aplicación
anuncia, por ejemplo: «Mot de passe copié. Le presse-papiers sera effacé dans 30 s.» (*Contraseña
copiada. El portapapeles se borrará en 30 s.*).

- El valor pasa del núcleo al portapapeles sin atravesar la página de la aplicación.
- Se marca para quedar fuera del historial del portapapeles y de su sincronización en la nube
  (Windows), o como contenido oculto (macOS).
- Se borra tras el plazo, **solo si** el portapapeles todavía lo contiene: lo que haya copiado
  entretanto no se toca. También se borra al bloquear la bóveda y al salir de Hirzla.

El plazo se ajusta en **Ajustes › Seguridad › Bóveda**: 10,
20, 30, 60, 120 o 300 segundos; 30 de forma predeterminada.

## Modificar un secreto { #modifier-un-secret }

Haga clic en **Modificar**. El formulario «Modificar el secreto» recoge el
título, el usuario, las direcciones y las etiquetas. Los valores sellados (contraseña, TOTP,
notas) no se vuelven a mostrar:

- deje el campo vacío para conservar el valor actual;
- escriba un valor nuevo para sustituirlo;
- marque **Borrar la contraseña actual**, **Quitar el TOTP actual** o **Borrar las notas actuales** para eliminarlo.

La clave SSH y la llave de acceso no se pueden modificar: el botón **Modificar** no aparece.

## Encontrar un secreto { #retrouver-un-secret }

### Lista y filtros { #liste-et-filtres }

**Todos los secretos** enumera los secretos activos de la bóveda. Encima de
la lista, las pastillas filtran por tipo: **Todo**, **Mots de passe** (*Contraseñas*;
códigos TOTP incluidos), **Claves SSH**, **Conexiones**, **Notas**. Las llaves de acceso solo aparecen en **Todo**.

Con el teclado: ++arrow-up++ y ++arrow-down++ recorren la lista, ++home++ y ++end++ van al primero
y al último, ++enter++ pasa a la ficha.

Un doble clic en un secreto de la lista abre su sitio en el navegador del sistema: la primera
dirección `http` o `https` del secreto. Sin dirección, la aplicación lo indica («Este secreto no
tiene ninguna dirección web que abrir.»).

En la ficha, cada sitio de **Sitios** es un enlace: un clic abre, en el mismo navegador, la
primera dirección del secreto en ese sitio.

### Búsqueda { #recherche }

Escriba en «Filtrar la lista», en la parte superior de la ventana, o pulse
++ctrl+f++. El núcleo busca en el título, el usuario, las direcciones y las etiquetas, en toda la
bóveda, incluidos los casilleros compartidos que puede leer. No se busca en el contenido de las
notas ni de las contraseñas.

++escape++ vacía la búsqueda; ++arrow-down++ pasa a la lista. Escribir desde otra vista muestra la
lista filtrada.

![Búsqueda «routeur»: un solo secreto encontrado, con su ficha a la derecha](/assets/captures/recherche-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Búsqueda «routeur»: un solo secreto encontrado, con su ficha a la derecha](/assets/captures/recherche-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Paleta Ctrl+K { #palette-ctrlk }

La paleta «Buscar un secreto o una acción» lleva
directamente a un secreto o a un comando:

1. Pulse ++ctrl+k++ (++cmd+k++ en macOS), o haga clic en la tecla **Ctrl K** de la barra de
   búsqueda.
2. Escriba unas letras. Los resultados se agrupan: «Favoritos» (*Favoritos*; antes de escribir
   nada), «Secretos», los secretos de las **demás bóvedas desbloqueadas** («Coffre
   « alias »», *Bóveda «alias»*) y, luego, «Acciones».
3. ++enter++ abre el secreto; ++ctrl+enter++ copia su contraseña; ++arrow-up++ y ++arrow-down++
   eligen; ++escape++ cierra.

Elegir un secreto de otra bóveda cambia a la pestaña de esa bóveda. Las acciones ofrecidas:
«Nuevo secreto», «Inicio», «Importar secretos»,
«Generador de contraseñas», «Servidor», «Ajustes», «Bloquear la bóveda».

![Paleta Ctrl+K abierta con la búsqueda «ma», con la lista de secretos](/assets/captures/palette-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Paleta Ctrl+K abierta con la búsqueda «ma», con la lista de secretos](/assets/captures/palette-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Favoritos { #favoris }

Haga clic en la estrella de la ficha, o marque **Favorito** en el formulario. Los favoritos se
reúnen en **Favoritos**, a la izquierda, en la pantalla de inicio y al principio de la
paleta.

## Historial y restauración { #historique-et-restauration }

Cada modificación conserva la versión anterior.

1. En la ficha, abra el menú **⋯** y, luego, **Historial**.
2. El cuadro de diálogo «Historique de “ … ”» (*Historial de «…»*) enumera las versiones, la más
   reciente primero, con su fecha y los campos modificados («Modificado: contraseña»,
   *Modificado: contraseña*).
3. Para cada versión, **Révéler** (*Revelar*) y **Copiar** dan acceso a sus valores
   anteriores.
4. **Restablecer esta versión** la convierte en el estado actual del
   secreto, tras confirmar.

Restablecer una versión crea una versión nueva: no se borra nada, y la versión anterior permanece
en el historial.

![Cuadro de diálogo Historique de un secreto, con sus versiones y el botón Rétablir cette version](/assets/captures/historique-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Cuadro de diálogo Historique de un secreto, con sus versiones y el botón Rétablir cette version](/assets/captures/historique-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Papelera { #corbeille }

- **Mover a la papelera**: menú **⋯** de la ficha. El secreto sale de la lista y va a
  **Papelera**, a la izquierda.
- **Restaurar**: en la papelera, abra el secreto y haga clic en **Restaurar**.
  Vuelve a la lista.
- **Eliminar definitivamente**: en la papelera, menú **⋯**. Esta
  acción no se puede deshacer.

Eliminar una carpeta también envía a la papelera los secretos que contiene. La papelera no se
vacía sola.

![Papelera con un secreto y su botón Restaurer](/assets/captures/corbeille-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Papelera con un secreto y su botón Restaurer](/assets/captures/corbeille-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Archivos adjuntos { #fichiers-joints }

Una importación de KeePass (KDBX) o la importación de una exportación de casillero recupera los
archivos adjuntos: se conservan sellados en la bóveda, con el secreto al que pertenecen, y el
informe de importación los contabiliza. Una exportación de casillero también los incluye.

!!! warning "Limitación"
    La aplicación y la línea de comandos no tienen ninguna interfaz para los archivos adjuntos: en
    la versión 2.6.0 es imposible añadirlos, verlos o guardarlos en el disco. Un secreto del tipo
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
