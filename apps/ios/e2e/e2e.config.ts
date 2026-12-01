import type { E2EConfig } from 'e2e';
import { mobile } from '@e2e-dev/mobile';

// End-to-end tests of the iOS application (ADR 0090) with e2e (https://e2e.com), scripted
// only: no model gateway, so nothing leaves this machine (CLAUDE.md, rule 7).
//
// - The application is the debug build of `npm run build:app`: `-hirzla-ui-test` gives each
//   launch a fresh vault in a temporary directory, never the vault of the simulator.
// - The simulator « Hirzla e2e » is dedicated to these tests (`npm run simulator`), so a run
//   never drives the simulator someone uses by hand.
export default {
  targets: [
    {
      name: 'ios',
      engine: mobile({ platform: 'ios', device: 'Hirzla e2e' }),
      app: {
        bundleId: 'app.hirzla.ios',
        appPath: '../build/e2e/Build/Products/Debug-iphonesimulator/Hirzla.app',
        launchArguments: ['-hirzla-ui-test'],
      },
    },
  ],
  workers: 1,
} satisfies E2EConfig;
