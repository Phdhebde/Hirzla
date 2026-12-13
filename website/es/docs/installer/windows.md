---
title: Instalar Hirzla en Windows
description: "Instale el gestor de contraseñas Hirzla en Windows 10 y 11 (x64) con el MSI: advertencia de SmartScreen, WebView2 sin conexión, primer inicio."
---

# Instalar Hirzla en Windows

Hirzla se instala en Windows 10 y Windows 11, con procesador x64, mediante el archivo
`Hirzla_2.2.0_x64_fr-FR.msi`. El instalador no está firmado con un certificado Authenticode,
por lo que Windows SmartScreen muestra una advertencia, que usted puede omitir después de haber
verificado el archivo.

## Antes de empezar { #avant-de-commencer }

- Descargue el MSI y `SHA256SUMS`, y después verifique la suma
  ([Descargar](index.md#verifier-le-fichier-telecharge)).
- Necesita derechos de administrador en el equipo.
- Windows ARM64 no es compatible.

## Instalar { #installer }

1. Haga doble clic en `Hirzla_2.2.0_x64_fr-FR.msi`.
2. Windows muestra «Windows protegió su PC». Haga clic en **Más información**, compruebe que el
   nombre del archivo es el mismo cuya suma ha verificado y después haga clic en **Ejecutar de
   todas formas**.
3. Siga el asistente. Hirzla se instala en `C:\Program Files\Hirzla\` y aparece en el menú
   Inicio.
4. Inicie **Hirzla** desde el menú Inicio.

!!! warning "Limitación"
    El MSI no está firmado con Authenticode: el proyecto aún no ha obtenido un certificado
    (ADR 0063). Hirzla verifica sus propios ejecutables: al arrancar, el núcleo comprueba el
    manifiesto firmado con la clave del editor, y cada cliente comprueba el núcleo. Un
    ejecutable sustituido se rechaza.

## WebView2 { #webview2 }

La aplicación utiliza el motor WebView2 de Microsoft, que forma parte de Windows 11 y de
Windows 10 actualizado. El instalador no lo descarga ni lo incluye.

En un equipo aislado que no lo tenga, implemente primero el **WebView2 Runtime** en su versión
independiente (sin conexión) con sus herramientas habituales y después instale Hirzla. Sin
WebView2, la aplicación no se abre; la línea de comandos `hirzla` funciona de todos modos.

## Primer inicio { #premier-lancement }

La aplicación inicia el núcleo y después muestra la pantalla **Bienvenue dans Hirzla**
(*Bienvenido a Hirzla*). Haga clic en **Créer mon coffre** (*Crear mi bóveda*) y elija su
contraseña maestra. La bóveda se crea en `%APPDATA%\Hirzla\coffre.hirzla`.

![Pantalla «Bienvenue dans Hirzla» en el primer inicio, con el botón «Créer mon coffre»](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Pantalla «Bienvenue dans Hirzla» en el primer inicio, con el botón «Créer mon coffre»](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Los pasos siguientes se describen en [Primeros pasos](../utiliser/index.md).

## Windows Hello y llave de seguridad { #windows-hello-et-cle-de-securite }

Una vez creada la bóveda, puede desbloquearla con Windows Hello o con una llave de seguridad
FIDO2 (**Réglages › Sécurité › Déverrouillage**, *Ajustes › Seguridad › Desbloqueo*). Windows
Hello se basa en una criptografía clásica: está desactivado por defecto y se autoriza tras una
advertencia. El chip TPM no se utiliza. Consulte [Bloquear y desbloquear](../utiliser/deverrouillage.md).

## Línea de comandos { #ligne-de-commande }

`hirzla.exe` se instala en `C:\Program Files\Hirzla\`. Nada en la configuración del instalador
añade esta carpeta al `PATH`: invoque el comando por su ruta completa, o añada la carpeta usted
mismo. Consulte [Línea de comandos](../cli/index.md).

## Extensión de navegador { #extension-de-navigateur }

El MSI no registra el host nativo de la extensión: este paso es manual, con una clave del
registro. Consulte [Extensión de navegador](extension.md).

## Desinstalar { #desinstaller }

Consulte [Desinstalar Hirzla](desinstaller.md). La desinstalación no elimina su bóveda.
