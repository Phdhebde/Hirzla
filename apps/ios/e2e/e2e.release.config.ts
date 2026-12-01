import type { E2EConfig } from 'e2e';
import { mobile } from '@e2e-dev/mobile';

// The same tests on the release build, as an iPhone runs it (`HIRZLA_SIMULATOR=… 
// apps/ios/scripts/install-iphone.sh` builds it): no `-hirzla-ui-test`, so the vault lives in
// the application's real directory; each test starts from cleared data (tests/fixtures.ts).
// Its own simulator, « iPhone 17e », apart from the debug runs.
export default {
  targets: [
    {
      name: 'ios-release',
      engine: mobile({ platform: 'ios', device: 'iPhone 17e' }),
      app: {
        bundleId: 'app.hirzla.ios',
        appPath: '../build/simulator/Build/Products/Release-iphonesimulator/Hirzla.app',
      },
    },
  ],
  workers: 1,
} satisfies E2EConfig;
