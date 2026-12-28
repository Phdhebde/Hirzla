/**
 * Home page: the opening driven by the scroll, the search field with its ready answers, the
 * profiles and the blind server demonstration. The page is complete without this script.
 *
 * The pinned opening is set up once the main thread is idle, only if the visitor is still at the
 * top, has not asked for less motion or less data, and has a device able to draw it. three.js
 * itself is loaded then on a computer, and at the first gesture on a phone or tablet.
 */
import { detectOs, OS_LABEL } from './os';
import { strings } from '../i18n/client';
import type { VaultScene } from './vault3d';

const T = strings();
const $ = <E extends HTMLElement>(sel: string, root: ParentNode = document): E | null => root.querySelector<E>(sel);
const clamp = (x: number, a = 0, b = 1): number => Math.min(b, Math.max(a, x));

/* ---- Download button: name the visitor's system (same page as the link, on its row) -------- */
const dl = $<HTMLAnchorElement>('[data-telecharger]');
const os = detectOs();
if (dl && (os === 'windows' || os === 'macos' || os === 'linux')) {
  const label = dl.querySelector('[data-libelle]');
  if (label) label.textContent = T.downloadFor(OS_LABEL[os]);
  dl.href = `${(dl.getAttribute('href') ?? '').split('#')[0]}#${os === 'linux' ? 'deb' : os}`;
}

/* ---- The opening --------------------------------------------------------------------------- */
interface NavigatorHints extends Navigator {
  deviceMemory?: number;
  connection?: { saveData?: boolean; effectiveType?: string };
}

const calm = window.matchMedia('(prefers-reduced-motion: reduce)');

const SOFTWARE_GL = /swiftshader|llvmpipe|softpipe|software|basic render/i;

function canAnimate(): boolean {
  if (new URLSearchParams(location.search).has('sans-3d') || calm.matches) return false;
  if (window.innerHeight < 520) return false; // no room for the pinned stage
  const n = navigator as NavigatorHints;
  if (n.connection?.saveData) return false;
  if (n.connection?.effectiveType && /(^|-)2g$/.test(n.connection.effectiveType)) return false;
  if ((n.hardwareConcurrency ?? 4) < 4) return false;
  if (n.deviceMemory !== undefined && n.deviceMemory < 4) return false;
  try {
    const gl = document.createElement('canvas').getContext('webgl2', { failIfMajorPerformanceCaveat: true });
    if (!gl) return false;
    // Chromium does not report its own software renderer as a caveat: without a graphics card
    // the scene would freeze the page.
    const info = gl.getExtension('WEBGL_debug_renderer_info');
    if (info && SOFTWARE_GL.test(String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)))) return false;
    gl.getExtension('WEBGL_lose_context')?.loseContext();
  } catch {
    return false;
  }
  return true;
}

function hexagon(cx: number, cy: number, r: number): string {
  const s = (r * Math.sqrt(3)) / 2;
  const at = (x: number, y: number): string => `${x.toFixed(1)}px ${y.toFixed(1)}px`;
  return `polygon(${[at(cx, cy - r), at(cx + s, cy - r / 2), at(cx + s, cy + r / 2), at(cx, cy + r), at(cx - s, cy + r / 2), at(cx - s, cy - r / 2)].join(',')})`;
}

function animate(hero: HTMLElement, stage: HTMLElement, holder: HTMLElement, win: HTMLElement): void {
  const header = $('.entete');
  const status = $('[data-etats]', hero);
  const verdict = $('[data-verdict]', hero);
  const scrollVerdict = verdict?.textContent ?? '';
  const buttons = [...hero.querySelectorAll<HTMLButtonElement>('[data-couche]')];
  const beats = [...hero.querySelectorAll<HTMLElement>('[data-temps]')].map((el) => {
    const [a = 0, b = 1] = (el.dataset['temps'] ?? '').split(',').map(Number);
    return { el, a, b };
  });
  const listeners = new AbortController();
  const on = { passive: true, signal: listeners.signal } as const;
  let scene: VaultScene | null = null;
  let broken: [boolean, boolean] | null = null;
  let shown = '';

  /** Which layers give way, in the status bar and in the sentence above the buttons. */
  function tell(classical: boolean, pq: boolean): void {
    const own = broken !== null;
    const key = `${classical}${pq}${own}`;
    if (key === shown) return;
    shown = key;
    [classical, pq, classical && pq].forEach((down, i) => {
      const line = $(`[data-etat="${i}"]`, hero);
      line?.classList.toggle('cede', down);
      const word = line?.querySelector('b');
      if (word) word.textContent = (down ? word.dataset['cede'] : word.dataset['tient']) ?? '';
    });
    buttons.forEach((b, i) => {
      const down = own && [classical, pq][i] === true;
      b.setAttribute('aria-pressed', String(down));
      b.textContent = (down ? b.dataset['repare'] : b.dataset['casse']) ?? '';
    });
    if (verdict) verdict.textContent = (own ? (classical && pq ? verdict.dataset['toutes'] : verdict.dataset['seule']) : scrollVerdict) ?? '';
  }

  function update(): void {
    const w = stage.clientWidth, h = stage.clientHeight;
    const top = -hero.getBoundingClientRect().top;
    const p = clamp(top / Math.max(1, hero.offsetHeight - h));
    if (broken && (p < .66 || p > .84)) { broken = null; scene?.setBroken(null); }
    for (const { el, a, b } of beats) {
      const enter = a === 0 ? 1 : clamp((p - a) / .022), leave = 1 - clamp((p - b + .022) / .022);
      const v = Math.min(enter, leave);
      el.style.opacity = String(v);
      el.style.visibility = v > .01 ? 'visible' : 'hidden';
      el.style.transform = `translate3d(0,${((1 - enter) * 42 - (1 - leave) * 42).toFixed(1)}px,0)`;
    }
    if (status) {
      const v = clamp((p - .1) / .02) * (1 - clamp((p - .82) / .02));
      status.style.opacity = String(v);
      status.style.visibility = v > .01 ? 'visible' : 'hidden';
    }
    // The still image stands in until the scene is drawn.
    holder.style.setProperty('--affiche', String(1 - clamp((p - .06) / .03)));
    scene?.setProgress(p);
    // The page opens a hexagonal window onto the application from the core.
    const t = clamp((p - .915) / .085);
    win.style.visibility = t > 0 ? 'visible' : 'hidden';
    win.style.clipPath = t >= 1 ? 'none' : hexagon(w / 2, h / 2, t * t * (3 - 2 * t) * Math.hypot(w, h) * .6);
    win.style.setProperty('--entree', String(clamp((t - .62) / .38)));
    header?.toggleAttribute('data-nu', p < .8);
    if (broken) tell(broken[0], broken[1]);
    else tell(p > .24 && p < .45, p > .55 && p < .67);
    scene?.setActive(top < hero.offsetHeight && !document.hidden);
  }

  function stop(): void {
    listeners.abort();
    scene?.dispose();
    scene?.canvas.remove();
    scene = null;
    hero.classList.remove('heros-anime', 'scene-prete');
    header?.removeAttribute('data-nu');
    for (const el of [win, holder, ...beats.map((b) => b.el), ...(status ? [status] : [])]) el.removeAttribute('style');
    const group = $('[data-casser]', hero);
    if (group) group.hidden = true;
  }

  let asked = false;
  async function load(): Promise<void> {
    if (asked) return;
    asked = true;
    try {
      const { createVaultScene } = await import('./vault3d');
      if (listeners.signal.aborted) return;
      const canvas = document.createElement('canvas');
      canvas.setAttribute('aria-hidden', 'true');
      holder.append(canvas);
      scene = createVaultScene(canvas);
      canvas.addEventListener('webglcontextlost', (e) => { e.preventDefault(); stop(); }, { signal: listeners.signal });
      scene.setActive(true);
      update();
      requestAnimationFrame(() => requestAnimationFrame(() => { if (scene) hero.classList.add('scene-prete'); }));
    } catch {
      stop();
    }
  }

  hero.classList.add('heros-anime');
  const group = $('[data-casser]', hero);
  if (group) group.hidden = false;
  buttons.forEach((b, i) => b.addEventListener('click', () => {
    const next: [boolean, boolean] = broken ? [...broken] : [false, false];
    next[i] = !next[i];
    broken = next[0] || next[1] ? next : null;
    scene?.setBroken(broken);
    update();
  }, { signal: listeners.signal }));
  $('[data-passer]', hero)?.addEventListener('click', (e) => {
    e.preventDefault();
    window.scrollTo({ top: hero.offsetTop + hero.offsetHeight - stage.clientHeight, behavior: 'smooth' });
  }, { signal: listeners.signal });
  // A field or link of a hidden moment that receives the focus brings its moment back.
  hero.addEventListener('focusin', (e) => {
    const beat = beats.find((b) => b.el.contains(e.target as Node));
    if (beat && beat.a === 0 && window.scrollY > stage.clientHeight * .5) window.scrollTo({ top: 0 });
  }, { signal: listeners.signal });
  window.addEventListener('scroll', update, on);
  window.addEventListener('resize', update, on);
  document.addEventListener('visibilitychange', update, on);
  window.addEventListener('pointermove', (e) => {
    if (e.pointerType === 'touch') return;
    scene?.setPointer((e.clientX / window.innerWidth) * 2 - 1, 1 - (e.clientY / window.innerHeight) * 2);
  }, on);
  document.documentElement.addEventListener('pointerleave', () => scene?.leave(), on);
  calm.addEventListener('change', () => { if (calm.matches) stop(); }, { signal: listeners.signal });
  update();

  if (window.matchMedia('(pointer: fine)').matches) void load();
  else for (const ev of ['touchstart', 'pointerdown', 'scroll', 'keydown'] as const) window.addEventListener(ev, () => void load(), { ...on, once: true });
}

function open(): void {
  const hero = $('[data-heros]'), stage = $('[data-colle]'), holder = $('[data-scene]'), win = $('[data-fenetre]');
  if (!hero || !stage || !holder || !win) return;
  // Further down, the page would jump under the visitor: it stays still.
  if (window.scrollY > window.innerHeight * .4 || !canAnimate()) return;
  animate(hero, stage, holder, win);
}
const idle = (cb: () => void): unknown =>
  'requestIdleCallback' in window ? window.requestIdleCallback(cb, { timeout: 2500 }) : setTimeout(cb, 600);
if (document.readyState === 'complete') idle(open);
else window.addEventListener('load', () => idle(open), { once: true });

/* ---- Search: ready answers, filtered in the page (nothing is sent) -------------------------- */
const plain = (s: string): string => s.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/ß/g, 'ss').replace(/[’']/g, ' ');
const STOP = new Set((
  'les des une est que qui quoi pour mes mon comment dans avec sur puis peut hirzla mot mots the how can does what for with and '
  + 'passwords password contrasena contrasenas passwort passworter como puedo para con los las del che cosa come posso per con il '
  + 'wie kann ich was ist der die das und mit fur mein meine sind ein eine'
).split(' '));

function initSearch(): void {
  const box = $('[data-cherche]'), input = $<HTMLInputElement>('[data-question]'), panel = $('[data-reponses]');
  const none = $('[data-aucune]'), count = $('[data-compte]');
  if (!box || !input || !panel || !none || !count) return;
  const list = panel.querySelector('ul')!;
  const items = [...panel.querySelectorAll<HTMLElement>('[data-mots]')].map((el, order) => ({
    el, order, words: (el.dataset['mots'] ?? '').split(' '), title: plain(el.querySelector('strong')?.textContent ?? ''),
  }));
  const score = (words: string[], title: string, asked: string[]): number => asked.reduce((n, x) => {
    if (words.includes(x)) return n + 4;
    if (words.some((y) => y.startsWith(x) || (x.length > 4 && y.length > 4 && x.startsWith(y.slice(0, 5))))) return n + 3;
    return x.length > 2 && title.includes(x) ? n + 2 : n;
  }, 0);
  const search = (): void => {
    const text = input.value.trim();
    const words = plain(text).split(/[^a-z0-9-]+/).filter((x) => x.length > 1);
    const useful = words.filter((x) => !STOP.has(x));
    const asked = useful.length ? useful : words;
    const hits = items.map((i) => ({ ...i, n: score(i.words, i.title, asked) }))
      .filter((i) => i.n > 0).sort((a, b) => b.n - a.n || a.order - b.order).slice(0, 3);
    panel.hidden = text.length < 2;
    for (const i of items) i.el.hidden = true;
    for (const i of hits) { i.el.hidden = false; list.append(i.el); }
    none.hidden = hits.length > 0;
    count.textContent = panel.hidden ? '' : hits.length ? (count.dataset[['une', 'deux', 'trois'][hits.length - 1]!] ?? '') : none.textContent;
  };
  box.hidden = false;
  input.addEventListener('input', search);
  input.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && !panel.hidden) list.querySelector<HTMLAnchorElement>('li:not([hidden]) a')?.click();
  });
  box.addEventListener('keydown', (e) => {
    if (e.key !== 'Escape' || panel.hidden) return;
    panel.hidden = true;
    input.focus();
  });
  document.addEventListener('click', (e) => { if (!box.contains(e.target as Node)) panel.hidden = true; });
  input.addEventListener('focus', search);
}
initSearch();

/* ---- Profiles: one at a time --------------------------------------------------------------- */
function initProfiles(): void {
  const root = $('[data-profils]'), choices = root && $('[data-choix]', root);
  if (!root || !choices) return;
  const buttons = [...choices.querySelectorAll('button')], panels = [...root.querySelectorAll<HTMLElement>('[data-profil]')];
  const show = (n: number): void => {
    buttons.forEach((b, i) => b.setAttribute('aria-pressed', String(i === n)));
    panels.forEach((p, i) => { p.hidden = i !== n; });
  };
  root.classList.add('profils-actifs');
  choices.hidden = false;
  buttons.forEach((b, i) => b.addEventListener('click', () => show(i)));
  show(0);
}
initProfiles();

/* ---- What a blind server receives ---------------------------------------------------------- */
function initBlind(): void {
  const box = $('[data-aveugle]'), input = $<HTMLTextAreaElement>('[data-secret]'), block = $('[data-bloc]'), note = $('[data-note]');
  if (!box || !input || !block || !note) return;
  const real = note.textContent;
  let key: CryptoKey | undefined;
  let turn = 0;
  const seal = async (): Promise<void> => {
    const mine = ++turn;
    // Fixed-size block: length, text, zeros. The browser encrypts it (WebCrypto, AES-256-GCM).
    const text = new TextEncoder().encode(input.value).slice(0, 508);
    const clear = new Uint8Array(512);
    new DataView(clear.buffer).setUint32(0, text.length);
    clear.set(text, 4);
    let out: Uint8Array, ok = true;
    try {
      key ??= await crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt']);
      out = new Uint8Array(await crypto.subtle.encrypt({ name: 'AES-GCM', iv: crypto.getRandomValues(new Uint8Array(12)) }, key, clear));
    } catch {
      ok = false;
      out = crypto.getRandomValues(new Uint8Array(512));
    }
    if (mine !== turn) return;
    block.textContent = `${[...out.slice(0, 168)].map((b) => b.toString(16).padStart(2, '0')).join(' ')} …`;
    note.textContent = ok ? real : (note.dataset['fictif'] ?? real);
  };
  box.hidden = false;
  input.addEventListener('input', () => void seal());
  // The first block waits until the visitor comes near: its font is not worth the opening's time.
  const near = new IntersectionObserver((entries) => {
    if (!entries.some((en) => en.isIntersecting)) return;
    near.disconnect();
    void seal();
  }, { rootMargin: '600px 0px' });
  near.observe(box);
}
initBlind();
