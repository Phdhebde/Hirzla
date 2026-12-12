/**
 * Site-wide enhancements. Everything works without this script: it only adds the theme
 * switch, closes open menus, and reveals sections as they enter the viewport.
 * The only stored value is the theme choice (localStorage "hirzla-theme").
 */
const KEY = 'hirzla-theme';
type Theme = 'auto' | 'light' | 'dark';
const LABELS: Record<Theme, string> = {
  auto: 'Thème : automatique (selon le système). Passer au thème clair',
  light: 'Thème : clair. Passer au thème sombre',
  dark: 'Thème : sombre. Revenir au thème du système',
};

function currentTheme(): Theme {
  const t = document.documentElement.getAttribute('data-theme');
  return t === 'light' || t === 'dark' ? t : 'auto';
}

function applyTheme(t: Theme): void {
  const root = document.documentElement;
  if (t === 'auto') root.removeAttribute('data-theme');
  else root.setAttribute('data-theme', t);
  try {
    if (t === 'auto') localStorage.removeItem(KEY);
    else localStorage.setItem(KEY, t);
  } catch {
    /* storage disabled: the choice lasts for this page only */
  }
  document.dispatchEvent(new CustomEvent('hirzla:theme', { detail: t }));
}

function initThemeSwitch(): void {
  for (const btn of document.querySelectorAll<HTMLButtonElement>('[data-bascule-theme]')) {
    btn.hidden = false;
    btn.setAttribute('aria-label', LABELS[currentTheme()]);
    btn.addEventListener('click', () => {
      const next: Theme = { auto: 'light', light: 'dark', dark: 'auto' }[currentTheme()] as Theme;
      applyTheme(next);
      btn.setAttribute('aria-label', LABELS[next]);
    });
  }
}

function initMenus(): void {
  const menus = [...document.querySelectorAll<HTMLDetailsElement>('details[data-menu]')];
  document.addEventListener('click', (e) => {
    for (const d of menus) {
      if (d.open && !d.contains(e.target as Node)) d.open = false;
    }
  });
  document.addEventListener('keydown', (e) => {
    if (e.key !== 'Escape') return;
    for (const d of menus) {
      if (d.open) {
        d.open = false;
        d.querySelector('summary')?.focus();
      }
    }
  });
}

function initReveal(): void {
  if (CSS.supports('animation-timeline: view()')) return; // pure CSS path
  const items = document.querySelectorAll<HTMLElement>('.apparait');
  if (!('IntersectionObserver' in window)) {
    items.forEach((el) => el.classList.add('visible'));
    return;
  }
  const io = new IntersectionObserver(
    (entries) => {
      for (const en of entries) {
        if (en.isIntersecting) {
          en.target.classList.add('visible');
          io.unobserve(en.target);
        }
      }
    },
    { rootMargin: '0px 0px -8% 0px', threshold: 0.08 },
  );
  items.forEach((el) => io.observe(el));
}

/** Plays a one-shot animation when an element scrolls into view (never loops). */
function initPlayOnView(): void {
  const items = document.querySelectorAll<HTMLElement>('[data-joue]');
  if (!('IntersectionObserver' in window)) return;
  const io = new IntersectionObserver(
    (entries) => {
      for (const en of entries) {
        if (en.isIntersecting) {
          en.target.classList.add('joue');
          io.unobserve(en.target);
        }
      }
    },
    { threshold: 0.35 },
  );
  items.forEach((el) => io.observe(el));
  for (const btn of document.querySelectorAll<HTMLButtonElement>('[data-rejouer]')) {
    btn.hidden = false;
    btn.addEventListener('click', () => {
      const target = document.getElementById(btn.dataset['rejouer'] ?? '');
      if (!target) return;
      target.classList.remove('joue');
      void target.offsetWidth; // restart CSS animations
      target.classList.add('joue');
    });
  }
}

/** Copy buttons: <button data-copie="text"> or data-copie-cible="#id". */
function initCopy(): void {
  for (const btn of document.querySelectorAll<HTMLButtonElement>('[data-copie], [data-copie-cible]')) {
    btn.hidden = false;
    btn.addEventListener('click', async () => {
      const sel = btn.dataset['copieCible'];
      const text = sel ? (document.querySelector(sel)?.textContent ?? '').trim() : (btn.dataset['copie'] ?? '');
      const label = btn.querySelector('[data-libelle]') ?? btn;
      const before = label.textContent;
      try {
        await navigator.clipboard.writeText(text);
        label.textContent = 'Copié';
      } catch {
        label.textContent = 'Copie impossible';
      }
      setTimeout(() => { label.textContent = before; }, 1800);
    });
  }
}

initThemeSwitch();
initMenus();
initReveal();
initPlayOnView();
initCopy();

/** Keyboard access to any region that scrolls horizontally (code blocks, wide tables). */
function initScrollables(): void {
  for (const el of document.querySelectorAll<HTMLElement>('pre, .prose table')) {
    if (el.scrollWidth > el.clientWidth + 1 && !el.hasAttribute('tabindex')) el.tabIndex = 0;
  }
}
initScrollables();
