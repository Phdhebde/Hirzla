/** Best-effort OS detection (User-Agent Client Hints first, then the User-Agent string).
 *  Used only to highlight a download card; nothing is hidden and nothing is sent anywhere. */
export type DetectedOs = 'windows' | 'macos' | 'linux' | 'android' | 'ios' | 'unknown';

interface UaData { platform?: string; mobile?: boolean }

export function detectOs(): DetectedOs {
  const uad = (navigator as Navigator & { userAgentData?: UaData }).userAgentData;
  const p = (uad?.platform ?? '').toLowerCase();
  if (p) {
    if (p.includes('android')) return 'android';
    if (p.includes('windows')) return 'windows';
    if (p.includes('mac')) return 'macos';
    if (p.includes('chrome os') || p.includes('chromeos')) return 'unknown';
    if (p.includes('linux')) return 'linux';
  }
  const ua = navigator.userAgent;
  if (/android/i.test(ua)) return 'android';
  if (/iphone|ipad|ipod/i.test(ua)) return 'ios';
  // iPadOS reports a Mac user agent; touch support tells them apart.
  if (/macintosh|mac os x/i.test(ua)) return navigator.maxTouchPoints > 1 ? 'ios' : 'macos';
  if (/windows/i.test(ua)) return 'windows';
  if (/linux|x11/i.test(ua)) return 'linux';
  return 'unknown';
}

export const OS_LABEL: Record<DetectedOs, string> = {
  windows: 'Windows',
  macos: 'macOS',
  linux: 'Linux',
  android: 'Android',
  ios: 'iOS',
  unknown: '',
};
