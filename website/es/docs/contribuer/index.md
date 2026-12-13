---
title: Contribuir
description: "Contribuir a Hirzla, gestor de contraseñas de código abierto: informar de un error, proponer un cambio, DCO, acuerdo de contribución (CLA) y reglas."
---

# Contribuir

Esta página explica cómo informar de un problema, proponer una modificación del código o de la
documentación de Hirzla y qué reglas debe respetar una contribución para ser aceptada. El código
está en [GitHub](https://github.com/Phdhebde/Hirzla), bajo licencia
[AGPL-3.0-or-later](../aide/licence.md).

## Informar de un error o proponer una idea { #signaler-un-bogue-ou-proposer-une-idee }

Abra una incidencia en [GitHub](https://github.com/Phdhebde/Hirzla/issues/new/choose) con una de
las dos plantillas disponibles (en francés):

- **Signaler un bogue** (*Informar de un error*): un comportamiento inesperado de la aplicación,
  de la línea de comandos, de la extensión o del servidor. Indique la versión
  (`hirzla --version`, o Réglages › Sécurité › Coffre (*Ajustes › Seguridad › Bóveda*), líneas
  « Version du noyau » (*Versión del núcleo*) y « Version de l'application » (*Versión de la
  aplicación*)), el sistema y los pasos para reproducirlo.
- **Proposer une amélioration** (*Proponer una mejora*): lo que intenta hacer y por qué hoy
  resulta difícil.

Nunca pegue en una incidencia un secreto, un archivo `.hirzla`, un fragmento del kit de recuperación
ni un registro sin revisar.

!!! warning "Una vulnerabilidad de seguridad no se notifica en una incidencia pública"
    Utilice el [aviso privado de GitHub](https://github.com/Phdhebde/Hirzla/security/advisories/new)
    o escriba a contact@hirzla.fr con «Sécurité» en el asunto. Consulte
    [Informar de una vulnerabilidad](../securite/signaler.md).

El mantenedor sigue el trabajo en una herramienta interna (tickets `HIR-NN`). Usted no tiene que
ocuparse de ello: él mismo vincula su incidencia o su solicitud de fusión.

## Proponer una modificación { #proposer-une-modification }

1. Lea [`CLAUDE.md`](https://github.com/Phdhebde/Hirzla/blob/main/CLAUDE.md) y
   [`CONTRIBUTING.md`](https://github.com/Phdhebde/Hirzla/blob/main/CONTRIBUTING.md) (en
   francés). Las reglas de `CLAUDE.md` se aplican a todo contribuidor, humano o no.
2. Si su cambio afecta a una decisión de diseño, abra primero un ADR (vea más abajo). El código
   viene después.
3. Cree una rama a partir de `dev`. Póngale un nombre con el tipo de cambio y una descripción
   breve, por ejemplo `fix/import-csv-separateur`. El mantenedor añade el identificador del
   ticket si es necesario.
4. Haga commits con el formato [Conventional Commits](https://www.conventionalcommits.org/),
   **en inglés**: `feat(crypto): …`, `fix(vault): …`, `docs(adr): …`. Cada commit lleva una
   línea `Signed-off-by` (vea más abajo).
5. Antes de abrir la solicitud de fusión, haga pasar las cuatro comprobaciones (detalle en
   [Compilar desde el código fuente](compiler.md)):

    ```sh
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo deny check
    ```

6. Abra la solicitud de fusión **hacia `dev`**, nunca hacia `main`. Rellene la plantilla:
   objeto (citando el ADR correspondiente), nuevas dependencias justificadas una por una,
   casillas de verificación y lista de revisión.

### Ramas `dev` y `main` { #branches-dev-et-main }

| Rama | Función |
| --- | --- |
| `dev` | Rama de trabajo. Toda rama parte de ella y toda solicitud de fusión vuelve a ella. |
| `main` | Versiones publicadas. Solo la solicitud de fusión de versión va de `dev` a `main`. |

Lo que se fusiona en `dev` todavía no está en una versión publicada: la documentación lo indica
con el recuadro «Próxima versión».

### Idioma { #langue }

El código, los identificadores, los comentarios y los mensajes de commit están en inglés. La
documentación de `docs/` y los textos de la interfaz están primero en francés, con el
vocabulario fijado por el [glosario](../aide/glossaire.md) y la [guía de estilo](charte.md).

### Revisión { #relecture }

Cada solicitud de fusión se revisa con esta lista:

- ningún secreto en un registro, un error, un `Debug` o una prueba;
- todo secreto está en un tipo que se borra (`zeroize`);
- las comparaciones de secretos son de tiempo constante;
- cada rechazo esperado tiene su prueba negativa;
- ninguna dependencia nueva sin justificar;
- la documentación y el ADR correspondientes están actualizados.

Toda modificación de `crates/hirzla-crypto`, de `crates/hirzla-keystore` o del formato de la
bóveda requiere además la revisión del responsable de criptografía del proyecto.

## DCO: la línea `Signed-off-by` { #dco-la-ligne-signed-off-by }

Cada commit debe llevar una línea `Signed-off-by` conforme al
[Developer Certificate of Origin](https://developercertificate.org). Esta línea certifica, commit
a commit, que usted tiene derecho a enviar ese código.

1. Añádala a cada commit con `git commit -s`.
2. Debe llevar su nombre real y la dirección de su cuenta de GitHub.
3. Para corregir commits ya hechos: `git rebase --signoff origin/dev` y, después, vuelva a subir
   su rama.

## Acuerdo de contribución (CLA) { #accord-de-contribution-cla }

Además del DCO, Hirzla pide la firma de un acuerdo de licencia de contribución,
[`CLA.md`](https://github.com/Phdhebde/Hirzla/blob/main/CLA.md) (en francés), versión 1.1 del
2026-12-12 (sustituye a la versión 1.0 del 2026-11-17).

**Lo que dice el acuerdo, en resumen** (el texto es el que da fe):

- usted sigue siendo titular de sus derechos de autor: concede una licencia, no cede nada;
- concede al autor del proyecto una licencia mundial, gratuita, perpetua e irrevocable, con
  derecho a sublicenciar, incluido el derecho a distribuir sus contribuciones bajo licencias
  distintas de la AGPL;
- a cambio, el autor se compromete a ofrecer siempre cada contribución bajo al menos una licencia
  aprobada por la OSI o reconocida como libre por la FSF;
- también concede una licencia sobre las patentes que pudieran cubrir su contribución;
- si su empleador posee derechos sobre su trabajo, debe contar con su autorización;
- el acuerdo se rige por el derecho francés.

Por qué un CLA si la licencia es únicamente la AGPL: conserva para el autor la posibilidad de
cambiar de licencia más adelante sin tener que localizar a cada contribuidor
([ADR 0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md),
en francés).

**Cómo se firma**, según `CONTRIBUTING.md`:

1. En su primera solicitud de fusión, la aplicación de GitHub **CLA Assistant**
   (cla-assistant.io) publica un comentario con un enlace al acuerdo.
2. Usted lo lee y lo firma iniciando sesión con su cuenta de GitHub.
3. Mientras no esté firmado, la comprobación `license/cla` sigue fallando y la solicitud no puede
   fusionarse.

## Reglas innegociables { #regles-non-negociables }

Estas reglas proceden de `CLAUDE.md`. Una contribución que debilite alguna de ellas se rechaza,
aunque sea «temporalmente».

| Regla | Lo que significa para usted |
| --- | --- |
| Nada de criptografía casera | Usted ensambla primitivas de bibliotecas auditadas (`docs/crypto.md`). Nunca escribe a mano un algoritmo, un modo o una codificación criptográfica. |
| Todo lo asimétrico es híbrido | Cada intercambio de claves o firma combina un algoritmo clásico y un algoritmo poscuántico, y ambos deben resistir. Nunca ML-KEM o ML-DSA solos, nunca una curva sola. |
| El servidor es ciego | `hirzlad` no recibe, no almacena ni registra ningún secreto en claro, ni ninguna clave capaz de descifrarlo. |
| Las claves solo viven en el núcleo | La interfaz, la extensión y la CLI se comunican con `hirzla-core` por el canal local autenticado y solo ven el secreto solicitado. |
| Todo secreto en memoria está tipado | Un secreto vive en un tipo `secrecy` o `zeroize`, nunca en un `String`, un `Vec<u8>` desnudo, un registro, un mensaje de error, un `Debug` o una instantánea de prueba. |
| Nada de `unsafe` | Prohibido fuera de `hirzla-keystore` (acceso al hardware), donde cada bloque lleva un comentario `// SAFETY:`. Únicas excepciones: los puntos de entrada JNI y C de las aplicaciones Android e iOS (ADR 0080, 0090). Una prueba (`unsafe_policy.rs`) lo verifica. |
| Ninguna llamada de red saliente no configurada | Sin telemetría, sin CDN, sin comprobaciones en línea. El producto debe funcionar en una red aislada. |
| Especificar antes de programar | El formato (`docs/format.md`) y el protocolo (`docs/sync-protocol.md`) se redactan antes que el código. Un cambio de formato pasa por un ADR y un número de versión. |

Convenciones que se derivan de ellas:

- un tipo de error por crate (`thiserror`), nunca `unwrap` ni `expect` fuera de las pruebas;
- un mensaje de error nunca contiene datos secretos ni detalles útiles para un atacante;
- vectores oficiales (NIST ACVP o KAT) para toda primitiva, pruebas basadas en propiedades para
  los formatos y la fusión, una prueba negativa para cada rechazo esperado;
- toda comparación de secretos pasa por una función de tiempo constante auditada
  (`aws_lc_rs::constant_time::verify_slices_are_equal` o `subtle`), nunca por `==`;
- las versiones de las dependencias están fijadas en `Cargo.lock`, y toda dependencia nueva se
  justifica en la solicitud de fusión y pasa `cargo deny`.

## Cuándo proponer un ADR { #quand-proposer-un-adr }

Un ADR (Architecture Decision Record) deja constancia de una decisión y de sus motivos. Proponga
uno, y no escriba todavía el código, cuando su cambio:

- afecte a la suite criptográfica, al formato de la bóveda, al protocolo de sincronización o al
  modelo de roles, sin que un ADR existente lo haya decidido ya;
- añada una dependencia que maneje secretos, haga uso de la red o contenga `unsafe`;
- parezca imposible sin debilitar alguna de las reglas anteriores.

Para ello:

1. Copie [`docs/adr/0000-modele.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0000-modele.md)
   (en francés) con el siguiente número libre.
2. Rellene las secciones Contexte, Décision, Conséquences y Alternatives écartées (contexto,
   decisión, consecuencias y alternativas descartadas), con el estado « proposé » (propuesto) y
   la fecha.
3. Abra una solicitud de fusión `docs(adr): …` que solo contenga el ADR. El mantenedor decide.

La lista de decisiones existentes está en [Decisiones de arquitectura](adr.md).

## Código de conducta { #code-de-conduite }

El proyecto aplica el [Contributor Covenant 2.1](https://github.com/Phdhebde/Hirzla/blob/main/CODE_OF_CONDUCT.md).
Un comportamiento contrario se notifica en privado a contact@hirzla.fr.

## Véase también { #voir-aussi }

- [Compilar desde el código fuente](compiler.md)
- [Arquitectura del código](architecture.md)
- [Especificaciones](specifications.md)
- [Licencia](../aide/licence.md)
