// Passkey mode (ADR 0079 § 6): runs in the page's own world, top frame only, registered only
// while the user has turned the mode on. It wraps `navigator.credentials.create` and `get`
// for `publicKey` requests and hands them to the relay (passkey-relay.js), which hands them to
// the background script. It never sees a key: only what the standard puts in the response to
// the site. Anything Hirzla does not answer goes to the browser's own functions.
(() => {
  'use strict';

  const creds = globalThis.navigator?.credentials;
  if (!creds || typeof creds.create !== 'function' || typeof creds.get !== 'function') return;
  if (typeof PublicKeyCredential !== 'function') return;
  // Injected again into an open tab when the mode is turned on: wrap only once.
  const MARK = Symbol.for('hirzla-passkey');
  if (creds[MARK]) return;
  Object.defineProperty(creds, MARK, { value: true });

  const CHANNEL = 'hirzla-passkey';
  const browserCreate = creds.create.bind(creds);
  const browserGet = creds.get.bind(creds);
  const pending = new Map();
  let next = 1;

  window.addEventListener('message', (ev) => {
    const d = ev.data;
    if (ev.source !== window || !d || d.channel !== CHANNEL || d.dir !== 'response') return;
    const resolve = pending.get(d.id);
    if (!resolve) return;
    pending.delete(d.id);
    resolve(d.result);
  });

  // Base64url without padding, through the browser's own base64 (this script cannot import
  // the extension's modules: same as lib/passkey.js).
  function toB64u(bytes) {
    let bin = '';
    for (const b of bytes) bin += String.fromCharCode(b);
    return btoa(bin).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
  }

  function buf(text) {
    const bin = atob(text.replace(/-/g, '+').replace(/_/g, '/'));
    return Uint8Array.from(bin, (c) => c.charCodeAt(0)).buffer;
  }

  /** A structured-clone-safe copy of the options: byte sources as {$b: base64url}. */
  function plain(v, depth = 0) {
    if (depth > 6) return null;
    if (v instanceof ArrayBuffer) return { $b: toB64u(new Uint8Array(v)) };
    if (ArrayBuffer.isView(v)) {
      return { $b: toB64u(new Uint8Array(v.buffer, v.byteOffset, v.byteLength)) };
    }
    if (Array.isArray(v)) return v.slice(0, 64).map((x) => plain(x, depth + 1));
    if (v && typeof v === 'object') {
      const out = {};
      for (const k of Object.keys(v).slice(0, 32)) {
        if (k === 'signal') continue;
        out[k] = plain(v[k], depth + 1);
      }
      return out;
    }
    return typeof v === 'function' ? null : v;
  }

  function ask(kind, publicKey, signal) {
    return new Promise((resolve) => {
      const id = next++;
      pending.set(id, resolve);
      if (signal) {
        signal.addEventListener('abort', () => {
          if (pending.delete(id)) resolve({ aborted: true });
        });
      }
      window.postMessage(
        { channel: CHANNEL, dir: 'request', id, kind, publicKey: plain(publicKey) },
        window.location.origin,
      );
    });
  }

  function own(target, props) {
    for (const [k, v] of Object.entries(props)) {
      Object.defineProperty(target, k, { value: v, enumerable: true, configurable: true });
    }
    return target;
  }

  function credential(kind, r, credProps) {
    const rawId = buf(r.credential);
    let response;
    if (kind === 'create') {
      const authData = buf(r.authData);
      response = own(Object.create(globalThis.AuthenticatorAttestationResponse?.prototype ?? Object.prototype), {
        clientDataJSON: buf(r.clientData),
        attestationObject: buf(r.attestation),
        getAuthenticatorData: () => authData.slice(0),
        getPublicKey: () => buf(r.publicKey),
        getPublicKeyAlgorithm: () => r.alg,
        getTransports: () => ['internal', 'hybrid'],
      });
    } else {
      response = own(Object.create(globalThis.AuthenticatorAssertionResponse?.prototype ?? Object.prototype), {
        clientDataJSON: buf(r.clientData),
        authenticatorData: buf(r.authData),
        signature: buf(r.signature),
        userHandle: typeof r.userHandle === 'string' ? buf(r.userHandle) : null,
      });
    }
    const extensions = kind === 'create' && credProps ? { credProps: { rk: true } } : {};
    const json = () => {
      const base = { id: r.credential, rawId: r.credential, type: 'public-key', authenticatorAttachment: 'platform', clientExtensionResults: extensions };
      if (kind === 'create') {
        return {
          ...base,
          response: {
            clientDataJSON: r.clientData,
            attestationObject: r.attestation,
            authenticatorData: r.authData,
            publicKey: r.publicKey,
            publicKeyAlgorithm: r.alg,
            transports: ['internal', 'hybrid'],
          },
        };
      }
      return {
        ...base,
        response: {
          clientDataJSON: r.clientData,
          authenticatorData: r.authData,
          signature: r.signature,
          ...(typeof r.userHandle === 'string' ? { userHandle: r.userHandle } : {}),
        },
      };
    };
    return own(Object.create(PublicKeyCredential.prototype), {
      id: r.credential,
      rawId,
      type: 'public-key',
      authenticatorAttachment: 'platform',
      response,
      getClientExtensionResults: () => ({ ...extensions }),
      toJSON: json,
    });
  }

  // Messages of the exceptions the site receives: meant for its developers, like the
  // browser's own WebAuthn errors, in English whatever the language (this script runs in the
  // page's world, without the extension's catalogs).
  const ABORTED = 'The operation was aborted.';
  const REFUSED = 'The request was refused.';

  // How long the page waits to get the focus back from the consent window.
  const FOCUS_WAIT_MS = 3000;

  /** Resolves once the page has the focus, or after FOCUS_WAIT_MS: the browser then decides. */
  async function focused() {
    const end = Date.now() + FOCUS_WAIT_MS;
    while (!document.hasFocus() && Date.now() < end) {
      await new Promise((resolve) => setTimeout(resolve, 50));
    }
  }

  async function run(kind, options, fallback) {
    const publicKey = options?.publicKey;
    // Password and federated credentials, conditional mediation (autofill): the browser's.
    if (!publicKey || options.mediation === 'conditional') return fallback(options);
    if (options.signal?.aborted) throw new DOMException(ABORTED, 'AbortError');
    const result = await ask(kind, publicKey, options.signal);
    if (result?.aborted) throw new DOMException(ABORTED, 'AbortError');
    if (!result || result.fallback) {
      // "Use another device": the browser refuses a page that does not have the focus.
      if (result?.refocus) await focused();
      return fallback(options);
    }
    if (result.ok) return credential(kind, result, publicKey.extensions?.credProps === true);
    throw new DOMException(REFUSED, typeof result.error === 'string' ? result.error : 'NotAllowedError');
  }

  const create = function create(options) {
    return run('create', options, browserCreate);
  };
  const get = function get(options) {
    return run('get', options, browserGet);
  };
  Object.defineProperty(create, 'name', { value: 'create' });
  Object.defineProperty(get, 'name', { value: 'get' });
  creds.create = create;
  creds.get = get;
})();
