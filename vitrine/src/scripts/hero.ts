/**
 * Home hero: loads the 3D scene (three.js, dynamic import) after the first paint, only if
 * the device can afford it and the visitor has not asked for less motion or less data.
 * Otherwise the static image of the vault stays, with the CSS parallax only.
 */
import { detectOs, OS_LABEL } from './os';
import { strings } from '../i18n/client';

const T = strings();

const hero = document.querySelector<HTMLElement>('[data-heros]');
const stage = document.querySelector<HTMLElement>('[data-scene]');
const status = document.querySelector<HTMLElement>('[data-etat-coffre]');

// Download button: name the visitor's system (the link still goes to the full page).
const dl = document.querySelector<HTMLAnchorElement>('[data-telecharger]');
if (dl) {
  const os = detectOs();
  const label = dl.querySelector('[data-libelle]');
  if (label && (os === 'windows' || os === 'macos' || os === 'linux')) {
    label.textContent = T.downloadFor(OS_LABEL[os]);
    // Same page as the link (the download page of the language), on the card of the system.
    dl.href = `${(dl.getAttribute('href') ?? '').split('#')[0]}#${os === 'linux' ? 'deb' : os}`;
  }
}

interface NavigatorHints extends Navigator {
  deviceMemory?: number;
  connection?: { saveData?: boolean; effectiveType?: string };
}

function canRun3d(): boolean {
  if (new URLSearchParams(location.search).has('sans-3d')) return false;
  if (!window.matchMedia('(prefers-reduced-motion: no-preference)').matches) return false;
  // Phones and tablets keep the still image and the CSS parallax: the scene costs too much
  // main-thread time on a mobile CPU.
  if (!window.matchMedia('(min-width: 48rem) and (pointer: fine)').matches) return false;
  const n = navigator as NavigatorHints;
  if (n.connection?.saveData) return false;
  if (n.connection?.effectiveType && /(^|-)2g$/.test(n.connection.effectiveType)) return false;
  if ((n.hardwareConcurrency ?? 4) < 4) return false;
  if (n.deviceMemory !== undefined && n.deviceMemory < 4) return false;
  try {
    const c = document.createElement('canvas');
    const gl = c.getContext('webgl2', { failIfMajorPerformanceCaveat: true });
    if (!gl) return false;
    gl.getExtension('WEBGL_lose_context')?.loseContext();
  } catch {
    return false;
  }
  return true;
}

function setStatus(sealed: boolean): void {
  if (!status) return;
  status.classList.toggle('etat-scelle', sealed);
  status.classList.toggle('etat-ouvert', !sealed);
  status.textContent = sealed ? T.sealed : T.unlocked;
}

async function start(): Promise<void> {
  if (!hero || !stage || !canRun3d()) return;
  const { createVaultScene } = await import('./vault3d');
  const vault = createVaultScene(stage);
  hero.classList.add('heros-anime');
  vault.resize();

  const poster = stage.querySelector('picture');
  vault.canvas.addEventListener('webglcontextlost', (e) => {
    e.preventDefault();
    vault.dispose();
    hero.classList.remove('heros-anime', 'scene-prete');
  });
  // Fade the canvas in over the poster once the first frame is drawn.
  requestAnimationFrame(() => requestAnimationFrame(() => hero.classList.add('scene-prete')));
  void poster;

  const onScroll = () => {
    const r = hero.getBoundingClientRect();
    // Tall sticky hero on large screens; elsewhere the door closes over 60 % of the hero.
    const travel = Math.max(r.height - window.innerHeight, r.height * 0.6, 1);
    const p = Math.min(1, Math.max(0, -r.top / travel));
    vault.setProgress(p);
    setStatus(p > 0.9);
  };
  window.addEventListener('scroll', onScroll, { passive: true });
  window.addEventListener('resize', () => { vault.resize(); onScroll(); }, { passive: true });
  onScroll();

  // Pointer parallax (fine pointers only).
  if (window.matchMedia('(pointer: fine)').matches) {
    window.addEventListener('pointermove', (e) => {
      vault.setTilt((e.clientX / window.innerWidth) * 2 - 1, (e.clientY / window.innerHeight) * 2 - 1);
    }, { passive: true });
  } else {
    setupGyro(vault.setTilt);
  }

  // Stop drawing when the hero is off screen.
  new IntersectionObserver(([en]) => vault.setActive(!!en?.isIntersecting)).observe(hero);
}

type OrientationCtor = typeof DeviceOrientationEvent & { requestPermission?: () => Promise<'granted' | 'denied'> };

function setupGyro(setTilt: (x: number, y: number) => void): void {
  if (!('DeviceOrientationEvent' in window)) return;
  const listen = () => window.addEventListener('deviceorientation', (e) => {
    if (e.gamma == null || e.beta == null) return;
    setTilt(e.gamma / 35, (e.beta - 45) / 35);
  }, { passive: true });
  const Ctor = DeviceOrientationEvent as OrientationCtor;
  if (typeof Ctor.requestPermission === 'function') {
    // iOS: motion access needs an explicit gesture and permission.
    const btn = document.querySelector<HTMLButtonElement>('[data-gyro]');
    if (!btn) return;
    btn.hidden = false;
    btn.addEventListener('click', async () => {
      try {
        if ((await Ctor.requestPermission!()) === 'granted') listen();
      } finally {
        btn.hidden = true;
      }
    }, { once: true });
  } else {
    listen();
  }
}

// After the first paint, when the main thread is idle.
const idle = (cb: () => void) =>
  'requestIdleCallback' in window ? window.requestIdleCallback(cb, { timeout: 2500 }) : setTimeout(cb, 600);
if (document.readyState === 'complete') idle(() => void start());
else window.addEventListener('load', () => idle(() => void start()), { once: true });
