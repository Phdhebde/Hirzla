import { test as base } from '@e2e-dev/mobile';
import { expect } from 'e2e';

/** A master password for the vaults of these tests only: each launch has a fresh vault. */
export const MASTER = 'Mot-de-passe-e2e-3c7a-suppression';
/** The master password of one more vault. */
export const SECOND = 'Mot-de-passe-e2e-88e0-second-coffre';

export const test = base.extend<{ fresh: void }, { installed: void }>({
  // Every test from cleared data: the release build keeps its vault between launches.
  fresh: [
    async ({ app }, use) => {
      await app.clearState();
      await use();
    },
    { auto: true },
  ],
  // The build of `npm run build:app`, installed again once per worker: never a stale one.
  installed: [
    async ({ device }, use) => {
      await device.installApp(undefined, { reinstall: true });
      await use();
    },
    { scope: 'worker', auto: true },
  ],
});

type Screen = Parameters<Parameters<typeof test>[1]>[0]['screen'];

/** Creates the first vault of a fresh launch; it is then open. */
export async function createVault(screen: Screen): Promise<void> {
  await screen.getByTestId('create.password').fill(MASTER);
  await screen.getByTestId('create.confirmation').fill(MASTER);
  await screen.getByTestId('create.submit').tap();
  await screen.getByTestId('vault.add').waitFor({ timeout: 60_000 });
}

/** Opens the settings, then the erasure sheet, and passes its first confirmation, held back
 * 5 seconds (ADR 0091). */
export async function openErasure(screen: Screen): Promise<void> {
  await screen.getByTestId('vault.settings').tap();
  await screen.scrollTo('bottom');
  await screen.getByTestId('settings.erase').tap();
  const confirm = screen.getByTestId('erase.confirm');
  await expect(confirm).toBeEnabled({ timeout: 15_000 });
  await confirm.tap();
}

/** The second confirmation: the master password, then « Supprimer avec le mot de passe ». */
export async function confirmWith(screen: Screen, password: string): Promise<void> {
  await screen.getByTestId('erase.password').fill(password);
  await screen.getByTestId('erase.withPassword').tap();
}
