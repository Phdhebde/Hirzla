---
title: Gestionar sus secretos
description: "Cree, copie, revele y encuentre sus contraseñas en Hirzla: tipos de secretos, búsqueda, paleta Ctrl+K, favoritos, historial y papelera."
---

# Gestionar sus secretos

Un secreto es una entrada de la bóveda: contraseña, nota, código TOTP, conexión, clave SSH, llave
de acceso. Permanece **sellado** (cifrado) mientras usted no lo revele ni lo copie, y cada
modificación conserva la versión anterior. Esta página describe la aplicación de escritorio en la
versión 2.2.0.

![Lista de secretos a la izquierda y ficha de una contraseña a la derecha](/assets/captures/liste-et-fiche-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Lista de secretos a la izquierda y ficha de una contraseña a la derecha](/assets/captures/liste-et-fiche-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Los tipos de secretos { #les-types-de-secrets }

| Tipo | Qué contiene | Crear en la aplicación | Modificar |
| --- | --- | --- | --- |
| Contraseña | Usuario, contraseña, TOTP opcional, direcciones web, notas | Sí | Sí |
| Nota | Un texto sellado | Sí | Sí |
| Código TOTP | Solo un código de doble autenticación. Consulte [Códigos TOTP](totp.md) | Sí | Sí |
| Conexión SSH, Conexión RDP | Host, puerto, usuario, contraseña, salto. Consulte [SSH y RDP](connexions.md) | Sí | Sí |
| Clave SSH | Una clave privada OpenSSH, su clave pública y su frase de contraseña | Sí, desde un archivo | No |
| Llave de acceso | Una passkey creada por la extensión. Consulte [Llaves de acceso](cles-d-acces.md) | No, solo mediante la extensión | No |

Cualquier secreto puede marcarse como **favorito** desde su ficha. Las **etiquetas** se escriben
en el formulario de creación o de modificación.

## Crear un secreto { #creer-un-secret }

1. Haga clic en **Nouveau secret** (*Nuevo secreto*), o pulse ++ctrl+n++.
2. Elija el **Type** (*Tipo*): **Mot de passe** (*Contraseña*), **Note** (*Nota*), **Connexion
   SSH** (*Conexión SSH*), **Connexion RDP** (*Conexión RDP*), **Clé SSH** (*Clave SSH*) o **Code
   TOTP** (*Código TOTP*). Los campos se adaptan al tipo.
3. Rellene los campos y haga clic en **Enregistrer** (*Guardar*).

![Formulario Nouveau secret: usuario, contraseña con el generador abierto, TOTP, direcciones web y etiquetas](/assets/captures/nouveau-secret-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Formulario Nouveau secret: usuario, contraseña con el generador abierto, TOTP, direcciones web y etiquetas](/assets/captures/nouveau-secret-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Los campos de una **contraseña**:

| Campo | Función |
| --- | --- |
| Titre (*Título*) | Obligatorio. Es el nombre que se muestra en la lista. |
| Casier (*Casillero*) | Solo aparece si puede escribir en varios casilleros. |
| Identifiant (*Usuario*) | El nombre de usuario o la dirección de correo electrónico de la cuenta. |
| Mot de passe (*Contraseña*) | **Afficher** (*Mostrar*) muestra lo escrito; **Générer** (*Generar*) abre el generador debajo del campo. |
| Double authentification (TOTP) (*Doble autenticación, TOTP*) | La dirección `otpauth://totp/…` o la clave base32 que da el sitio. |
| Adresses web (une par ligne) (*Direcciones web, una por línea*) | Los sitios donde la extensión ofrecerá este usuario. |
| Étiquettes (séparées par des virgules) (*Etiquetas, separadas por comas*) | Palabras para clasificar y encontrar el secreto. |
| Notes (*Notas*) | Texto libre, sellado como la contraseña. |
| Favori (*Favorito*) | Añade el secreto a los favoritos. |

Debajo del campo de la contraseña, **Générer** propone un valor generado según un perfil («Par
défaut», *Predeterminado*; «Longue durée, 256 bits», *Larga duración, 256 bits*…) con su
entropía: **Autre valeur** (*Otro valor*) genera uno nuevo y **Utiliser** (*Usar*) lo coloca en el
campo. Consulte [Generador](generateur.md).

Un secreto creado mientras se muestra una carpeta se guarda en esa carpeta. Si no, va a la raíz
del casillero personal (o del casillero elegido).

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

- la estrella **Ajouter aux favoris** (*Añadir a favoritos*) / **Retirer des favoris** (*Quitar de
  favoritos*);
- **Modifier** (*Modificar*);
- el menú **⋯** («Autres actions», *Otras acciones*): **Déplacer…** (*Mover…*; si el casillero
  tiene carpetas), **Historique** (*Historial*), **Mettre à la corbeille** (*Enviar a la
  papelera*).

Debajo del título, las acciones más frecuentes del tipo: **Copier le mot de passe** (*Copiar la
contraseña*), **Copier l'identifiant** (*Copiar el usuario*), **Copier le code TOTP** (*Copiar el
código TOTP*), **Copier le contenu** (*Copiar el contenido*; nota) o **Copier la clé publique**
(*Copiar la clave pública*; clave SSH), y **Saisir dans une application…** (*Escribir en una
aplicación…*) cuando el sistema lo permite (consulte [Autocompletado](saisie-automatique.md)).

### Revelar un campo { #reveler-un-champ }

Un campo secreto muestra puntos y el estado «Scellé» (*Sellado*). El botón con forma de ojo
(«Révéler : mot de passe», *Revelar: contraseña*) lo desella: el estado pasa a «Descellé»
(*Desellado*) y se muestra una cuenta atrás «Masqué dans 15 s» (*Se ocultará en 15 s*). El campo
se oculta solo al final del plazo, configurable en **Réglages › Général › Affichage**
(*Configuración › General › Visualización*; 5, 10, 15 o 30 segundos). El mismo botón («Masquer :
mot de passe», *Ocultar: contraseña*) lo vuelve a ocultar de inmediato.

![Ficha de una contraseña desellada, con la cuenta atrás «Masqué dans 15 s»](/assets/captures/secret-revele-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Ficha de una contraseña desellada, con la cuenta atrás «Masqué dans 15 s»](/assets/captures/secret-revele-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Copiar, y el portapapeles { #copier-et-le-presse-papiers }

Cada campo tiene su botón de copia («Copier : mot de passe», *Copiar: contraseña*). La aplicación
anuncia, por ejemplo: «Mot de passe copié. Le presse-papiers sera effacé dans 30 s.» (*Contraseña
copiada. El portapapeles se borrará en 30 s.*).

- El valor pasa del núcleo al portapapeles sin atravesar la página de la aplicación.
- Se marca para quedar fuera del historial del portapapeles y de su sincronización en la nube
  (Windows), o como contenido oculto (macOS).
- Se borra tras el plazo, **solo si** el portapapeles todavía lo contiene: lo que haya copiado
  entretanto no se toca. También se borra al bloquear la bóveda y al salir de Hirzla.

El plazo se ajusta en **Réglages › Sécurité › Coffre** (*Configuración › Seguridad › Bóveda*): 10,
20, 30, 60, 120 o 300 segundos; 30 de forma predeterminada.

## Modificar un secreto { #modifier-un-secret }

Haga clic en **Modifier**. El formulario «Modifier le secret» (*Modificar el secreto*) recoge el
título, el usuario, las direcciones y las etiquetas. Los valores sellados (contraseña, TOTP,
notas) no se vuelven a mostrar:

- deje el campo vacío para conservar el valor actual;
- escriba un valor nuevo para sustituirlo;
- marque **Effacer le mot de passe actuel** (*Borrar la contraseña actual*), **Retirer le TOTP
  actuel** (*Quitar el TOTP actual*) o **Effacer les notes actuelles** (*Borrar las notas
  actuales*) para eliminarlo.

La clave SSH y la llave de acceso no se pueden modificar: el botón **Modifier** no aparece.

## Encontrar un secreto { #retrouver-un-secret }

### Lista y filtros { #liste-et-filtres }

**Tous les secrets** (*Todos los secretos*) enumera los secretos activos de la bóveda. Encima de
la lista, las pastillas filtran por tipo: **Tout** (*Todo*), **Mots de passe** (*Contraseñas*;
códigos TOTP incluidos), **Clés SSH** (*Claves SSH*), **Connexions** (*Conexiones*), **Notes**
(*Notas*). Las llaves de acceso solo aparecen en **Tout**.

Con el teclado: ++arrow-up++ y ++arrow-down++ recorren la lista, ++home++ y ++end++ van al primero
y al último, ++enter++ pasa a la ficha.

### Búsqueda { #recherche }

Escriba en «Filtrer la liste» (*Filtrar la lista*), en la parte superior de la ventana, o pulse
++ctrl+f++. El núcleo busca en el título, el usuario, las direcciones y las etiquetas, en toda la
bóveda, incluidos los casilleros compartidos que puede leer. No se busca en el contenido de las
notas ni de las contraseñas.

++escape++ vacía la búsqueda; ++arrow-down++ pasa a la lista. Escribir desde otra vista muestra la
lista filtrada.

![Búsqueda «routeur»: un solo secreto encontrado, con su ficha a la derecha](/assets/captures/recherche-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Búsqueda «routeur»: un solo secreto encontrado, con su ficha a la derecha](/assets/captures/recherche-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Paleta Ctrl+K { #palette-ctrlk }

La paleta «Rechercher un secret ou une action» (*Buscar un secreto o una acción*) lleva
directamente a un secreto o a un comando:

1. Pulse ++ctrl+k++ (++cmd+k++ en macOS), o haga clic en la tecla **Ctrl K** de la barra de
   búsqueda.
2. Escriba unas letras. Los resultados se agrupan: «Favoris» (*Favoritos*; antes de escribir
   nada), «Secrets» (*Secretos*), los secretos de las **demás bóvedas desbloqueadas** («Coffre
   « alias »», *Bóveda «alias»*) y, luego, «Actions» (*Acciones*).
3. ++enter++ abre el secreto; ++ctrl+enter++ copia su contraseña; ++arrow-up++ y ++arrow-down++
   eligen; ++escape++ cierra.

Elegir un secreto de otra bóveda cambia a la pestaña de esa bóveda. Las acciones ofrecidas:
«Nouveau secret», «Accueil» (*Inicio*), «Importer des secrets» (*Importar secretos*),
«Générateur de mots de passe» (*Generador de contraseñas*), «Serveur» (*Servidor*), «Réglages»
(*Configuración*), «Verrouiller le coffre» (*Bloquear la bóveda*).

![Paleta Ctrl+K abierta con la búsqueda «ma», con la lista de secretos](/assets/captures/palette-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Paleta Ctrl+K abierta con la búsqueda «ma», con la lista de secretos](/assets/captures/palette-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Favoritos { #favoris }

Haga clic en la estrella de la ficha, o marque **Favori** en el formulario. Los favoritos se
reúnen en **Favoris** (*Favoritos*), a la izquierda, en la pantalla de inicio y al principio de la
paleta.

## Historial y restauración { #historique-et-restauration }

Cada modificación conserva la versión anterior.

1. En la ficha, abra el menú **⋯** y, luego, **Historique**.
2. El cuadro de diálogo «Historique de « … »» (*Historial de «…»*) enumera las versiones, la más
   reciente primero, con su fecha y los campos modificados («Modifié : mot de passe»,
   *Modificado: contraseña*).
3. Para cada versión, **Révéler** (*Revelar*) y **Copier** (*Copiar*) dan acceso a sus valores
   anteriores.
4. **Rétablir cette version** (*Restablecer esta versión*) la convierte en el estado actual del
   secreto, tras confirmar.

Restablecer una versión crea una versión nueva: no se borra nada, y la versión anterior permanece
en el historial.

![Cuadro de diálogo Historique de un secreto, con sus versiones y el botón Rétablir cette version](/assets/captures/historique-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Cuadro de diálogo Historique de un secreto, con sus versiones y el botón Rétablir cette version](/assets/captures/historique-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Papelera { #corbeille }

- **Mettre à la corbeille**: menú **⋯** de la ficha. El secreto sale de la lista y va a
  **Corbeille** (*Papelera*), a la izquierda.
- **Restaurer** (*Restaurar*): en la papelera, abra el secreto y haga clic en **Restaurer**.
  Vuelve a la lista.
- **Supprimer définitivement** (*Eliminar definitivamente*): en la papelera, menú **⋯**. Esta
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
    la versión 2.2.0 es imposible añadirlos, verlos o guardarlos en el disco. Un secreto del tipo
    «Fichier» (*Archivo*) muestra «Ce type de secret s'affichera dans une prochaine version de
    l'application.» (*Este tipo de secreto se mostrará en una próxima versión de la
    aplicación.*).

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
