/**
 * Password generator page. Everything runs here, in the browser: crypto.getRandomValues
 * only, no request, nothing stored (not even the settings).
 */
import {
  generate, estimate, PROFILES, RULES, GeneratorError, quantumBits, type Spec, type Mode,
} from '../lib/generator';
import { strings, pageLang, pageLocale } from '../i18n/client';

const T = strings();
const LOCALE = pageLocale();

const root = document.querySelector<HTMLElement>('[data-generateur]');
if (root) init(root);

function init(root: HTMLElement): void {
  const $ = <T extends Element>(sel: string) => root.querySelector<T>(sel);
  const $$ = <T extends Element>(sel: string) => [...root.querySelectorAll<T>(sel)];
  const out = $<HTMLOutputElement>('[data-valeur]')!;
  const err = $<HTMLElement>('[data-erreur]')!;
  const bitsC = $<HTMLElement>('[data-bits-classique]')!;
  const bitsQ = $<HTMLElement>('[data-bits-quantique]')!;
  const barC = $<HTMLElement>('[data-barre-classique]')!;
  const barQ = $<HTMLElement>('[data-barre-quantique]')!;
  const profile = $<HTMLSelectElement>('[data-profil]')!;

  const mode = (): Mode => ($<HTMLInputElement>('input[name="mode"]:checked')?.value ?? 'characters') as Mode;
  const num = (sel: string) => Number($<HTMLInputElement>(sel)?.value ?? 0);
  const checked = (sel: string) => !!$<HTMLInputElement>(sel)?.checked;

  function charactersSpec(): Spec {
    let classes = 0;
    for (const c of $$<HTMLInputElement>('[data-famille]')) if (c.checked) classes |= Number(c.dataset['famille']);
    const mins = $$<HTMLInputElement>('[data-minimum]').map((i, k) => ((classes >> k) & 1 ? Number(i.value) : 0));
    let rules = 0;
    for (const c of $$<HTMLInputElement>('[data-regle]')) if (c.checked) rules |= Number(c.dataset['regle']);
    const p = PROFILES.find((x) => x.id === profile.value);
    return {
      mode: 'characters',
      length: num('[data-c="length"]'),
      classes,
      minimums: [mins[0] ?? 0, mins[1] ?? 0, mins[2] ?? 0, mins[3] ?? 0],
      symbols: p?.spec.symbols ?? null,
      rules,
    };
  }

  function spec(): Spec {
    switch (mode()) {
      case 'passphrase':
        return {
          mode: 'passphrase',
          words: num('[data-p="words"]'),
          separator: $<HTMLSelectElement>('[data-p="separator"]')?.value ?? '-',
          capitalize: checked('[data-p="capitalize"]'),
          digits: num('[data-p="digits"]'),
        };
      case 'pronounceable':
        return {
          mode: 'pronounceable',
          syllables: num('[data-r="syllables"]'),
          capitalize: checked('[data-r="capitalize"]'),
          digits: num('[data-r="digits"]'),
          rules: checked('[data-r="ambigus"]') ? RULES.NO_AMBIGUOUS : 0,
        };
      case 'pin':
        return {
          mode: 'pin',
          length: num('[data-n="length"]'),
          rules: (checked('[data-n="repetition"]') ? RULES.NO_REPEAT : 0) | (checked('[data-n="suite"]') ? RULES.NO_SEQUENCE : 0),
        };
      case 'template':
        return {
          mode: 'template',
          template: $<HTMLInputElement>('[data-t="template"]')?.value ?? '',
          rules: (checked('[data-t="ambigus"]') ? RULES.NO_AMBIGUOUS : 0) | (checked('[data-t="touches"]') ? RULES.SAME_KEYS : 0) | (checked('[data-t="repetition"]') ? RULES.NO_REPEAT : 0),
        };
      default:
        return charactersSpec();
    }
  }

  const fmt = (b: number) => `${b.toLocaleString(LOCALE, { minimumFractionDigits: 1, maximumFractionDigits: 1 })} bits`;
  function showEntropy(bits: number | null): void {
    if (bits === null) {
      bitsC.textContent = '—';
      bitsQ.textContent = '—';
      barC.style.width = '0';
      barQ.style.width = '0';
      return;
    }
    const q = quantumBits(bits);
    bitsC.textContent = fmt(Math.floor(bits * 10) / 10);
    bitsQ.textContent = fmt(Math.floor(q * 10) / 10);
    // Scale: 0 to 256 bits. CSSOM writes are allowed by the CSP (no style attribute parsing).
    barC.style.width = `${Math.min(100, (bits / 256) * 100)}%`;
    barQ.style.width = `${Math.min(100, (q / 256) * 100)}%`;
  }

  function showError(e: unknown): void {
    err.hidden = false;
    // The messages of the port are in French, like those of hirzla-core: other languages
    // get a translated summary.
    if (!(e instanceof GeneratorError)) err.textContent = T.generationFailed;
    else if (pageLang() === 'fr') err.textContent = e.message;
    else err.textContent = e.code === 'invalid-input' ? T.invalidSettings : T.generationFailed;
    out.textContent = '';
    showEntropy(null);
  }

  function run(): void {
    try {
      const g = generate(spec());
      err.hidden = true;
      out.textContent = g.value;
      showEntropy(g.entropyBits);
    } catch (e) {
      showError(e);
    }
  }

  function preview(): void {
    try {
      const e = estimate(spec());
      err.hidden = true;
      showEntropy(e.entropyBits);
    } catch (e) {
      showError(e);
    }
  }

  function applyProfile(): void {
    const p = PROFILES.find((x) => x.id === profile.value);
    if (!p) return;
    const s = p.spec;
    const len = $<HTMLInputElement>('[data-c="length"]')!;
    len.max = String(Math.max(64, s.length));
    len.value = String(s.length);
    $$<HTMLInputElement>('[data-famille]').forEach((c) => { c.checked = (s.classes & Number(c.dataset['famille'])) !== 0; });
    $$<HTMLInputElement>('[data-minimum]').forEach((i, k) => { i.value = String(s.minimums[k] ?? 0); });
    $$<HTMLInputElement>('[data-regle]').forEach((c) => { c.checked = ((s.rules ?? 0) & Number(c.dataset['regle'])) !== 0; });
  }

  function syncPanels(): void {
    for (const panel of $$<HTMLElement>('[data-panneau]')) panel.hidden = panel.dataset['panneau'] !== mode();
  }

  function syncLabels(): void {
    const pairs: [string, string][] = [['longueur', '[data-c="length"]'], ['mots', '[data-p="words"]'], ['syllabes', '[data-r="syllables"]'], ['pin', '[data-n="length"]']];
    for (const [k, sel] of pairs) {
      const target = $<HTMLElement>(`[data-afficher="${k}"]`);
      if (target) target.textContent = `: ${$<HTMLInputElement>(sel)?.value ?? ''}`;
    }
  }

  root.addEventListener('change', (e) => {
    const t = e.target as HTMLElement;
    if (t === profile) applyProfile();
    else if (t.closest('[data-panneau="characters"]')) profile.value = 'perso';
    syncPanels();
    syncLabels();
    run();
  });
  root.addEventListener('input', (e) => {
    const t = e.target as HTMLInputElement;
    if (t.type === 'range' || t.type === 'text') {
      if (t.closest('[data-panneau="characters"]')) profile.value = 'perso';
      syncLabels();
      preview();
    }
  });
  $<HTMLButtonElement>('[data-generer]')!.addEventListener('click', run);

  const copy = $<HTMLButtonElement>('[data-copier]')!;
  const copyLabel = $<HTMLElement>('[data-libelle-copie]')!;
  copy.addEventListener('click', async () => {
    const v = out.textContent ?? '';
    if (!v) return;
    try {
      await navigator.clipboard.writeText(v);
      copyLabel.textContent = T.copied;
    } catch {
      copyLabel.textContent = T.copyFailedSelect;
    }
    setTimeout(() => { copyLabel.textContent = T.copy; }, 1800);
  });

  applyProfile();
  syncPanels();
  syncLabels();
  run();
}
