---
title: Por qué lo poscuántico ahora
description: "Por qué un gestor de contraseñas poscuántico ya hoy: «recolectar ahora, descifrar después», ML-KEM-1024, cifrado híbrido."
---

# Por qué lo poscuántico ahora

Un ordenador cuántico lo bastante potente rompería los algoritmos de clave pública que hoy se
usan en todas partes (RSA, curvas elípticas). Un atacante puede **recolectar ahora** datos
cifrados para **descifrarlos después**, cuando disponga de los medios. Por eso Hirzla combina,
para cada operación de clave pública que protege sus secretos, un algoritmo clásico y un
algoritmo poscuántico normalizado por el NIST: ML-KEM-1024 para el intercambio de claves y
ML-DSA-87 para la firma. Hay que romper ambos.

## «Recolectar ahora, descifrar después» { #enregistrer-aujourdhui-dechiffrer-demain }

Nadie sabe decir cuándo existirá un ordenador cuántico capaz de romper RSA o las curvas
elípticas, ni si llegará a existir. Pero la cuestión no es solo «cuándo»:

- los datos cifrados interceptados o robados hoy pueden **conservarse** durante años;
- una contraseña de administración, una clave de infraestructura o un secreto empresarial suele
  seguir siendo útil durante mucho tiempo;
- cambiar de algoritmo en un producto ya implementado lleva tiempo: formato de los archivos,
  protocolo, parque de equipos que actualizar.

Un gestor de contraseñas que comparte secretos en equipo hace circular claves cifradas con clave
pública. Es precisamente lo que a un atacante paciente le interesa guardar.

## Lo que hace Hirzla { #ce-que-fait-hirzla }

### Cifrado híbrido { #chiffrement-hybride }

| Función | Clásico | Poscuántico | Combinación |
| --- | --- | --- | --- |
| Intercambio de claves (uso compartido de un casillero, exportación, aprobaciones) | ECDH P-384 | **ML-KEM-1024** (FIPS 203) | Los dos secretos, los dos textos cifrados y la clave del destinatario entran en una derivación HKDF-SHA-512: recuperar la clave exige romper ambos. |
| Firma (operaciones, roles, dispositivos, registro, actualizaciones) | ECDSA P-384 | **ML-DSA-87** (FIPS 204) | Las dos firmas se verifican siempre y ambas deben ser válidas. |

ML-KEM-1024 y ML-DSA-87 son las variantes de mayor nivel de seguridad de las normas FIPS 203 y
FIPS 204 del NIST. Las primitivas proceden de la biblioteca AWS-LC, a través de `aws-lc-rs`, y se
prueban con los vectores oficiales del NIST.

### Por qué híbrido y no solo poscuántico { #pourquoi-hybride-et-pas-seulement-post-quantique }

Los algoritmos poscuánticos son recientes. Todavía puede descubrirse una debilidad, en el
algoritmo o en una implementación. Al mantener junto a él un algoritmo clásico probado, Hirzla
sigue siendo al menos tan sólido como un producto clásico si el algoritmo poscuántico cayera, y
queda protegido frente al ordenador cuántico si el que cae es el clásico. Es el enfoque que
recomienda la ANSSI (la agencia nacional de ciberseguridad de Francia) para el periodo de
transición.

### El cifrado simétrico { #le-chiffrement-symetrique }

Sus propios secretos se cifran con **AES-256-GCM**, y la bóveda local está protegida por su
contraseña maestra pasada por **Argon2id**. Estos mecanismos simétricos no están amenazados de la
misma manera: el algoritmo de Grover reduce a la mitad, en bits, el margen de una clave
simétrica, y una clave de 256 bits conserva un margen holgado. Por tanto, la bóveda y la
exportación de un casillero resisten a un adversario cuántico porque son simétricas de 256 bits,
no gracias al cifrado híbrido.

## Lo que no es poscuántico { #ce-qui-nest-pas-post-quantique }

Hirzla lo dice en lugar de ocultarlo:

| Elemento | Algoritmo | Por qué |
| --- | --- | --- |
| Windows Hello | RSA | Impuesto por el sistema. Desactivado por defecto; hay que autorizarlo explícitamente tras una advertencia. |
| Touch ID | ECDH P-256 con el Secure Enclave | Impuesto por el hardware de Apple. Desactivado por defecto, con la misma advertencia. |
| Llaves de acceso (passkeys) | ES256 o Ed25519 | Impuesto por los sitios y por la norma WebAuthn. Desactivado por defecto en la extensión. |
| Códigos TOTP | HMAC-SHA-1, SHA-256 o SHA-512 | Impuesto por los sitios (excepción declarada, ADR 0010). |
| Canal TLS hacia `hirzlad` | P-384 + ML-KEM-1024 | Híbrido. Desde la versión 2.4.0; con un equipo o un servidor más antiguo, la conexión usa X25519 + ML-KEM-768. De todos modos, el contenido ya está cifrado de extremo a extremo con ML-KEM-1024 híbrido. |
| Certificado TLS del servidor | firma clásica | Compensado: la identidad del servidor se basa en su clave híbrida, anclada y vinculada a la sesión. |

!!! warning "Limitación"
    Si autoriza Windows Hello o Touch ID, un adversario cuántico que hubiera obtenido la clave
    pública correspondiente y una copia del archivo de la bóveda podría abrirla. Una llave FIDO2
    (`hmac-secret`, simétrica) no tiene este riesgo. La contraseña maestra sigue siendo siempre
    válida.

El algoritmo SLH-DSA, previsto como complemento para algunas firmas raíz, no se utiliza: no está
disponible en la biblioteca elegida.

## ¿Y en modo Self, sin servidor? { #et-en-mode-self-sans-serveur }

En modo Self, nada circula por la red: el riesgo de «recolectar ahora» afecta sobre todo a una
copia del archivo de la bóveda o de una exportación de casillero, protegidas por cifrado
simétrico de 256 bits y por su contraseña. En ese caso, la calidad de la
[contraseña maestra](mot-de-passe-maitre.md) importa más que el cifrado híbrido.

## Lo que esto no significa { #ce-que-cela-ne-veut-pas-dire }

- Hirzla no está certificado ni cualificado, y no se ha realizado ninguna auditoría
  independiente. Está diseñado según las recomendaciones de la ANSSI.
- Lo poscuántico protege el cifrado, no un equipo comprometido: un software malicioso presente
  mientras la bóveda está desbloqueada lee lo que usted lee.

El detalle de los algoritmos, de la jerarquía de claves y de las pruebas está en
[Criptografía poscuántica](../securite/cryptographie.md).
