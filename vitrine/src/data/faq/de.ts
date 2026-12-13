/**
 * Frequently asked questions of the showcase, in German (/de/faq/). Translation of fr.ts:
 * same themes, same ids (anchors /de/faq/#<id>), same facts and the same reservations.
 *
 * `link.href` keeps the French showcase paths of fr.ts ('/licence/', '/guides/<id>/'): the
 * German page maps them to their German version when it exists. Documentation links are
 * full URLs starting with https://docs.hirzla.fr/, rewritten by the page with `docs()`.
 * Links to French-only resources (specifications, ADR) say so: „(auf Französisch)“.
 *
 * Vocabulary: docs/traduction.md. Formal address (Sie). Checked against fr.ts of 2026-12-12.
 */
import type { FaqTheme } from './types';

const DOCS = 'https://docs.hirzla.fr';
const GH = 'https://github.com/Phdhebde/Hirzla';

export const FAQ: FaqTheme[] = [
  {
    id: 'choisir',
    theme: 'Auswahl',
    items: [
      {
        id: 'qu-est-ce-que-hirzla',
        q: 'Was ist Hirzla?',
        a: 'Hirzla ist ein freier und kostenloser Passwort-Manager für Windows, macOS und Linux, der Ihre Geheimnisse auf Ihrem Rechner mit hybrider klassischer und Post-Quanten-Kryptografie verschlüsselt. Er funktioniert eigenständig, ohne Konto und ohne Server, oder verbunden mit einem selbst gehosteten Server, der kein Geheimnis lesen kann.',
        detail: 'Er speichert Passwörter, Notizen, TOTP-Codes, Passkeys, SSH- und RDP-Verbindungen sowie Dateianhänge in Schließfächern. Der einzige Prozess, der die Schlüssel besitzt, ist der <strong>Kern</strong> <code>hirzla-core</code>; die Anwendung, die Browsererweiterung und die Befehlszeile erhalten nur das angeforderte Geheimnis.',
        link: { href: `${DOCS}/decouvrir/`, label: 'Hirzla in der Dokumentation kennenlernen' },
      },
      {
        id: 'hirzla-est-il-gratuit',
        q: 'Ist Hirzla kostenlos?',
        a: 'Ja. Hirzla ist für alle kostenlos, für Privatpersonen, Unternehmen und Behörden, ohne Abonnement, ohne Konto und ohne kostenpflichtige Version.',
        detail: 'Auch der Server <code>hirzlad</code>, die Erweiterung und die Befehlszeile sind kostenlos. Es gibt keine „Enterprise“-Edition mit vorbehaltenen Funktionen.',
        link: { href: '/licence/', label: 'Lizenz und Nutzungsbedingungen' },
      },
      {
        id: 'hirzla-est-il-open-source',
        q: 'Ist Hirzla Open Source?',
        a: 'Ja. Der gesamte Code von Hirzla, Anwendung, Kern, Server, Erweiterung und Befehlszeile, ist auf GitHub unter der freien Lizenz AGPL-3.0-or-later veröffentlicht.',
        detail: `Die Spezifikationen des Tresorformats, des Synchronisierungsprotokolls und der Kryptografie sind im selben Repository veröffentlicht, zusammen mit dem <a href="${GH}/blob/main/docs/modele-de-menace.md">Bedrohungsmodell</a> (auf Französisch) und den Architekturentscheidungen.`,
        link: { href: '/gestionnaire-de-mots-de-passe-open-source/', label: 'Ein Open-Source-Passwort-Manager' },
      },
      {
        id: 'systemes-pris-en-charge',
        q: 'Auf welchen Systemen läuft Hirzla?',
        a: 'Die Anwendung läuft unter Windows 10 und 11 (x64), macOS 11 und neuer auf Macs mit Apple-Chip sowie Linux x86-64 mit deb- und rpm-Paketen. Der Server hirzlad läuft unter Linux x86-64.',
        detail: 'Die Erweiterung funktioniert mit Firefox 128 und neuer sowie mit Chromium-Browsern: Chrome, Edge, Brave. Die Befehlszeile <code>hirzla</code> wird für alle drei Systeme bereitgestellt. Die Seite jeder Version listet die tatsächlich veröffentlichten Dateien auf.',
        link: { href: '/telecharger/', label: 'Hirzla herunterladen' },
      },
      {
        id: 'mac-intel',
        q: 'Läuft Hirzla auf einem Mac mit Intel-Prozessor?',
        a: 'Nein. Das einzige veröffentlichte macOS-Installationspaket, Hirzla_<version>_aarch64.pkg, ist für Macs mit Apple-Chip (M1 und neuer) bestimmt.',
        detail: 'Die Installation erfolgt über dieses Paket oder über Homebrew: <code>brew tap hirzla/hirzla</code>, <code>brew trust hirzla/hirzla</code>, dann <code>brew install --cask hirzla</code>.',
        link: { href: `${DOCS}/installer/macos/`, label: 'Hirzla unter macOS installieren' },
      },
      {
        id: 'applications-mobiles',
        q: 'Gibt es eine App für Android oder das iPhone?',
        a: 'Noch nicht. Die Apps für Android und iOS sind in Entwicklung und noch nicht veröffentlicht: Es ist weder eine Datei noch ein Store-Eintrag verfügbar.',
        detail: 'Hirzla bietet auch keine Weboberfläche an. Derzeit wird es auf dem Computer genutzt, mit der Anwendung, der Browsererweiterung oder der Befehlszeile.',
        link: { href: '/comparatif/', label: 'Vergleich mit anderen Passwort-Managern' },
      },
      {
        id: 'faut-il-internet',
        q: 'Braucht Hirzla eine Internetverbindung?',
        a: 'Nein. Hirzla lässt sich auf einem Rechner ohne Netzwerk installieren, nutzen und aktualisieren und öffnet keine Verbindung, die Sie nicht konfiguriert haben.',
        detail: 'Der Server-Modus verbindet sich nur mit dem Server Ihrer Organisation. Die Desktop-Anwendung kann nach neuen Versionen suchen, doch diese Funktion ist standardmäßig deaktiviert: Nichts verlässt den Rechner, solange Sie oder Ihre Organisation sie nicht aktivieren.',
        link: { href: '/hors-ligne/', label: 'Ein Offline-Passwort-Manager' },
      },
      {
        id: 'faut-il-un-compte',
        q: 'Muss ich ein Konto anlegen?',
        a: 'Nein. Im Self-Modus gibt es weder Konto noch Server: Ihr Tresor ist eine verschlüsselte Datei auf Ihrem Rechner.',
        detail: 'Im Server-Modus legt der Administrator Ihrer Organisation Ihr Konto auf dem Server der Organisation an. Beim Herausgeber von Hirzla wird niemals ein Konto angelegt.',
        link: { href: `${DOCS}/decouvrir/modes/`, label: 'Self-Modus und Server-Modus' },
      },
      {
        id: 'difference-keepass',
        q: 'Was ist der Unterschied zu KeePass oder KeePassXC?',
        a: 'Wie KeePass ist Hirzla frei, kostenlos und führt einen lokalen Tresor, der offline nutzbar ist. Hinzu kommen hybride Post-Quanten-Kryptografie, ein isolierter Kern, der als Einziger die Schlüssel hält, und ein Server-Modus, um Schließfächer mit Rollen und einem Audit-Protokoll zu teilen.',
        detail: 'Hirzla importiert KeePass- und KeePassXC-Datenbanken im Format KDBX 3.1 und 4 direkt. KeePass hat seine lange Geschichte, zahlreiche Plug-ins und seine mobilen Portierungen für sich.',
        link: { href: '/alternative-keepass/', label: 'Hirzla als KeePass-Alternative' },
      },
      {
        id: 'difference-bitwarden',
        q: 'Was ist der Unterschied zu Bitwarden oder Vaultwarden?',
        a: 'Wie Bitwarden bietet Hirzla einen selbst hostbaren Server und das Teilen im Team. Hirzla funktioniert aber auch ganz ohne Server, verschlüsselt Ende-zu-Ende hybrid und postquantensicher und knüpft Rechte an Schlüssel: Der Server kann keinen Zugriff gewähren.',
        detail: 'Bitwarden hat veröffentlichte Mobil-Apps, eine Weboberfläche, Erweiterungen in den Stores und veröffentlichte externe Audits für sich, die Hirzla bislang nicht hat.',
        link: { href: '/comparatif/', label: 'Ausführlicher Vergleich' },
      },
      {
        id: 'importer-depuis-un-autre-gestionnaire',
        q: 'Kann ich meine Passwörter aus einem anderen Passwort-Manager importieren?',
        a: 'Ja. Hirzla importiert eine KeePass- oder KeePassXC-Datenbank im Format KDBX 3.1 oder 4 direkt sowie die CSV-Exporte von KeePass, KeePassXC, Bitwarden, Firefox und Chrome.',
        detail: 'Die KDBX-Datenbank wird im Kern entschlüsselt, ohne Zwischendatei. Ein CSV-Export hingegen hinterlässt eine unverschlüsselte Datei auf der Festplatte: Löschen Sie sie nach dem Import.',
        link: { href: '/guides/migrer-vers-hirzla/', label: 'Ratgeber: zu Hirzla wechseln' },
      },
      {
        id: 'totp-et-cles-d-acces',
        q: 'Unterstützt Hirzla TOTP-Codes und Passkeys?',
        a: 'Ja. Hirzla erzeugt TOTP-Codes für die Zwei-Faktor-Authentifizierung, und seine Erweiterung erstellt und nutzt WebAuthn-Passkeys, deren privater Schlüssel den Kern nie verlässt.',
        detail: 'Der Modus „Passkeys“ der Erweiterung ist standardmäßig deaktiviert; einmal aktiviert, wird jede Erstellung oder Anmeldung in einem Hirzla-Fenster bestätigt. Aus KeePass importierte TOTP werden übernommen.',
        link: { href: '/guides/totp-et-passkeys/', label: 'Ratgeber: TOTP und Passkeys' },
      },
    ],
  },
  {
    id: 'securite',
    theme: 'Sicherheit',
    items: [
      {
        id: 'mot-de-passe-maitre-oublie',
        q: 'Was passiert, wenn ich mein Master-Passwort vergesse?',
        a: 'Niemand kann es zurücksetzen, denn es ist nirgends gespeichert. Sie öffnen Ihren Tresor mit Ihrem Wiederherstellungskit, falls Sie eines erstellt haben; ohne Master-Passwort und ohne Kit ist der Tresor endgültig unlesbar.',
        detail: 'Das Wiederherstellungskit teilt einen Notfallschlüssel in Anteile auf (Shamir’s Secret Sharing): Sie legen fest, wie viele Anteile genügen, zum Beispiel drei von fünf, und vertrauen sie Personen Ihres Vertrauens an. Ein hinzugefügter FIDO2-Schlüssel oder Windows Hello öffnet den Tresor ebenfalls, ersetzt das Kit aber nicht.',
        link: { href: `${DOCS}/utiliser/recouvrement/`, label: 'Sicherung und Wiederherstellung' },
      },
      {
        id: 'certifie-anssi',
        q: 'Ist Hirzla von der ANSSI zertifiziert?',
        a: 'Nein. Hirzla ist nach den Empfehlungen der ANSSI (die französische Cybersicherheitsbehörde) entwickelt. Bislang weder zertifiziert noch qualifiziert.',
        detail: 'Eine Unterlage für die Sicherheitsbewertung CSPN ist in Vorbereitung: Das ist ein Ziel, kein Ergebnis. Hirzla beansprucht die Konformität mit keinem Regelwerk.',
        link: { href: '/securite/', label: 'Die Sicherheit von Hirzla' },
      },
      {
        id: 'audite',
        q: 'Wurde Hirzla auditiert?',
        a: 'Noch nicht von einer unabhängigen dritten Stelle. Code, Spezifikationen und Bedrohungsmodell sind öffentlich, damit sie überprüft werden können.',
        detail: 'Die Primitive werden mit den offiziellen Testvektoren (NIST ACVP und CAVP, Wycheproof, RFC 9106), durch Kreuztests mit RustCrypto und durch siebzehn Fuzzing-Ziele geprüft.',
        link: { href: '/securite/', label: 'Was geprüft wird, und wie' },
      },
      {
        id: 'cryptographie-maison',
        q: 'Verwendet Hirzla selbst entwickelte Kryptografie?',
        a: 'Nein. Hirzla implementiert selbst keinen kryptografischen Algorithmus: Es setzt die Primitive anerkannter Bibliotheken zusammen, AWS-LC (über aws-lc-rs) und RustCrypto.',
        detail: 'Argon2id stammt aus der RustCrypto-Bibliothek <code>argon2</code>, das Shamir-Verfahren aus <code>vsss-rs</code>. Die Einzelheiten stehen in <a href="https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md">docs/crypto.md</a> (auf Französisch).',
        link: { href: '/post-quantique/', label: 'Die Kryptografie von Hirzla' },
      },
      {
        id: 'windows-hello-touch-id-fido2',
        q: 'Kann ich Hirzla mit Windows Hello, Touch ID oder einem FIDO2-Schlüssel entsperren?',
        a: 'Ja, seit Version 1.1.0. Ein FIDO2-Sicherheitsschlüssel mit hmac-secret-Unterstützung lässt sich direkt hinzufügen; Windows Hello und Touch ID sind standardmäßig deaktiviert und werden nach einem Warnhinweis freigegeben.',
        detail: 'Windows Hello und Touch ID beruhen auf klassischer Kryptografie: Ein Angreifer, der später über einen Quantencomputer verfügt, könnte eine heute angefertigte Kopie des Tresors öffnen. FIDO2-Schlüssel haben dieses Risiko nicht. Das Master-Passwort bleibt immer gültig.',
        link: { href: `${DOCS}/utiliser/deverrouillage/`, label: 'Mit Windows Hello, Touch ID oder einem Sicherheitsschlüssel entsperren' },
      },
      {
        id: 'extension-navigateur-sure',
        q: 'Kann die Browsererweiterung meine Passwörter auf einer gefälschten Website ausfüllen?',
        a: 'Nein. Die Erweiterung füllt Zugangsdaten nur auf genau dem Ursprung aus, der mit ihnen gespeichert wurde, über https, und nur, wenn Sie es verlangen.',
        detail: 'Der Kern, nicht die Erweiterung, vergleicht den Ursprung: Eine ähnliche Domain oder eine Adresse mit <code>http</code> erhält nichts. Das Ausfüllen wird per Klick auf das Symbol oder mit <code>Alt+Umschalt+H</code> ausgelöst. Die Erweiterung speichert kein Geheimnis und öffnet nie den Tresor.',
        link: { href: `${DOCS}/installer/extension/`, label: 'Die Browsererweiterung installieren' },
      },
      {
        id: 'ou-sont-les-cles',
        q: 'Wo werden die Verschlüsselungsschlüssel aufbewahrt?',
        a: 'Nur im Kern hirzla-core, einem von der Oberfläche getrennten Prozess. Die Anwendung, die Erweiterung und die Befehlszeile erhalten nur das angeforderte Geheimnis, über einen authentifizierten lokalen Kanal.',
        detail: 'Der Kern prüft die Signatur jedes Clients, bevor er ihm antwortet, und jeder Client prüft den Kern. Der Tresor sperrt sich nach Inaktivität, beim Ruhezustand und beim Sperren der Sitzung; die Zwischenablage wird nach dem Kopieren geleert.',
        link: { href: `${DOCS}/decouvrir/fonctionnement/`, label: 'Wie Hirzla funktioniert' },
      },
      {
        id: 'signaler-une-vulnerabilite',
        q: 'Wie melde ich eine Sicherheitslücke?',
        a: 'Über die private Sicherheitsmeldung von GitHub, nie über ein öffentliches Ticket. Geben Sie die Version, das System, die Schritte zur Reproduktion und die geschätzten Auswirkungen an.',
        detail: 'Die Eingangsbestätigung wird innerhalb von 3 Werktagen versandt. Nur die zuletzt veröffentlichte Version erhält Sicherheitskorrekturen: Prüfen Sie das Problem mit dieser Version, bevor Sie es melden.',
        link: { href: '/securite/signaler/', label: 'Eine Sicherheitslücke melden' },
      },
    ],
  },
  {
    id: 'post-quantique',
    theme: 'Post-Quanten-Kryptografie',
    items: [
      {
        id: 'qu-est-ce-que-le-post-quantique',
        q: 'Was bedeutet „postquantensicher“ bei einem Passwort-Manager?',
        a: 'Es bedeutet, dass die Verschlüsselung darauf ausgelegt ist, auch einem künftigen Quantencomputer standzuhalten, der die heute verwendeten Public-Key-Algorithmen (RSA, elliptische Kurven) brechen würde.',
        detail: 'Hirzla kombiniert klassische Algorithmen mit Post-Quanten-Algorithmen, die das NIST 2024 standardisiert hat: ML-KEM (FIPS 203) zur Schlüsselvereinbarung und ML-DSA (FIPS 204) zum Signieren.',
        link: { href: '/post-quantique/', label: 'Die Post-Quanten-Verschlüsselung von Hirzla' },
      },
      {
        id: 'enregistrer-maintenant-dechiffrer-plus-tard',
        q: 'Was bedeutet „Jetzt speichern, später entschlüsseln“?',
        a: 'Das ist der Angriff, bei dem heute verschlüsselte Daten kopiert werden, um sie an dem Tag zu entschlüsseln, an dem ein Quantencomputer dazu in der Lage ist. Ein Passwort oder ein Infrastrukturgeheimnis kann seinen Wert über Jahre behalten: Es muss schon jetzt geschützt werden.',
        detail: 'Im Englischen spricht man von <em>harvest now, decrypt later</em>. Das ist die Hauptbedrohung, gegen die sich die hybride Kryptografie von Hirzla richtet, beim Tresor, bei den Sicherungen und beim Teilen.',
        link: { href: '/guides/ordinateur-quantique-et-mots-de-passe/', label: 'Ratgeber: Quantencomputer und Passwörter' },
      },
      {
        id: 'pourquoi-hybride',
        q: 'Warum eine „hybride“ Verschlüsselung?',
        a: 'Weil beide Algorithmen gebrochen werden müssen, um an Ihre Geheimnisse zu gelangen. Würde der neuere Post-Quanten-Algorithmus eine Schwäche offenbaren, schützte der klassische Algorithmus weiterhin; würde ein Quantencomputer den klassischen brechen, hielte der Post-Quanten-Algorithmus stand.',
        detail: 'Die beiden vereinbarten Geheimnisse werden mit HKDF-SHA-512 kombiniert, und eine Signatur ist nur gültig, wenn beide Signaturen verifiziert werden. Das ist der Ansatz, den die ANSSI für den Übergang zur Post-Quanten-Kryptografie empfiehlt.',
        link: { href: `${DOCS}/decouvrir/post-quantique/`, label: 'Was hybrid bedeutet' },
      },
      {
        id: 'quels-algorithmes',
        q: 'Welche Algorithmen verwendet Hirzla?',
        a: 'ECDH P-384 kombiniert mit ML-KEM-1024 zur Schlüsselvereinbarung, ECDSA P-384 kombiniert mit ML-DSA-87 zum Signieren, AES-256-GCM zur Verschlüsselung jedes Geheimnisses und Argon2id für das Master-Passwort.',
        detail: 'Hinzu kommen AES-256-KW mit Padding (RFC 5649) zum Einhüllen der Schlüssel, HKDF-SHA-512 (RFC 5869) zur Ableitung, SHA-384 und SHA-512 sowie SHA3-256 für das Audit-Protokoll. Jedes Objekt trägt die Kennung seiner Suite (<code>SuiteId</code>), sodass die Algorithmen später gewechselt werden können.',
        link: { href: '/post-quantique/', label: 'Vollständige Tabelle der Algorithmen' },
      },
      {
        id: 'aes-256-quantique',
        q: 'Hält AES-256 einem Quantencomputer stand?',
        a: 'Ja, nach dem Stand der Erkenntnisse. Der Grover-Algorithmus halbiert die Sicherheit eines symmetrischen Schlüssels gegenüber einer Quantensuche, sodass bei einem 256-Bit-Schlüssel etwa 128 Bit bleiben.',
        detail: 'Deshalb verwendet Hirzla überall symmetrische Schlüssel mit 256 Bit. Es sind die Public-Key-Algorithmen, die zum Teilen und Signieren dienen, die durch Post-Quanten-Algorithmen ersetzt oder ergänzt werden müssen.',
        link: { href: '/glossaire/#aes-256-gcm', label: 'AES-256-GCM im Glossar' },
      },
      {
        id: 'tout-est-il-post-quantique',
        q: 'Ist in Hirzla alles postquantensicher?',
        a: 'Nein, und das wird offengelegt: TOTP-Codes, Passkeys und der SSH-Agent verwenden die klassischen Algorithmen, die die jeweiligen Websites und Server vorgeben. Sie schützen keine Daten von Hirzla.',
        detail: 'Auch das Entsperren mit Windows Hello oder Touch ID ist klassisch, daher ist es standardmäßig deaktiviert. Die TLS-Verbindung zum Server nutzt eine hybride Gruppe (<code>SecP384r1MLKEM1024</code> oder <code>X25519MLKEM768</code>); der Inhalt selbst ist bereits Ende-zu-Ende mit hybridem ML-KEM-1024 verschlüsselt.',
        link: { href: `${GH}/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md`, label: 'Entscheidung zu von Dritten vorgegebenen Verfahren (auf Französisch)' },
      },
    ],
  },
  {
    id: 'serveur',
    theme: 'Server-Modus',
    items: [
      {
        id: 'partage-en-equipe',
        q: 'Wie teile ich Passwörter im Team mit Hirzla?',
        a: 'Ihre Organisation installiert einen hirzlad-Server, jede Person verbindet ihren Tresor damit, und der Eigentümer eines Schließfachs fügt dann Mitglieder mit einer Rolle hinzu.',
        detail: 'Zugriff gewähren heißt, den Schlüssel des Schließfachs für die Person zu verschlüsseln: Ein Recht ist ein Schlüssel, keine Zeile in einer Datenbank. Wird ein Mitglied entfernt, wird der Schlüssel des Schließfachs erneuert.',
        link: { href: '/entreprise/', label: 'Hirzla im Unternehmen' },
      },
      {
        id: 'roles',
        q: 'Welche Rollen lassen sich in einem geteilten Schließfach vergeben?',
        a: 'Fünf Rollen: Eigentümer (lesen, schreiben, teilen, Rollen verwalten), Verwalter (lesen, schreiben, teilen), Bearbeiter (lesen, schreiben), Leser (lesen) und Prüfer (das Protokoll einsehen, ohne jeden Geheimniswert).',
        detail: 'Nur ein Eigentümer mit höherem Dienstalter kann einen Eigentümer entfernen; einen Eigentümer mit höherem Dienstalter zu entfernen, erfordert ein <strong>Quorum</strong> von Eigentümern, standardmäßig zwei.',
        link: { href: `${DOCS}/utiliser/partager/`, label: 'Ein Schließfach teilen' },
      },
      {
        id: 'serveur-lit-mes-mots-de-passe',
        q: 'Kann der Server meine Passwörter lesen?',
        a: 'Nein. Der Server hirzlad erhält Blöcke, die bereits auf den Rechnern verschlüsselt wurden, und besitzt keinen Schlüssel, der sie öffnen könnte: Er ist ein blinder Server.',
        detail: 'Ein Administrator des Servers oder ein Angreifer, der ihn kompromittiert, kann weder ein Geheimnis lesen noch sich Zugriff auf ein Schließfach verschaffen. Der Server kennt dagegen Metadaten: Kennungen, aufgefüllte Größen, Verbindungszeiten und die Abfolge der Operationen, aber keinen Inhalt und keinen Schließfachnamen.',
        link: { href: '/serveur/', label: 'Der blinde Server hirzlad' },
      },
      {
        id: 'administrateur-acces-casiers',
        q: 'Hat der Server-Administrator Zugriff auf die Schließfächer?',
        a: 'Nein. Der Administrator verwaltet die Konten und den Betrieb des Servers, hat aber auf kein Schließfach Zugriff, und der Server kann sich selbst kein Recht gewähren.',
        detail: 'Ein Transparenzprotokoll der Schlüssel, das nur Anfügungen erlaubt, erkennt den Austausch eines öffentlichen Schlüssels, abweichende Ansichten oder die Rückkehr zu einer alten Sicherung. Jedes Mitglied wird gewarnt, wenn ein unbekanntes Gerät auf seinen Namen registriert wird.',
        link: { href: `${DOCS}/administrer/comptes/`, label: 'Konten verwalten' },
      },
      {
        id: 'serveur-en-panne',
        q: 'Was passiert, wenn der Server ausfällt?',
        a: 'Niemand wird blockiert. Jeder Rechner behält eine vollständige, verschlüsselte Kopie seiner Schließfächer und kann weiter lesen und schreiben; die Änderungen werden automatisch zusammengeführt, sobald der Server zurück ist.',
        detail: 'Die Zusammenführung ist deterministisch: Es gibt keinen Konflikt, der von Hand gelöst werden müsste.',
        link: { href: `${DOCS}/administrer/exploitation/`, label: 'Den Server betreiben' },
      },
      {
        id: 'appareil-perdu',
        q: 'Wie widerrufe ich ein verlorenes oder gestohlenes Gerät?',
        a: 'Von Ihrem Zertifizierungsgerät aus, in der Liste „Ihre Geräte“: Der Widerruf entfernt das Gerät aus allen seinen Schließfächern und erneuert deren Schlüssel.',
        detail: 'Seit Version 2.1.0 löscht das widerrufene Gerät seine geteilten Schließfächer bei seiner nächsten Verbindung. Das ist eine kooperative Maßnahme: Ein Gerät, das offline bleibt, wendet sie nicht an, und der Widerruf nimmt nicht zurück, was bereits gelesen wurde. Die Anwendung listet die Geheimnisse auf, die geändert werden sollten.',
        link: { href: `${DOCS}/utiliser/rejoindre-un-serveur/`, label: 'Einem Server beitreten und die eigenen Geräte verwalten' },
      },
      {
        id: 'journal-d-audit',
        q: 'Was enthält das Audit-Protokoll?',
        a: 'Mit SHA3-256 verkettete und signierte Ereignisse, die nur Kennungen, Schlüssel-Fingerabdrücke, IP-Adressen, Codes und Zähler enthalten. Keinen Geheimniswert, keinen Titel, keine Notiz, keine Website-Adresse und keinen Benutzernamen.',
        detail: 'Das Löschen, Einfügen, Ändern oder Abschneiden eines Eintrags wird erkannt. Das Protokoll wird im CEF-Format per Syslog über TLS an Ihr SIEM exportiert und lässt sich offline mit <code>hirzla-audit-verify</code> prüfen.',
        link: { href: `${GH}/blob/main/docs/evenements.md`, label: 'Spezifikation des Audit-Protokolls (auf Französisch)' },
      },
      {
        id: 'reseau-isole',
        q: 'Eignet sich Hirzla für ein isoliertes Netzwerk?',
        a: 'Ja, das ist ein Entwurfsziel. Hirzla führt keinen nicht konfigurierten Netzwerkaufruf aus, der Server hirzlad wird vor Ort gehostet und öffnet keine ausgehende Verbindung, und das Produkt kann ein Update offline über ein signiertes Paket einspielen.',
        detail: 'Das Aktualisierungspaket <code>.hirzla-maj</code> ist mit dem hybriden Schlüssel des Herausgebers signiert und wird vor dem Einspielen geprüft. Diese Pakete werden nicht automatisch mit jeder Version veröffentlicht: Das Update gelingt auch durch Installation des neuen deb-, rpm-, MSI- oder pkg-Pakets, ohne Netzwerk.',
        link: { href: '/hors-ligne/', label: 'Hirzla offline und im isolierten Netzwerk' },
      },
      {
        id: 'prerequis-serveur',
        q: 'Was braucht man, um den Server zu installieren?',
        a: 'Einen Linux-Rechner x86-64, der per IP-Adresse erreichbar ist (standardmäßig Port 7443), TLS-Zertifikate Ihrer Zertifizierungsstelle und Treuhänder für die Anteile des Server-Siegels.',
        detail: 'Die Administration läuft über einen eigenen Port, geschützt durch ein Client-Zertifikat. Beim Start entsiegelt ein Quorum von Treuhändern (zum Beispiel drei) den Server. Es ist kein ausgehender Zugriff nötig.',
        link: { href: `${DOCS}/administrer/`, label: 'Den Server installieren und verwalten' },
      },
    ],
  },
  {
    id: 'installation',
    theme: 'Installation',
    items: [
      {
        id: 'avertissement-smartscreen',
        q: 'Warum zeigen Windows oder macOS bei der Installation eine Warnung an?',
        a: 'Weil die Installationsprogramme noch keine Authenticode- oder Apple-Signatur tragen. Windows SmartScreen und macOS Gatekeeper warnen daher bei der ersten Installation.',
        detail: 'Eine kostenlose Authenticode-Signatur durch die SignPath Foundation ist geplant. Prüfen Sie bis dahin die heruntergeladene Datei, bevor Sie sie öffnen.',
        link: { href: '/code-signing-policy/', label: 'Richtlinie zur Codesignatur (auf Englisch)' },
      },
      {
        id: 'verifier-le-telechargement',
        q: 'Wie prüfe ich eine heruntergeladene Datei?',
        a: 'Vergleichen Sie ihre SHA-256-Prüfsumme mit der Datei SHA256SUMS der Version und prüfen Sie dann ihre Herkunftsbestätigung mit gh attestation verify.',
        detail: 'Befehl: <code>gh attestation verify DATEI --repo Phdhebde/Hirzla</code>. Nach der Installation prüft der Kern selbst das signierte Manifest der ausführbaren Dateien und verweigert den Start, wenn es nicht übereinstimmt.',
        link: { href: `${DOCS}/installer/`, label: 'Herunterladen und prüfen' },
      },
      {
        id: 'mises-a-jour',
        q: 'Wie aktualisiere ich Hirzla?',
        a: 'Indem Sie die neue Version über die alte installieren, offline mit dem signierten Aktualisierungspaket oder aus der Anwendung heraus, wenn Sie die standardmäßig deaktivierte Suche nach neuen Versionen aktivieren.',
        detail: 'Ihre Tresore bleiben erhalten. Die Anwendung startet ein Installationsprogramm erst, nachdem sie die mit dem Herausgeberschlüssel signierte Versionsmitteilung und den SHA-384-Fingerabdruck der heruntergeladenen Datei geprüft hat. Nur die zuletzt veröffentlichte Version erhält Sicherheitskorrekturen.',
        link: { href: `${DOCS}/installer/mise-a-jour/`, label: 'Hirzla aktualisieren' },
      },
      {
        id: 'extension-boutiques',
        q: 'Warum ist die Erweiterung nicht in den Browser-Stores?',
        a: 'Sie ist dort bislang nicht veröffentlicht: Die Erweiterung wird von Hand aus der Datei der Version installiert, dann wird der native Host registriert, der sie mit dem Kern verbindet.',
        detail: 'Die Datei <code>hirzla-extension-&lt;version&gt;.zip</code> wird mit jeder Version veröffentlicht. Die Anleitung deckt Firefox, Chrome, Chromium, Edge und Brave ab.',
        link: { href: `${DOCS}/installer/extension/`, label: 'Die Browsererweiterung installieren' },
      },
    ],
  },
  {
    id: 'vie-privee',
    theme: 'Datenschutz',
    items: [
      {
        id: 'ou-sont-stockees-mes-donnees',
        q: 'Wo werden meine Daten gespeichert?',
        a: 'Auf Ihrem Rechner, in einer verschlüsselten Tresordatei. Im Server-Modus wird zusätzlich eine verschlüsselte Kopie der geteilten Schließfächer auf dem Server Ihrer Organisation aufbewahrt.',
        detail: 'Es werden keine Daten an den Herausgeber von Hirzla oder an Dritte gesendet. Ein Rechner kann bis zu 16 Tresore führen, jeder von seinem eigenen Kern geöffnet.',
        link: { href: `${DOCS}/utiliser/plusieurs-coffres/`, label: 'Mehrere Tresore auf einem Rechner' },
      },
      {
        id: 'telemetrie',
        q: 'Sendet Hirzla Telemetriedaten?',
        a: 'Nein. Hirzla sendet keine Telemetrie, keine Nutzungsstatistiken und keine Absturzberichte und öffnet keine Verbindung, die Sie nicht konfiguriert haben.',
        link: { href: '/confidentialite/', label: 'Datenschutz' },
      },
      {
        id: 'editeur-acces-donnees',
        q: 'Kann der Herausgeber von Hirzla auf meine Passwörter zugreifen?',
        a: 'Nein. Der Herausgeber betreibt keinen Onlinedienst: Er erhält weder Ihre Tresore noch Ihre Schlüssel noch irgendeine Information über Ihre Nutzung.',
        detail: 'Im Server-Modus gehört der Server Ihrer Organisation und bleibt blind: Er besitzt keinen Schlüssel, der ein Geheimnis öffnen könnte.',
        link: { href: '/securite/', label: 'Die Sicherheit von Hirzla' },
      },
      {
        id: 'le-site-me-suit-il',
        q: 'Verfolgt mich die Website hirzla.fr?',
        a: 'Nein. Diese Website setzt keine Cookies und lädt keine Ressourcen von Dritten: weder Schriften noch Bilder noch Skripte von einer anderen Domain.',
        link: { href: '/confidentialite/', label: 'Datenschutzerklärung der Website' },
      },
    ],
  },
  {
    id: 'licence',
    theme: 'Lizenz und Preis',
    items: [
      {
        id: 'agpl-pour-une-entreprise',
        q: 'Was bedeutet die AGPL-Lizenz für ein Unternehmen?',
        a: 'Sie dürfen Hirzla kostenlos nutzen, untersuchen, ändern und weitergeben, auch beruflich. Im Gegenzug bieten Sie den entsprechenden Quellcode an, wenn Sie Hirzla weitergeben oder wenn Nutzer über das Netzwerk eine von Ihnen geänderte Version verwenden.',
        detail: 'Es ist Artikel 13 der AGPL, der sie von der GPL unterscheidet. Diese Zusammenfassung ist keine Rechtsberatung; maßgeblich ist der Text in <a href="https://github.com/Phdhebde/Hirzla/blob/main/LICENSE">LICENSE</a>.',
        link: { href: '/licence/', label: 'Die Lizenz von Hirzla erklärt' },
      },
      {
        id: 'deployer-en-interne',
        q: 'Kann ich Hirzla in meiner Organisation ohne Formalitäten einführen?',
        a: 'Ja, mit der offiziellen, unveränderten Version: Die interne Nutzung, einschließlich des Servers hirzlad, erfordert keine Formalitäten. Ihre Konfigurationsdateien, Rollen und Richtlinien sind keine Änderungen des Programms.',
        detail: 'Wenn Sie das Programm ändern und Ihre Beschäftigten es über das Netzwerk nutzen, bieten Sie ihnen den Quellcode Ihrer Version an: Ein internes Repository genügt. Wenn Sie Dritten eine geänderte Version anbieten, veröffentlichen Sie deren Quellcode unter der AGPL.',
        link: { href: `${GH}/blob/main/LICENSING.md`, label: 'LICENSING.md: hirzlad in Ihrer Organisation einführen (auf Französisch)' },
      },
      {
        id: 'licence-commerciale',
        q: 'Gibt es eine kommerzielle Lizenz oder ein kostenpflichtiges Angebot?',
        a: 'Nein. Seit dem 12.12.2026 wird Hirzla ausschließlich unter der Lizenz AGPL-3.0-or-later vertrieben, für alle gleich und kostenlos; die frühere Option einer gesonderten Lizenz wurde zurückgezogen.',
        detail: 'Diese Entscheidung wird im <a href="https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md">ADR 0095</a> (auf Französisch) erläutert. Sie macht das Projekt außerdem berechtigt für die kostenlose Signatur der Windows-Installationsprogramme durch die SignPath Foundation.',
        link: { href: '/licence/', label: 'Lizenz und Preis' },
      },
      {
        id: 'contribuer',
        q: 'Wie kann ich zu Hirzla beitragen?',
        a: 'Mit einem Pull-Request auf GitHub, nachdem Sie die über CLA Assistant angebotene Beitragsvereinbarung (CLA) unterzeichnet und jedem Commit eine Zeile Signed-off-by hinzugefügt haben.',
        detail: 'Sie bleiben Inhaber Ihrer Urheberrechte: Sie erteilen eine Lizenz, Sie treten nichts ab. Wenn Sie für einen Arbeitgeber beitragen, vergewissern Sie sich, dass er es Ihnen erlaubt.',
        link: { href: `${GH}/blob/main/CONTRIBUTING.md`, label: 'Leitfaden für Beiträge (auf Französisch)' },
      },
      {
        id: 'nom-et-logo',
        q: 'Darf ich Hirzla unter seinem Namen weitergeben?',
        a: 'Sie dürfen Hirzla unverändert mit seinen Lizenzhinweisen weitergeben. Eine abgeleitete Version, die von Dritten vertrieben wird, trägt einen anderen Namen, sofern der Herausgeber nicht zustimmt.',
        detail: 'Die Lizenz gewährt keinerlei Rechte am Namen „Hirzla“, an seinem Logo oder an seinem Corporate Design, wie es die AGPL erlaubt (Artikel 7 e).',
        link: { href: '/licence/', label: 'Lizenz und Marke' },
      },
    ],
  },
];
