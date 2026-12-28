---
title: Instalar Hirzla en macOS
description: "Instale el gestor de contraseñas Hirzla en un Mac con Apple Silicon (macOS 11 o posterior): paquete .pkg, advertencia de Gatekeeper, Homebrew."
---

# Instalar Hirzla en macOS

Hirzla se instala en un Mac con **Apple Silicon** (M1 y posteriores) con macOS 11 o más
reciente, mediante el paquete `Hirzla_2.6.0_aarch64.pkg` o con Homebrew. El paquete no está
firmado con una cuenta de Apple Developer: por eso Gatekeeper se niega a abrirlo en el primer
intento, y hay que autorizarlo en Ajustes del Sistema.

!!! warning "Limitación"
    Los Mac con procesador Intel no son compatibles: ningún archivo publicado está destinado a
    ellos. Tampoco existe imagen de disco (`.dmg`): solo el paquete `.pkg` instala Hirzla
    correctamente.

## Con el paquete `.pkg` { #avec-le-paquet-pkg }

1. Descargue `Hirzla_2.6.0_aarch64.pkg` y `SHA256SUMS`, y después verifique la suma
   ([Descargar](index.md#verifier-le-fichier-telecharge)).
2. Haga doble clic en el paquete. macOS indica que no puede verificar al desarrollador. Haga
   clic en **OK**, y no en **Trasladar a la papelera**.
3. Abra **Ajustes del Sistema › Privacidad y seguridad**. En la sección **Seguridad**, junto al
   mensaje que menciona el paquete de Hirzla, haga clic en **Abrir igualmente** y después
   confirme con la contraseña de su sesión.
4. Vuelva a abrir el paquete y siga el asistente. Se le pedirá la contraseña de administrador.
5. Inicie **Hirzla** desde la carpeta Aplicaciones o desde el Launchpad. Si macOS pide la misma
   autorización en el primer inicio, repita el paso 3 para la aplicación.

En las versiones recientes de macOS, hacer clic con el botón secundario › **Abrir** ya no basta
para omitir la advertencia: utilice Ajustes del Sistema como se indica más arriba.

También puede instalar el paquete desde el Terminal, lo que evita la advertencia:

```sh
sudo installer -pkg Hirzla_2.6.0_aarch64.pkg -target /
```

!!! warning "Limitación"
    El paquete y la aplicación solo tienen una firma «ad hoc», sin cuenta de Apple Developer
    (ADR 0063). Hirzla verifica sus propios ejecutables: el núcleo comprueba el manifiesto
    firmado con la clave del editor, y cada cliente comprueba el núcleo.

## Con Homebrew { #avec-homebrew }

El mismo paquete `.pkg` se ofrece mediante un cask, actualizado en cada versión publicada desde
la 1.1.1:

```sh
brew tap hirzla/hirzla
brew install --cask hirzla
```

Se le pedirá la contraseña de administrador, porque el cask ejecuta el paquete `.pkg`. Si
Homebrew se niega a usar este tap de terceros, apruébelo como le indique: la documentación del
proyecto cita para ello `brew trust hirzla/hirzla`.

El cask verifica la suma SHA-256 del paquete, tomada de `SHA256SUMS` en el momento de la
publicación. No verifica ni la procedencia Sigstore ni el manifiesto firmado: para un equipo
sensible, realice primero en el paquete las comprobaciones de
[Verificar una descarga](../securite/verifier.md).

## Qué instala el paquete { #ce-que-le-paquet-installe }

| Elemento | Ubicación |
| --- | --- |
| Aplicación | `/Applications/Hirzla.app` |
| Ejecutables (`hirzla-desktop`, `hirzla-core`, `hirzla`, `hirzla-native-host`) | `/Applications/Hirzla.app/Contents/MacOS/` |
| Manifiesto de los ejecutables | `/Library/Application Support/Hirzla/hirzla-clients.manifest` |
| Su bóveda, creada en el primer inicio | `~/Library/Application Support/Hirzla/coffre.hirzla` |

El manifiesto se instala fuera de la aplicación, en una carpeta reservada al administrador
(ADR 0065). Por eso una copia de `Hirzla.app` arrastrada a otro lugar no arranca: vuelva a
instalar con el paquete.

## Primer inicio { #premier-lancement }

La aplicación inicia el núcleo y después muestra la pantalla **Le damos la bienvenida a Hirzla**. Haga clic en **Crear mi bóveda** y elija su
contraseña maestra.

![Paso «Elija su contraseña maestra» de la creación de la bóveda, con los criterios «Al menos 12 caracteres» y «Las dos entradas coinciden»](/assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Paso «Elija su contraseña maestra» de la creación de la bóveda, con los criterios «Al menos 12 caracteres» y «Las dos entradas coinciden»](/assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Los pasos siguientes se describen en [Primeros pasos](../utiliser/index.md).

## Touch ID y Secure Enclave { #touch-id-et-secure-enclave }

Una vez creada la bóveda, puede desbloquearla con Touch ID o con una llave de seguridad FIDO2
(**Ajustes › Seguridad › Desbloqueo**, *Ajustes › Seguridad › Desbloqueo*). Touch ID se basa
en una criptografía clásica: está desactivado por defecto y se autoriza tras una advertencia. La
bóveda vinculada al Secure Enclave del Mac solo existe en línea de comandos
(`hirzla methods bind`). Consulte [Bloquear y desbloquear](../utiliser/deverrouillage.md).

!!! info "macOS"
    La escritura automática en otra aplicación está disponible en macOS desde la versión 2.6.0.
    macOS le pide su consentimiento: consulte
    [Escritura automática](../utiliser/saisie-automatique.md).

## Línea de comandos { #ligne-de-commande }

`hirzla` se encuentra en `/Applications/Hirzla.app/Contents/MacOS/`, fuera del `PATH`. El cask
de Homebrew crea un enlace `hirzla` en la carpeta de Homebrew. Sin Homebrew, cree el enlace
usted mismo:

```sh
sudo mkdir -p /usr/local/bin
sudo ln -s /Applications/Hirzla.app/Contents/MacOS/hirzla /usr/local/bin/hirzla
```

Un enlace funciona: el comando busca el núcleo junto a su ejecutable real. Consulte
[Línea de comandos](../cli/index.md).

## Extensión de navegador { #extension-de-navigateur }

El paquete no declara el host nativo de la extensión: este paso es manual. Consulte
[Extensión de navegador](extension.md).

## Desinstalar { #desinstaller }

Consulte [Desinstalar Hirzla](desinstaller.md). La desinstalación no elimina su bóveda.
