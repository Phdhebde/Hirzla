/**
 * Download page enhancements (the page is complete without them):
 * - highlights the card of the visitor's system, without hiding anything;
 * - on a phone, says the mobile apps are coming and keeps the desktop cards;
 * - "Vérifier une version plus récente": asks the GitHub API, only on click, and shows a
 *   link to the newer release page. Never called automatically.
 */
import { detectOs, OS_LABEL } from './os';
import { strings } from '../i18n/client';

const T = strings();

const os = detectOs();
const cardId: Record<string, string> = { windows: 'windows', macos: 'macos', linux: 'deb' };

if (os === 'android' || os === 'ios') {
  const mob = document.getElementById(os);
  mob?.classList.add('mis-en-avant');
} else if (cardId[os]) {
  const ids = os === 'linux' ? ['deb', 'rpm'] : [cardId[os]!];
  for (const id of ids) {
    const card = document.getElementById(id);
    if (!card) continue;
    card.classList.add('mis-en-avant');
    const tag = card.querySelector<HTMLElement>('[data-recommande]');
    if (tag) tag.hidden = false;
    const btn = card.querySelector<HTMLElement>('[data-bouton-telecharger]');
    btn?.classList.replace('bouton-contour', 'bouton-principal');
    // The first of them also gets the main button at the top of the page.
    const main = document.querySelector<HTMLAnchorElement>('[data-telecharger-principal]');
    if (main?.hidden && btn instanceof HTMLAnchorElement) {
      main.href = btn.href;
      main.textContent = id === 'deb' ? `${T.downloadFor(OS_LABEL[os])} (.deb)` : T.downloadFor(OS_LABEL[os]);
      main.hidden = false;
    }
  }
}

const check = document.querySelector<HTMLButtonElement>('[data-verifier-version]');
const out = document.querySelector<HTMLElement>('[data-resultat-version]');

function parse(tag: string): number[] | null {
  const m = /^v(\d+)\.(\d+)\.(\d+)$/.exec(tag);
  return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : null;
}
function newer(a: number[], b: number[]): boolean {
  for (let i = 0; i < 3; i++) if (a[i] !== b[i]) return (a[i] ?? 0) > (b[i] ?? 0);
  return false;
}

if (check && out) {
  check.hidden = false;
  check.addEventListener('click', async () => {
    const built = check.dataset['verifierVersion'] ?? '';
    check.disabled = true;
    out.textContent = T.querying;
    try {
      const res = await fetch('https://api.github.com/repos/Phdhebde/Hirzla/releases/latest', {
        headers: { Accept: 'application/vnd.github+json' },
        credentials: 'omit',
        referrerPolicy: 'no-referrer',
        cache: 'no-store',
      });
      if (!res.ok) throw new Error(String(res.status));
      const data: unknown = await res.json();
      const tag = typeof data === 'object' && data && 'tag_name' in data ? String((data as { tag_name: unknown }).tag_name) : '';
      const url = typeof data === 'object' && data && 'html_url' in data ? String((data as { html_url: unknown }).html_url) : '';
      const latest = parse(tag);
      const current = parse(built);
      out.replaceChildren();
      if (latest && current && newer(latest, current) && url.startsWith('https://github.com/Phdhebde/Hirzla/releases/')) {
        out.append(T.newer(tag.slice(1)));
        const a = document.createElement('a');
        a.href = url;
        a.textContent = T.seeNewer(tag.slice(1));
        out.append(a);
        out.append(T.pageSoon);
      } else {
        out.textContent = T.latest(built.slice(1));
      }
    } catch {
      out.textContent = T.noAnswer;
    } finally {
      check.disabled = false;
    }
  });
}
