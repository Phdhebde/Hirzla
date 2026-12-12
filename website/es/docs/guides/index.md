---
title: Guías
description: "Guías prácticas de Hirzla: elegir una contraseña maestra, dejar KeePass, importar un CSV, entender lo poscuántico, implementar en una red aislada."
---

# Guías

Estas guías responden a preguntas prácticas que van más allá de una sola pantalla de Hirzla:
elegir bien la contraseña maestra, pasar de otro gestor de contraseñas a Hirzla, entender por qué
el cifrado poscuántico importa ya hoy e implementar Hirzla en una red sin acceso a Internet.
Describen la versión publicada 2.2.0.

| Guía | Para quién | Qué encontrará |
| --- | --- | --- |
| [Elegir una contraseña maestra](mot-de-passe-maitre.md) | Cualquier usuario | Frase de contraseña aleatoria, longitud, generador de Hirzla, papel de Argon2id, kit de recuperación. |
| [Pasar de KeePass a Hirzla](quitter-keepass.md) | Usuarios de KeePass o KeePassXC | Importación directa de una base KDBX: qué se conserva y qué no. |
| [Importar mediante CSV desde un navegador u otro gestor](migrer-csv.md) | Usuarios de Chrome, Firefox, Bitwarden, 1Password… | Exportar un CSV, importarlo, columnas reconocidas y, después, eliminar el archivo en claro. |
| [Por qué lo poscuántico ahora](post-quantique.md) | Curiosos, responsables de decisiones | «Recolectar ahora, descifrar después», ML-KEM-1024 y ML-DSA-87, cifrado híbrido, lo que sigue siendo clásico. |
| [Implementar en una red aislada](reseau-isole.md) | Administradores | Instalación sin conexión, WebView2, verificación de los archivos, actualizaciones, servidor `hirzlad` interno. |

Para el uso pantalla por pantalla, consulte [Primeros pasos](../utiliser/index.md). Para una
pregunta breve, consulte las [preguntas frecuentes](../aide/faq.md).
