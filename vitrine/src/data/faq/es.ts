/**
 * Frequently asked questions of the showcase, in Spanish (neutral Spanish, "usted").
 * Translation of fr.ts (source of truth): same ids, same facts, same reservations.
 * Vocabulary: docs/traduction.md. Showcase links go through href() so that they point to the
 * Spanish page once it exists, and to the French page until then.
 */
import { href, path } from '../../i18n/routes';
import type { FaqTheme } from './types';

const DOCS = 'https://docs.hirzla.fr';
const GH = 'https://github.com/Phdhebde/Hirzla';
const FR = '(en francés)';

/** Link to a guide: its Spanish version once it exists, the French one until then. */
const ES_GUIDES = Object.keys(import.meta.glob('/src/content/guides/es/*.md', { query: '?raw', import: 'default' }));
function guide(fr: string, es: string): string {
  return ES_GUIDES.includes(`/src/content/guides/es/${es}.md`) ? `${path('guides', 'es')}${es}/` : `/guides/${fr}/`;
}

export const FAQ: FaqTheme[] = [
  {
    id: 'choisir',
    theme: 'Elegir',
    items: [
      {
        id: 'qu-est-ce-que-hirzla',
        q: '¿Qué es Hirzla?',
        a: 'Hirzla es un gestor de contraseñas libre y gratuito para Windows, macOS y Linux, que cifra sus secretos en su equipo con una criptografía híbrida clásica y poscuántica. Funciona solo, sin cuenta ni servidor, o conectado a un servidor autoalojado que no puede leer ningún secreto.',
        detail: 'Guarda contraseñas, notas, códigos TOTP, llaves de acceso (passkeys), conexiones SSH y RDP y archivos adjuntos, en casilleros. El único proceso que posee las claves es el <strong>núcleo</strong> <code>hirzla-core</code>; la aplicación, la extensión de navegador y la línea de comandos solo reciben el secreto solicitado.',
        link: { href: `${DOCS}/decouvrir/`, label: 'Descubrir Hirzla en la documentación' },
      },
      {
        id: 'hirzla-est-il-gratuit',
        q: '¿Hirzla es gratuito?',
        a: 'Sí. Hirzla es gratuito para todo el mundo, particulares, empresas y administraciones, sin suscripción, sin cuenta y sin versión de pago.',
        detail: 'El servidor <code>hirzlad</code>, la extensión y la línea de comandos también son gratuitos. No existe ninguna edición «empresa» con funciones reservadas.',
        link: { href: href('licence', 'es'), label: 'Licencia y condiciones de uso' },
      },
      {
        id: 'hirzla-est-il-open-source',
        q: '¿Hirzla es de código abierto?',
        a: 'Sí. Todo el código de Hirzla, aplicación, núcleo, servidor, extensión y línea de comandos, está publicado en GitHub con la licencia libre AGPL-3.0-or-later.',
        detail: `Las especificaciones del formato de la bóveda, del protocolo de sincronización y de la criptografía están publicadas en el mismo repositorio, con el <a href="${GH}/blob/main/docs/modele-de-menace.md">modelo de amenazas</a> ${FR} y las decisiones de arquitectura.`,
        link: { href: href('openSource', 'es'), label: 'Un gestor de contraseñas de código abierto' },
      },
      {
        id: 'systemes-pris-en-charge',
        q: '¿En qué sistemas funciona Hirzla?',
        a: 'La aplicación funciona en Windows 10 y 11 (x64), en macOS 11 y posteriores en Mac con chip de Apple, y en Linux x86-64 con paquetes deb y rpm. El servidor hirzlad funciona en Linux x86-64.',
        detail: 'La extensión funciona con Firefox 128 y posteriores y con los navegadores Chromium: Chrome, Edge, Brave. La línea de comandos <code>hirzla</code> se proporciona para los tres sistemas. La página de cada versión enumera los archivos realmente publicados.',
        link: { href: href('telecharger', 'es'), label: 'Descargar Hirzla' },
      },
      {
        id: 'mac-intel',
        q: '¿Hirzla funciona en un Mac con procesador Intel?',
        a: 'No. El único instalador de macOS publicado, Hirzla_<version>_aarch64.pkg, está destinado a los Mac con chip de Apple (M1 y posteriores).',
        detail: 'La instalación se hace con este paquete o con Homebrew: <code>brew tap hirzla/hirzla</code>, <code>brew trust hirzla/hirzla</code> y, después, <code>brew install --cask hirzla</code>.',
        link: { href: `${DOCS}/installer/macos/`, label: 'Instalar Hirzla en macOS' },
      },
      {
        id: 'applications-mobiles',
        q: '¿Existe una aplicación para Android o iPhone?',
        a: 'Todavía no. Las aplicaciones para Android e iOS están en desarrollo y aún no se han publicado: no hay ningún archivo ni ninguna ficha en las tiendas.',
        detail: 'Hirzla tampoco ofrece una interfaz web. Hoy se usa en el ordenador, con la aplicación, la extensión de navegador o la línea de comandos.',
        link: { href: href('comparatif', 'es'), label: 'Comparativa con otros gestores' },
      },
      {
        id: 'faut-il-internet',
        q: '¿Hirzla necesita Internet?',
        a: 'No. Hirzla se instala, se usa y se actualiza en un equipo sin red, y no abre ninguna conexión que usted no haya configurado.',
        detail: 'El modo Servidor solo se conecta al servidor de su organización. La aplicación de escritorio puede buscar nuevas versiones, pero esta función está desactivada por defecto: nada sale del equipo hasta que usted, o su organización, la activa.',
        link: { href: href('horsLigne', 'es'), label: 'Un gestor de contraseñas sin conexión' },
      },
      {
        id: 'faut-il-un-compte',
        q: '¿Hay que crear una cuenta?',
        a: 'No. En modo Self no existe ni cuenta ni servidor: su bóveda es un archivo cifrado en su equipo.',
        detail: 'En modo Servidor, es el administrador de su organización quien registra su cuenta en el servidor de la organización. Nunca se crea ninguna cuenta en los sistemas del editor de Hirzla.',
        link: { href: `${DOCS}/decouvrir/modes/`, label: 'Los modos Self y Servidor' },
      },
      {
        id: 'difference-keepass',
        q: '¿Qué diferencia hay con KeePass o KeePassXC?',
        a: 'Como KeePass, Hirzla es libre, gratuito y mantiene una bóveda local que se puede usar sin conexión. Además, añade una criptografía híbrida poscuántica, un núcleo aislado que es el único que guarda las claves y un modo Servidor para compartir casilleros con roles y un registro de auditoría.',
        detail: 'Hirzla importa directamente las bases de KeePass y KeePassXC en formato KDBX 3.1 y 4. A favor de KeePass están su antigüedad, sus numerosos complementos y sus versiones para móviles.',
        link: { href: href('alternativeKeepass', 'es'), label: 'Hirzla, alternativa a KeePass' },
      },
      {
        id: 'difference-bitwarden',
        q: '¿Qué diferencia hay con Bitwarden o Vaultwarden?',
        a: 'Como Bitwarden, Hirzla ofrece un servidor autoalojable y el uso compartido en equipo. Hirzla funciona también sin ningún servidor, cifra de extremo a extremo de forma híbrida poscuántica y basa los derechos en claves: el servidor no puede conceder un acceso.',
        detail: 'A favor de Bitwarden están sus aplicaciones móviles publicadas, una interfaz web, extensiones en las tiendas y auditorías externas publicadas, que Hirzla no tiene hasta la fecha.',
        link: { href: href('comparatif', 'es'), label: 'Comparativa detallada' },
      },
      {
        id: 'importer-depuis-un-autre-gestionnaire',
        q: '¿Puedo importar mis contraseñas desde otro gestor?',
        a: 'Sí. Hirzla importa directamente una base de KeePass o KeePassXC en formato KDBX 3.1 o 4, y las exportaciones CSV de KeePass, KeePassXC, Bitwarden, Firefox y Chrome.',
        detail: 'La base KDBX se descifra en el núcleo, sin archivo intermedio. Una exportación CSV, en cambio, deja un archivo sin cifrar en el disco: elimínelo después de la importación.',
        link: { href: guide('migrer-vers-hirzla', 'migrar-a-hirzla'), label: 'Guía: migrar a Hirzla' },
      },
      {
        id: 'totp-et-cles-d-acces',
        q: '¿Hirzla gestiona los códigos TOTP y las llaves de acceso (passkeys)?',
        a: 'Sí. Hirzla genera los códigos de doble autenticación TOTP, y su extensión crea y usa llaves de acceso WebAuthn cuya clave privada nunca sale del núcleo.',
        detail: 'El modo «Llaves de acceso» de la extensión está desactivado de forma predeterminada; una vez activado, cada creación o inicio de sesión se confirma en una ventana de Hirzla. Los TOTP importados de KeePass se conservan.',
        link: { href: guide('totp-et-passkeys', 'totp-y-passkeys'), label: 'Guía: TOTP y passkeys' },
      },
    ],
  },
  {
    id: 'securite',
    theme: 'Seguridad',
    items: [
      {
        id: 'mot-de-passe-maitre-oublie',
        q: '¿Qué pasa si olvido mi contraseña maestra?',
        a: 'Nadie puede restablecerla, porque no se almacena en ninguna parte. Usted vuelve a abrir su bóveda con su kit de recuperación si ha creado uno; sin contraseña maestra ni kit, la bóveda queda ilegible para siempre.',
        detail: 'El kit de recuperación divide una clave de emergencia en fragmentos (esquema de compartición de secretos de Shamir): usted elige cuántos fragmentos bastan, por ejemplo tres de cinco, y los confía a personas de confianza. Una llave FIDO2 o Windows Hello añadida también abre la bóveda, pero no sustituye al kit.',
        link: { href: `${DOCS}/utiliser/recouvrement/`, label: 'Copia de seguridad y recuperación' },
      },
      {
        id: 'certifie-anssi',
        q: '¿Está Hirzla certificado por la ANSSI?',
        a: 'No. Hirzla está diseñado según las recomendaciones de la ANSSI (la agencia nacional de ciberseguridad de Francia). Ni certificado ni cualificado hasta la fecha.',
        detail: 'Se está preparando un expediente de evaluación CSPN: es un objetivo, no un resultado. Hirzla no reivindica la conformidad con ningún referencial.',
        link: { href: href('securite', 'es'), label: 'La seguridad de Hirzla' },
      },
      {
        id: 'audite',
        q: '¿Hirzla ha sido auditado?',
        a: 'Todavía no por un tercero independiente. El código, las especificaciones y el modelo de amenazas son públicos para permitir su revisión.',
        detail: 'Las primitivas se verifican con los vectores de prueba oficiales (NIST ACVP y CAVP, Wycheproof, RFC 9106), mediante pruebas cruzadas con RustCrypto y con diecisiete objetivos de fuzzing.',
        link: { href: href('securite', 'es'), label: 'Qué se verifica y cómo' },
      },
      {
        id: 'cryptographie-maison',
        q: '¿Hirzla usa su propia criptografía?',
        a: 'No. Hirzla no implementa por sí mismo ningún algoritmo criptográfico: ensambla las primitivas de bibliotecas reconocidas, AWS-LC (a través de aws-lc-rs) y RustCrypto.',
        detail: `Argon2id procede de la biblioteca RustCrypto <code>argon2</code> y la compartición de Shamir de <code>vsss-rs</code>. Los detalles están en <a href="${GH}/blob/main/docs/crypto.md">docs/crypto.md</a> ${FR}.`,
        link: { href: href('postQuantique', 'es'), label: 'La criptografía de Hirzla' },
      },
      {
        id: 'windows-hello-touch-id-fido2',
        q: '¿Puedo abrir Hirzla con Windows Hello, Touch ID o una llave FIDO2?',
        a: 'Sí, desde la versión 1.1.0. Una llave de seguridad FIDO2 compatible con hmac-secret se añade directamente; Windows Hello y Touch ID están desactivados de forma predeterminada y se autorizan tras una advertencia.',
        detail: 'Windows Hello y Touch ID se basan en una criptografía clásica: un atacante que dispusiera más adelante de un ordenador cuántico podría abrir una copia de la bóveda obtenida hoy. Las llaves FIDO2 no tienen ese riesgo. La contraseña maestra sigue siendo siempre válida.',
        link: { href: `${DOCS}/utiliser/deverrouillage/`, label: 'Abrir con Windows Hello, Touch ID o una llave de seguridad' },
      },
      {
        id: 'extension-navigateur-sure',
        q: '¿Puede la extensión de navegador rellenar mis contraseñas en un sitio falso?',
        a: 'No. La extensión solo rellena un identificador en el origen exacto registrado con él, en https, y solo cuando usted lo pide.',
        detail: 'Es el núcleo, y no la extensión, quien compara el origen: un dominio parecido o una dirección en <code>http</code> no recibe nada. El autorrelleno se activa con un clic en el icono o con <code>Alt+Mayús+H</code>. La extensión no almacena ningún secreto y nunca abre la bóveda.',
        link: { href: `${DOCS}/installer/extension/`, label: 'Instalar la extensión de navegador' },
      },
      {
        id: 'ou-sont-les-cles',
        q: '¿Dónde se guardan las claves de cifrado?',
        a: 'Solo en el núcleo hirzla-core, un proceso separado de la interfaz. La aplicación, la extensión y la línea de comandos solo reciben el secreto solicitado, a través de un canal local autenticado.',
        detail: 'El núcleo verifica la firma de cada cliente antes de responderle, y cada cliente verifica el núcleo. La bóveda se bloquea tras un periodo de inactividad, al entrar en suspensión y al bloquear la sesión; el portapapeles se borra después de una copia.',
        link: { href: `${DOCS}/decouvrir/fonctionnement/`, label: 'Cómo funciona Hirzla' },
      },
      {
        id: 'signaler-une-vulnerabilite',
        q: '¿Cómo informar de una vulnerabilidad?',
        a: 'Mediante el aviso privado de seguridad de GitHub, nunca en una incidencia pública. Indique la versión, el sistema, los pasos para reproducirla y el impacto estimado.',
        detail: 'El acuse de recibo se envía en un plazo de 3 días hábiles. Solo la última versión publicada recibe correcciones de seguridad: compruebe el problema en ella antes de informar.',
        link: { href: href('signaler', 'es'), label: 'Informar de una vulnerabilidad' },
      },
    ],
  },
  {
    id: 'post-quantique',
    theme: 'Poscuántico',
    items: [
      {
        id: 'qu-est-ce-que-le-post-quantique',
        q: '¿Qué significa «poscuántico» para un gestor de contraseñas?',
        a: 'Significa que el cifrado está diseñado para resistir también a un futuro ordenador cuántico, que rompería los algoritmos de clave pública que se usan hoy (RSA, curvas elípticas).',
        detail: 'Hirzla combina algoritmos clásicos y algoritmos poscuánticos normalizados por el NIST en 2024: ML-KEM (FIPS 203) para establecer las claves y ML-DSA (FIPS 204) para firmar.',
        link: { href: href('postQuantique', 'es'), label: 'El cifrado poscuántico de Hirzla' },
      },
      {
        id: 'enregistrer-maintenant-dechiffrer-plus-tard',
        q: '¿Qué es «recolectar ahora, descifrar después»?',
        a: 'Es el ataque que consiste en copiar hoy datos cifrados para descifrarlos el día en que un ordenador cuántico sea capaz de hacerlo. Una contraseña o un secreto de infraestructura puede conservar su valor durante años: hay que protegerlo desde ya.',
        detail: 'En inglés se habla de <em>harvest now, decrypt later</em>. Es la principal amenaza a la que apunta la criptografía híbrida de Hirzla, en la bóveda, las copias de seguridad y el uso compartido.',
        link: { href: guide('ordinateur-quantique-et-mots-de-passe', 'ordenadores-cuanticos-y-contrasenas'), label: 'Guía: ordenadores cuánticos y contraseñas' },
      },
      {
        id: 'pourquoi-hybride',
        q: '¿Por qué un cifrado «híbrido»?',
        a: 'Porque hay que romper los dos algoritmos para llegar a sus secretos. Si el algoritmo poscuántico, más reciente, revelara una debilidad, el algoritmo clásico seguiría protegiendo; si un ordenador cuántico rompiera el clásico, el poscuántico resistiría.',
        detail: 'Los dos secretos establecidos se combinan mediante HKDF-SHA-512, y una firma solo es válida si las dos firmas se verifican. Es el enfoque que recomienda la ANSSI para la transición poscuántica.',
        link: { href: `${DOCS}/decouvrir/post-quantique/`, label: 'Qué significa híbrido' },
      },
      {
        id: 'quels-algorithmes',
        q: '¿Qué algoritmos usa Hirzla?',
        a: 'ECDH P-384 combinado con ML-KEM-1024 para establecer las claves, ECDSA P-384 combinado con ML-DSA-87 para firmar, AES-256-GCM para cifrar cada secreto y Argon2id para la contraseña maestra.',
        detail: 'A ellos se suman AES-256-KW con relleno (RFC 5649) para envolver las claves, HKDF-SHA-512 (RFC 5869) para derivar, SHA-384 y SHA-512, y SHA3-256 para el registro de auditoría. Cada objeto lleva el identificador de su suite (<code>SuiteId</code>), lo que permite cambiar de algoritmos más adelante.',
        link: { href: href('postQuantique', 'es'), label: 'Tabla completa de los algoritmos' },
      },
      {
        id: 'aes-256-quantique',
        q: '¿Resiste AES-256 a un ordenador cuántico?',
        a: 'Sí, según el estado actual de los conocimientos. El algoritmo de Grover reduce a la mitad la seguridad de una clave simétrica frente a una búsqueda cuántica, lo que deja unos 128 bits para una clave de 256 bits.',
        detail: 'Por eso Hirzla usa claves simétricas de 256 bits en todas partes. Son los algoritmos de clave pública, que sirven para compartir y firmar, los que deben sustituirse o reforzarse con algoritmos poscuánticos.',
        link: { href: `${href('glossaire', 'es')}#aes-256-gcm`, label: 'AES-256-GCM en el glosario' },
      },
      {
        id: 'tout-est-il-post-quantique',
        q: '¿Todo es poscuántico en Hirzla?',
        a: 'No, y se declara: los códigos TOTP, las llaves de acceso (passkeys) y el agente SSH usan los algoritmos clásicos que imponen los sitios y servidores correspondientes. No protegen ningún dato de Hirzla.',
        detail: 'El desbloqueo con Windows Hello o Touch ID también es clásico, de ahí que esté desactivado de forma predeterminada. La conexión TLS con el servidor usa un grupo híbrido (<code>SecP384r1MLKEM1024</code> o <code>X25519MLKEM768</code>); el contenido, por su parte, ya está cifrado de extremo a extremo con ML-KEM-1024 híbrido.',
        link: { href: `${GH}/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md`, label: `Decisión sobre los mecanismos impuestos por terceros ${FR}` },
      },
    ],
  },
  {
    id: 'serveur',
    theme: 'Modo Servidor',
    items: [
      {
        id: 'partage-en-equipe',
        q: '¿Cómo compartir contraseñas en equipo con Hirzla?',
        a: 'Su organización instala un servidor hirzlad, cada persona vincula a él su bóveda y, después, el propietario de un casillero añade miembros con un rol.',
        detail: 'Dar acceso consiste en cifrar la clave del casillero para la persona: un derecho es una clave, no una fila en una base de datos. Retirar a un miembro rota la clave del casillero.',
        link: { href: href('entreprise', 'es'), label: 'Hirzla en la empresa' },
      },
      {
        id: 'roles',
        q: '¿Qué roles se pueden asignar en un casillero compartido?',
        a: 'Cinco roles: propietario (leer, escribir, compartir, gestionar los roles), gestor (leer, escribir, compartir), editor (leer, escribir), lector (leer) y auditor (ver el registro, sin ningún valor de secreto).',
        detail: 'Solo un propietario con más antigüedad puede retirar a un propietario; retirar a un propietario con más antigüedad exige un <strong>quórum</strong> de propietarios, dos de forma predeterminada.',
        link: { href: `${DOCS}/utiliser/partager/`, label: 'Compartir un casillero' },
      },
      {
        id: 'serveur-lit-mes-mots-de-passe',
        q: '¿Puede el servidor leer mis contraseñas?',
        a: 'No. El servidor hirzlad recibe bloques ya cifrados en los equipos y no posee ninguna clave capaz de abrirlos: es un servidor ciego.',
        detail: 'Un administrador del servidor, o un atacante que lo comprometa, no puede leer ningún secreto ni concederse acceso a un casillero. En cambio, el servidor conoce metadatos: identificadores, tamaños con relleno, horas de conexión y secuencia de las operaciones, pero ningún contenido ni ningún nombre de casillero.',
        link: { href: href('serveur', 'es'), label: 'El servidor ciego hirzlad' },
      },
      {
        id: 'administrateur-acces-casiers',
        q: '¿Tiene el administrador del servidor acceso a los casilleros?',
        a: 'No. El administrador gestiona las cuentas y el funcionamiento del servidor, pero no tiene acceso a ningún casillero, y el servidor no puede concederse ningún derecho.',
        detail: 'Un registro de transparencia de claves, en el que solo se añade, detecta una sustitución de clave pública, vistas divergentes o una vuelta a una copia de seguridad antigua. Cada miembro recibe una alerta si se registra un dispositivo desconocido a su nombre.',
        link: { href: `${DOCS}/administrer/comptes/`, label: 'Gestionar las cuentas' },
      },
      {
        id: 'serveur-en-panne',
        q: '¿Qué pasa si el servidor deja de funcionar?',
        a: 'Nadie queda bloqueado. Cada equipo conserva una copia completa y cifrada de sus casilleros y sigue leyendo y escribiendo; los cambios se fusionan automáticamente cuando el servidor vuelve.',
        detail: 'La fusión es determinista: no hay conflictos que resolver a mano.',
        link: { href: `${DOCS}/administrer/exploitation/`, label: 'Operar el servidor' },
      },
      {
        id: 'appareil-perdu',
        q: '¿Cómo revocar un dispositivo perdido o robado?',
        a: 'Desde su dispositivo de certificación, en la lista «Sus dispositivos»: la revocación retira el dispositivo de todos sus casilleros y rota sus claves.',
        detail: 'Desde la versión 2.1.0, el dispositivo revocado borra sus casilleros compartidos en su siguiente conexión. Es una medida cooperativa: un dispositivo que siga sin conexión no la aplica, y la revocación no retira lo que ya se ha leído. La aplicación enumera los secretos que hay que cambiar.',
        link: { href: `${DOCS}/utiliser/rejoindre-un-serveur/`, label: 'Unirse a un servidor y gestionar sus dispositivos' },
      },
      {
        id: 'journal-d-audit',
        q: '¿Qué contiene el registro de auditoría?',
        a: 'Eventos encadenados con SHA3-256 y firmados, que solo contienen identificadores, huellas de claves, direcciones IP, códigos y contadores. Ningún valor de secreto, ningún título, ninguna nota, ninguna dirección de sitio y ningún nombre de usuario.',
        detail: 'Se detecta cualquier supresión, inserción, modificación o truncamiento de una entrada. El registro se exporta en formato CEF por syslog sobre TLS hacia su SIEM, y se verifica sin conexión con <code>hirzla-audit-verify</code>.',
        link: { href: `${GH}/blob/main/docs/evenements.md`, label: `Especificación del registro de auditoría ${FR}` },
      },
      {
        id: 'reseau-isole',
        q: '¿Es Hirzla adecuado para una red aislada?',
        a: 'Sí, es un objetivo de diseño. Hirzla no hace ninguna llamada de red no configurada, el servidor hirzlad se aloja en sus instalaciones y no abre ninguna conexión saliente, y el producto puede aplicar una actualización sin conexión, mediante un paquete firmado.',
        detail: 'El paquete de actualización <code>.hirzla-maj</code> está firmado con la clave híbrida del editor y se verifica antes de aplicarse. Estos paquetes no se publican automáticamente con cada versión: la actualización también se hace instalando el nuevo paquete deb, rpm, MSI o pkg, sin red.',
        link: { href: href('horsLigne', 'es'), label: 'Hirzla sin conexión y en red aislada' },
      },
      {
        id: 'prerequis-serveur',
        q: '¿Qué se necesita para instalar el servidor?',
        a: 'Una máquina Linux x86-64 accesible por dirección IP (puerto 7443 de forma predeterminada), certificados TLS de su autoridad y depositarios para los fragmentos del sello del servidor.',
        detail: 'La administración pasa por un puerto separado, protegido por certificado de cliente. Al arrancar, un quórum de depositarios (por ejemplo, tres) desella el servidor. No se necesita ningún acceso saliente.',
        link: { href: `${DOCS}/administrer/`, label: 'Instalar y administrar el servidor' },
      },
    ],
  },
  {
    id: 'installation',
    theme: 'Instalación',
    items: [
      {
        id: 'avertissement-smartscreen',
        q: '¿Por qué Windows o macOS muestran una advertencia durante la instalación?',
        a: 'Porque los instaladores todavía no llevan firma Authenticode ni de Apple. Windows SmartScreen y macOS Gatekeeper muestran, por tanto, una advertencia en la primera instalación.',
        detail: 'Está prevista una firma Authenticode gratuita de la SignPath Foundation. Mientras tanto, verifique el archivo descargado antes de abrirlo.',
        link: { href: href('codeSigning', 'es'), label: 'Política de firma del código (en inglés)' },
      },
      {
        id: 'verifier-le-telechargement',
        q: '¿Cómo verificar un archivo descargado?',
        a: 'Compare su suma SHA-256 con el archivo SHA256SUMS de la versión y, después, verifique su atestación de procedencia con gh attestation verify.',
        detail: 'Comando: <code>gh attestation verify ARCHIVO --repo Phdhebde/Hirzla</code>. Una vez instalado, el núcleo verifica por sí mismo el manifiesto firmado de los ejecutables y se niega a arrancar si no coincide.',
        link: { href: `${DOCS}/installer/`, label: 'Descargar y verificar' },
      },
      {
        id: 'mises-a-jour',
        q: '¿Cómo actualizar Hirzla?',
        a: 'Instalando la nueva versión encima de la anterior, sin conexión con el paquete de actualización firmado, o desde la aplicación si activa la búsqueda de nuevas versiones, desactivada por defecto.',
        detail: 'Sus bóvedas se conservan. La aplicación solo ejecuta un instalador después de verificar el aviso de versión firmado con la clave del editor y la huella SHA-384 del archivo descargado. Solo la última versión publicada recibe correcciones de seguridad.',
        link: { href: `${DOCS}/installer/mise-a-jour/`, label: 'Actualizar Hirzla' },
      },
      {
        id: 'extension-boutiques',
        q: '¿Por qué la extensión no está en las tiendas de los navegadores?',
        a: 'No está publicada en ellas hasta la fecha: la extensión se instala a mano desde el archivo de la versión y, después, se declara el host nativo que la conecta con el núcleo.',
        detail: 'El archivo <code>hirzla-extension-&lt;version&gt;.zip</code> se publica con cada versión. El procedimiento cubre Firefox, Chrome, Chromium, Edge y Brave.',
        link: { href: `${DOCS}/installer/extension/`, label: 'Instalar la extensión de navegador' },
      },
    ],
  },
  {
    id: 'vie-privee',
    theme: 'Privacidad',
    items: [
      {
        id: 'ou-sont-stockees-mes-donnees',
        q: '¿Dónde se almacenan mis datos?',
        a: 'En su equipo, en un archivo de bóveda cifrado. En modo Servidor, también se conserva una copia cifrada de los casilleros compartidos en el servidor de su organización.',
        detail: 'No se envía ningún dato al editor de Hirzla ni a terceros. Un equipo puede contener hasta 16 bóvedas, cada una abierta por su propio núcleo.',
        link: { href: `${DOCS}/utiliser/plusieurs-coffres/`, label: 'Varias bóvedas en un equipo' },
      },
      {
        id: 'telemetrie',
        q: '¿Hirzla envía telemetría?',
        a: 'No. Hirzla no envía telemetría, ni estadísticas de uso, ni informes de fallos, y no abre ninguna conexión que usted no haya configurado.',
        link: { href: href('confidentialite', 'es'), label: 'Privacidad' },
      },
      {
        id: 'editeur-acces-donnees',
        q: '¿Puede el editor de Hirzla acceder a mis contraseñas?',
        a: 'No. El editor no opera ningún servicio en línea: no recibe ni sus bóvedas, ni sus claves, ni ninguna información sobre su uso.',
        detail: 'En modo Servidor, el servidor pertenece a su organización y sigue siendo ciego: no posee ninguna clave capaz de abrir un secreto.',
        link: { href: href('securite', 'es'), label: 'La seguridad de Hirzla' },
      },
      {
        id: 'le-site-me-suit-il',
        q: '¿Me rastrea el sitio hirzla.fr?',
        a: 'No. Este sitio no instala ninguna cookie y no carga ningún recurso de terceros: ni fuentes, ni imágenes, ni scripts procedentes de otro dominio.',
        link: { href: href('confidentialite', 'es'), label: 'Política de privacidad del sitio' },
      },
    ],
  },
  {
    id: 'licence',
    theme: 'Licencia y precio',
    items: [
      {
        id: 'agpl-pour-une-entreprise',
        q: '¿Qué significa la licencia AGPL para una empresa?',
        a: 'Puede usar, estudiar, modificar y redistribuir Hirzla gratuitamente, también con fines profesionales. A cambio, si distribuye Hirzla, o si hay usuarios que utilizan a través de la red una versión que usted ha modificado, debe ofrecerles el código fuente correspondiente.',
        detail: `Es el artículo 13 de la AGPL lo que la distingue de la GPL. Este resumen no constituye asesoramiento jurídico; el texto que da fe es <a href="${GH}/blob/main/LICENSE">LICENSE</a>.`,
        link: { href: href('licence', 'es'), label: 'La licencia de Hirzla explicada' },
      },
      {
        id: 'deployer-en-interne',
        q: '¿Puedo desplegar Hirzla en mi organización sin trámites?',
        a: 'Sí, con la versión oficial sin modificar: usarla internamente, servidor hirzlad incluido, no exige ningún trámite. Sus archivos de configuración, roles y políticas no son modificaciones del programa.',
        detail: 'Si modifica el programa y sus empleados lo usan a través de la red, ofrézcales el código fuente de su versión: basta con un repositorio interno. Si ofrece una versión modificada a terceros, publique su código fuente con la AGPL.',
        link: { href: `${GH}/blob/main/LICENSING.md`, label: `LICENSING.md: desplegar hirzlad en su organización ${FR}` },
      },
      {
        id: 'licence-commerciale',
        q: '¿Existe una licencia comercial o una oferta de pago?',
        a: 'No. Desde el 2026-12-12, Hirzla se distribuye únicamente con la licencia AGPL-3.0-or-later, la misma para todos, de forma gratuita; la antigua opción de licencia particular se ha retirado.',
        detail: `Esta decisión se explica en el <a href="${GH}/blob/main/docs/adr/0095-licence-agpl-seule.md">ADR 0095</a> ${FR}. También hace que el proyecto pueda optar a la firma gratuita de los instaladores de Windows por parte de la SignPath Foundation.`,
        link: { href: href('licence', 'es'), label: 'Licencia y precio' },
      },
      {
        id: 'contribuer',
        q: '¿Cómo contribuir a Hirzla?',
        a: 'Mediante una solicitud de fusión (pull request) en GitHub, después de firmar el acuerdo de contribución (CLA) que propone CLA Assistant y de añadir una línea Signed-off-by a cada commit.',
        detail: 'Usted conserva la titularidad de sus derechos de autor: concede una licencia, no cede nada. Si contribuye por cuenta de un empleador, asegúrese de que se lo permite.',
        link: { href: `${GH}/blob/main/CONTRIBUTING.md`, label: `Guía de contribución ${FR}` },
      },
      {
        id: 'nom-et-logo',
        q: '¿Puedo redistribuir Hirzla con su nombre?',
        a: 'Puede redistribuir Hirzla sin modificar con sus avisos de licencia. Una versión derivada distribuida por un tercero lleva otro nombre, salvo acuerdo del editor.',
        detail: 'La licencia no concede ningún derecho sobre el nombre «Hirzla», su logotipo ni su identidad visual, como permite la AGPL (artículo 7 e).',
        link: { href: href('licence', 'es'), label: 'Licencia y marca' },
      },
    ],
  },
];
