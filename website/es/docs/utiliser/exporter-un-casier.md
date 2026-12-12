---
title: Exportar un casillero cifrado
description: Entregue a un compañero una copia cifrada de un casillero de Hirzla sin servidor, protegida por una frase de contraseña, e importe la que reciba.
---

# Exportar un casillero cifrado

La exportación cifrada produce una copia de un casillero de su bóveda en un único archivo,
sellado por el núcleo con una contraseña de exportación. Un compañero la importa en su propia
bóveda, sin servidor. Disponible desde la versión 1.1.0 (ADR 0077), en la aplicación y en la línea
de comandos. Hirzla no tiene exportación en claro.

## Exportar { #exporter }

1. Abra **Réglages › Données › Export chiffré d'un casier** (*Configuración › Datos ›
   Exportación cifrada de un casillero*).
2. Elija el **Casier** (*Casillero*).
3. En **Mot de passe de l'export** (*Contraseña de la exportación*), mantenga **Phrase de passe
   tirée par Hirzla (huit mots, recommandé)** (*Frase de contraseña generada por Hirzla, ocho
   palabras, recomendado*), o elija **Mot de passe choisi** (*Contraseña elegida*) y escríbala dos
   veces (16 caracteres como mínimo, de los cuales 8 distintos).
4. Haga clic en **Exporter…** (*Exportar…*) y elija dónde guardar el archivo `.hirzla-export`.
5. El resultado muestra la ruta del archivo, el número de secretos y de archivos adjuntos y, para
   una frase generada, «Phrase de passe de l'export, affichée une seule fois :» (*Frase de
   contraseña de la exportación, mostrada una sola vez:*). Anótela o haga clic en **Copier**
   (*Copiar*).

La frase generada tiene ocho palabras de la lista francesa del generador, separadas por guiones.
Solo se muestra una vez: Hirzla no la guarda.

!!! warning "Transmita la contraseña por otro canal"
    Quien tenga el archivo y su contraseña puede leer todo el casillero. Envíe el archivo por un
    lado (memoria USB, correo) y la contraseña por otro (de viva voz, por teléfono).

### Qué contiene la exportación { #ce-que-contient-lexport }

| Se exporta | No se exporta |
| --- | --- |
| El valor actual de cada secreto activo, con todos sus campos: contraseñas, notas, TOTP, claves SSH, llaves de acceso, campos personalizados | Los secretos de la papelera |
| Los archivos adjuntos | El historial de versiones |
| Las etiquetas, las direcciones y la carpeta de cada secreto | Los miembros, los roles y las reglas de un casillero |
| Los vínculos entre secretos del mismo casillero (clave SSH de una conexión, salto) | Los vínculos hacia un secreto de otro casillero, que se retiran y se contabilizan |
| El nombre, la descripción, el color y el icono del casillero | Cualquier clave, cualquier identificador, el registro de operaciones |

## Importar una exportación recibida { #importer-un-export-recu }

1. Abra **Réglages › Données › Importer** (*Configuración › Datos › Importar*) y haga clic en
   **Importer un export de casier…** (*Importar una exportación de casillero…*).
2. Haga clic en **Choisir le fichier…** (*Elegir el archivo…*).
3. Escriba la **Mot de passe de l'export**. Si lo desea, indique un **Nom du nouveau casier
   (facultatif)** (*Nombre del nuevo casillero, opcional*); si no, se usa el nombre de la
   exportación.
4. Haga clic en **Importer** (*Importar*). La aplicación anuncia «Nouveau casier créé : N
   secret(s), N pièce(s) jointe(s).» (*Nuevo casillero creado: N secreto(s), N archivo(s)
   adjunto(s).*).

El núcleo verifica el archivo completo antes de escribir nada: un archivo alterado o una
contraseña incorrecta no escriben nada. La importación siempre crea un **casillero nuevo**, con
claves nuevas, y vuelve a crear sus carpetas. No se fusiona nada con sus casilleros existentes:
importar dos veces el mismo archivo da dos casilleros.

## En la línea de comandos { #en-ligne-de-commande }

```sh
hirzla casier exporter Famille famille.hirzla-export                  # frase de contraseña generada
hirzla casier exporter Famille famille.hirzla-export --mot-de-passe   # contraseña elegida
hirzla casier importer famille.hirzla-export --nom "Famille (copie)"
```

Con la frase generada, la CLI la muestra una sola vez en la salida de error. Consulte
[Secretos en la línea de comandos](../cli/secrets.md).

## Limitaciones { #limites }

!!! warning "Limitación"
    - Un archivo entregado no se puede revocar: retirar más adelante el acceso a un compañero no
      le quita su copia. Tampoco se sincroniza: los cambios posteriores no figuran en ella.
    - Los **casilleros compartidos** de un servidor todavía no se pueden exportar. La lista
      **Casier** los ofrece, pero el núcleo rechaza la exportación. Solo se exportan los
      casilleros de la bóveda (casillero personal y casilleros importados).
    - Un casillero importado es un casillero de la bóveda, nunca un casillero compartido del
      servidor.
