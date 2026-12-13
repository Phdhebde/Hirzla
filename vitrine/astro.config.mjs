// Hirzla — site vitrine (hirzla.fr). Static output only: the OVH free hosting has no
// server-side code. Every script and stylesheet is emitted as an external file so that the
// Content-Security-Policy needs neither 'unsafe-inline' nor 'unsafe-eval' (public/.htaccess).
import { defineConfig } from 'astro/config';
import { fileURLToPath } from 'node:url';

const repoRoot = fileURLToPath(new URL('..', import.meta.url));

export default defineConfig({
  site: 'https://hirzla.fr',
  output: 'static',
  trailingSlash: 'always',
  build: {
    format: 'directory',
    inlineStylesheets: 'never',
    assets: '_astro',
  },
  // No prefetch, no dev toolbar in the build, no telemetry is sent by the build itself
  // (disable it locally with `npx astro telemetry disable`).
  prefetch: false,
  devToolbar: { enabled: false },
  compressHTML: true,
  i18n: {
    locales: ['fr', 'en', 'es', 'it', 'de'],
    defaultLocale: 'fr',
    routing: { prefixDefaultLocale: false },
  },
  image: {
    // Images are optimised at build time by sharp; nothing is fetched remotely.
    domains: [],
    remotePatterns: [],
  },
  vite: {
    build: {
      // Never inline a script or an asset as a data: URI or inline <script>.
      assetsInlineLimit: 0,
      cssCodeSplit: true,
    },
    server: {
      // The brand tokens and the app screenshots live outside vitrine/.
      fs: { allow: [repoRoot] },
    },
  },
});
