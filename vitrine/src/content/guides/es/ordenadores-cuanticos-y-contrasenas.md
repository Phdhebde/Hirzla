---
title: Ordenador cuántico y contraseñas
h1: ¿Qué cambia el ordenador cuántico para sus contraseñas?
description: Shor, Grover, «recolectar ahora, descifrar después», FIPS 203 y 204, hibridación según la ANSSI. Qué cambia y qué no para un gestor de contraseñas.
answer: Un ordenador cuántico lo bastante potente rompería RSA y las curvas elípticas, que sirven para intercambiar claves y firmar, pero solo debilitaría el cifrado simétrico como AES-256. Para un gestor de contraseñas, el riesgo afecta sobre todo al uso compartido, la sincronización y las firmas; una contraseña maestra débil sigue siendo débil, haya ordenador cuántico o no.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 7
translationOf: ordinateur-quantique-et-mots-de-passe
productLinks:
  - href: /es/poscuantico/
    label: El cifrado poscuántico híbrido de Hirzla
  - href: /es/seguridad/
    label: Arquitectura y modelo de seguridad de Hirzla
  - href: /es/servidor/
    label: Uso compartido y sincronización con el servidor ciego
related:
  - es/crear-una-contrasena-maestra
  - es/recomendaciones-anssi-cnil
  - es/totp-y-passkeys
sources:
  - label: NIST FIPS 203, Module-Lattice-Based Key-Encapsulation Mechanism Standard (ML-KEM, agosto de 2024, en inglés)
    href: https://csrc.nist.gov/pubs/fips/203/final
  - label: NIST FIPS 204, Module-Lattice-Based Digital Signature Standard (ML-DSA, agosto de 2024, en inglés)
    href: https://csrc.nist.gov/pubs/fips/204/final
  - label: NIST FIPS 205, Stateless Hash-Based Digital Signature Standard (SLH-DSA, agosto de 2024, en inglés)
    href: https://csrc.nist.gov/pubs/fips/205/final
  - label: ANSSI, Dictamen sobre la migración a la criptografía poscuántica (seguimiento 2023, 21 de diciembre de 2023, en francés)
    href: https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf
  - label: NIST, proyecto Post-Quantum Cryptography (en inglés)
    href: https://csrc.nist.gov/projects/post-quantum-cryptography
  - label: RFC 9106, Argon2 Memory-Hard Function for Password Hashing (en inglés)
    href: https://www.rfc-editor.org/rfc/rfc9106
  - label: Hirzla, expediente criptográfico (docs/crypto.md, en francés)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md
---

El ordenador cuántico aparece a menudo en los debates sobre seguridad, entre anuncios espectaculares e inquietudes difusas. Para sus contraseñas, la realidad tiene más matices: algunas protecciones caerían, otras resistirían muy bien. Esta guía explica cuáles, qué cambian las normas publicadas en 2024 y lo que esto implica en concreto para un gestor de contraseñas.

## ¿Qué rompería un ordenador cuántico?

Un ordenador cuántico de gran tamaño rompería la criptografía **de clave pública** que se usa hoy, pero no la criptografía **simétrica**. La distinción es esencial.

- **El algoritmo de Shor** resuelve de forma eficiente la factorización y el logaritmo discreto. Son los problemas en los que se basan RSA, Diffie-Hellman y las curvas elípticas (ECDH, ECDSA, Ed25519). Con una máquina lo bastante potente, un atacante recuperaría la clave privada a partir de la clave pública. Quedan afectados el **intercambio de claves** (cómo dos dispositivos acuerdan un secreto común) y las **firmas** (cómo se demuestra quién escribió qué).
- **El algoritmo de Grover** acelera la búsqueda exhaustiva, pero solo de forma cuadrática. En teoría, divide por dos el número de bits de seguridad de una clave simétrica o de una función hash: una clave AES-256 conservaría un margen del orden de 128 bits, que sigue fuera de alcance. Por eso la ANSSI (la agencia nacional de ciberseguridad de Francia) recomienda, por prudencia, un nivel al menos equivalente a AES-256 para el cifrado por bloques y a SHA2-384 para el hash, en su [dictamen de seguimiento de 2023](https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf) (en francés).

Hoy no existe públicamente ninguna máquina capaz de romper RSA o las curvas elípticas. Nadie sabe decir con certeza cuándo existirá. La pregunta no es, por tanto, «¿hay que alarmarse?», sino «¿qué datos deben permanecer secretos el tiempo suficiente para que esto importe?».

## ¿Por qué preocuparse desde ahora?

Porque un atacante puede almacenar hoy datos cifrados y esperar a poder descifrarlos. Esta amenaza tiene nombre: [recolectar ahora, descifrar después](/es/glosario/#enregistrer-maintenant-dechiffrer-plus-tard) («harvest now, decrypt later»).

No requiere ningún ordenador cuántico en el momento de la recogida. Basta con copiar un tráfico de red, una copia de seguridad o los bloques cifrados que pasan por un servidor de sincronización. Si la protección de esos datos se basa en un intercambio de claves clásico, se volverán legibles el día en que exista una máquina suficiente.

Ahora bien, muchas contraseñas viven mucho tiempo: el acceso a un correo electrónico, a un banco, a un servidor de infraestructura, una clave wifi de empresa. Un secreto que todavía tendrá valor dentro de diez años debe protegerse contra lo que exista dentro de diez años. La ANSSI recomienda en particular una protección híbrida para los productos destinados a proteger información más allá de 2030, o que se seguirán utilizando después de 2030.

## ¿Qué normas poscuánticas existen?

El NIST publicó en agosto de 2024 tres normas de criptografía poscuántica, diseñadas para resistir los algoritmos de Shor y de Grover.

| Norma | Algoritmo | Función | Fundamento |
| --- | --- | --- | --- |
| [FIPS 203](https://csrc.nist.gov/pubs/fips/203/final) | ML-KEM (antes Kyber) | Establecimiento de claves | Retículos euclídeos |
| [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final) | ML-DSA (antes Dilithium) | Firma | Retículos euclídeos |
| [FIPS 205](https://csrc.nist.gov/pubs/fips/205/final) | SLH-DSA (antes SPHINCS+) | Firma | Funciones hash |

Estos algoritmos son recientes a escala de la criptografía. La ANSSI recuerda que varios candidatos poscuánticos han sufrido ataques clásicos en los últimos años, y extrae una conclusión clara: hay que **combinarlos** con algoritmos clásicos probados.

## ¿Qué recomienda la ANSSI?

La ANSSI recomienda la **hibridación**: combinar un algoritmo poscuántico con un algoritmo clásico bien estudiado, de modo que haya que romper los dos. En su dictamen de seguimiento del 21 de diciembre de 2023, «sigue insistiendo firmemente en la necesidad de la hibridación allí donde se necesite una protección poscuántica, tanto a corto como a medio plazo».

Los puntos clave de este dictamen:

- **Hibridación** de todo algoritmo poscuántico asimétrico, salvo las firmas basadas en hash (SLH-DSA, XMSS, LMS), para las que puede ser opcional.
- **Niveles de seguridad elevados**: preferiblemente el nivel 5 del NIST (equivalente a AES-256) o, en su defecto, el nivel 3, tanto para ML-KEM como para ML-DSA.
- **Simétrico con margen amplio**: al menos AES-256 y SHA2-384.
- **Transición progresiva**, con prioridad para los productos que protegen información a largo plazo.

El dictamen completo lo publica la ANSSI: [Dictamen de la ANSSI sobre la migración a la criptografía poscuántica (seguimiento 2023)](https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf) (en francés).

## ¿Qué cambia para un gestor de contraseñas?

Para un gestor de contraseñas, el riesgo cuántico afecta a todo lo que utiliza una clave pública, es decir, a todo lo que sale de su equipo. La bóveda local, en cambio, se basa sobre todo en criptografía simétrica.

| Función del gestor | Mecanismo en juego | Exposición a la amenaza cuántica |
| --- | --- | --- |
| Cifrado de la bóveda en el disco | Simétrico (AES) y derivación de la contraseña maestra | Baja con AES-256 y una contraseña maestra robusta |
| Compartir una contraseña con un compañero | Intercambio de claves (cifrar para alguien) | Alta con un intercambio clásico solo |
| Sincronización entre dispositivos | Intercambio de claves y después canal de transporte | Alta si el contenido solo está protegido por TLS clásico |
| Prueba del autor de una modificación, derechos de acceso | Firma | Alta con una firma clásica sola |
| Actualizaciones del software | Firma del editor | Alta con una firma clásica sola |

En concreto, las preguntas que conviene hacer a un gestor son: ¿se basan el uso compartido y la sincronización en un intercambio de claves poscuántico, o al menos híbrido? ¿Son híbridas las firmas que protegen los derechos y las actualizaciones? ¿Es de 256 bits el cifrado simétrico?

## ¿Qué no cambia el ordenador cuántico?

El ordenador cuántico no hace robusta una contraseña débil ni hace frágil una contraseña fuerte. La mayoría de los riesgos cotidianos no tienen nada de cuántico.

- **Una contraseña maestra débil sigue siendo débil.** Si alguien obtiene una copia de su bóveda, intentará adivinar la contraseña maestra. Grover solo aporta en teoría una aceleración cuadrática, difícil de aprovechar contra una función como Argon2id ([RFC 9106](https://www.rfc-editor.org/rfc/rfc9106)), que exige mucha memoria en cada intento. Pero una contraseña sacada de un diccionario ya cae con un ordenador corriente. Nuestra guía para [crear una contraseña maestra](/es/guias/crear-una-contrasena-maestra/) explica cómo elegir una que resista.
- **El phishing, los programas espía y la reutilización** siguen siendo las causas más habituales de robo de cuentas.
- **La seguridad de los propios sitios** no depende de su gestor. Si un sitio almacena mal sus contraseñas y sufre una filtración, la única defensa es tener una contraseña única para ese sitio (consulte [qué hacer después de una filtración de contraseñas](/es/guias/despues-de-una-filtracion-de-contrasenas/)).
- **Los códigos TOTP y las llaves de acceso (passkeys)** utilizan algoritmos clásicos elegidos por el sitio, no por su gestor. Su evolución depende de los sitios y de las normas WebAuthn.

## ¿Cómo aplica Hirzla estos principios?

Hirzla combina, para cada operación de clave pública, un algoritmo clásico y un algoritmo poscuántico normalizado: hay que romper los dos. El cifrado simétrico es de 256 bits en todas partes. Los parámetros se publican en el [expediente criptográfico](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md) (en francés).

| Función | Mecanismo | Referencia |
| --- | --- | --- |
| Establecimiento de claves | ECDH P-384 + ML-KEM-1024, combinados mediante HKDF-SHA-512 | FIPS 203 |
| Firma | ECDSA P-384 + ML-DSA-87, ambas deben verificarse | FIPS 204 |
| Cifrado autenticado | AES-256-GCM, una clave por versión de secreto | SP 800-38D |
| Envoltura de claves | AES-256-KW con relleno | RFC 5649 |
| Hash | SHA-384, SHA-512; SHA3-256 para el registro de auditoría | FIPS 180-4, FIPS 202 |
| Derivación | HKDF-SHA-512 | RFC 5869 |
| Contraseña maestra | Argon2id, 64 MiB como mínimo, calibrado en cada equipo | RFC 9106 |

ML-KEM-1024 y ML-DSA-87 corresponden al nivel 5 del NIST, el que la ANSSI recomienda preferentemente. Lo poscuántico se aplica al uso compartido de los casilleros, a la firma de cada modificación, a la concesión de los roles, al manifiesto de los ejecutables y a los paquetes de actualización. El transporte hacia el servidor utiliza TLS 1.3 con un grupo híbrido, pero el contenido está en cualquier caso cifrado de extremo a extremo antes de salir.

Lo que Hirzla no hace, o todavía no:

- **SLH-DSA (FIPS 205) no se utiliza hoy**: la biblioteca criptográfica elegida no lo ofrece.
- **Los códigos TOTP, las llaves de acceso y el agente SSH siguen siendo clásicos**: estos mecanismos los impone el sitio o el servidor, y quedan fuera del perímetro poscuántico de Hirzla. No protegen ningún dato de Hirzla (consulte la guía [códigos TOTP y llaves de acceso](/es/guias/totp-y-passkeys/)).
- **Windows Hello y Touch ID se basan en una criptografía clásica.** Por eso estos métodos de desbloqueo están desactivados por defecto y solo se activan tras una advertencia. Una llave de seguridad FIDO2 no tiene este riesgo, y la contraseña maestra sigue siendo siempre válida.
- **Ninguna certificación.** Hirzla está diseñado según las recomendaciones de la ANSSI. Ni certificado ni cualificado hasta la fecha.

El generador de contraseñas de la aplicación muestra la entropía frente a una búsqueda clásica y frente a una búsqueda cuántica, lo que permite ver en concreto el margen de una contraseña. Para ir más lejos, la página [Hirzla y lo poscuántico](/es/poscuantico/) y la [documentación sobre el cifrado poscuántico](https://docs.hirzla.fr/es/decouvrir/post-quantique/) detallan estas decisiones.
