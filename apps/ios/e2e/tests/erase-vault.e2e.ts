import { describe } from '@e2e-dev/mobile';
import { expect } from 'e2e';

import { MASTER, SECOND, confirmWith, createVault, openErasure, test } from './fixtures.ts';

/** The banner of a refused second confirmation. */
const REFUSED = "Mot de passe maître incorrect. Rien n'a été supprimé.";

// Erasing a vault from the iPhone (ADR 0091, docs/api-locale.md § 26): two confirmations, the
// second one the master password; nothing erased on a refused password.
describe('Supprimer un coffre', () => {
  test('a wrong master password erases nothing and keeps the sheet open', async ({ app, screen }) => {
    await app.open();
    await createVault(screen);
    await openErasure(screen);

    await confirmWith(screen, 'pas-le-bon-mot-de-passe');

    await expect(screen.getByText(REFUSED)).toBeVisible({ timeout: 60_000 });
    // The sheet stays, its field ready for another try (the keyboard hides the button).
    await expect(screen.getByTestId('erase.password')).toBeVisible();
  });

  test('cancelling after a refused password shows the vault locked, not erased', async ({ app, screen }) => {
    await app.open();
    await createVault(screen);
    await openErasure(screen);
    await confirmWith(screen, 'pas-le-bon-mot-de-passe');
    await screen.getByText(REFUSED).waitFor({ timeout: 60_000 });

    await screen.getByRole('button', 'Annuler').tap();
    await screen.getByRole('button', 'Fermer').tap();

    await expect(screen.getByTestId('unlock.password')).toBeVisible({ timeout: 30_000 });
    await expect(screen.getByTestId('create.password')).not.toBeVisible();
  });

  test('the only vault erased leads back to the creation of a vault', async ({ app, screen }) => {
    await app.open();
    await createVault(screen);
    await openErasure(screen);

    await confirmWith(screen, MASTER);

    await expect(screen.getByTestId('create.password')).toBeVisible({ timeout: 60_000 });
  });

  test('erasing one more vault shows the first one again, untouched', async ({ app, screen }) => {
    await app.open();
    await createVault(screen);
    await screen.getByTestId('vault.add').tap();
    await screen.getByTestId('form.title').fill('Banque personnelle');
    await screen.getByTestId('form.save').tap();
    await screen.getByTestId('entry.Banque personnelle').waitFor({ timeout: 30_000 });
    // One more vault: it becomes the active one, locked; open it.
    await screen.getByTestId('vault.switcher').tap();
    await screen.getByTestId('switcher.new').tap();
    await screen.getByTestId('newvault.alias').fill('Client X');
    await screen.getByTestId('newvault.password').fill(SECOND);
    await screen.getByTestId('newvault.confirmation').fill(SECOND);
    await screen.getByTestId('newvault.create').tap();
    await screen.getByTestId('unlock.password').fill(SECOND);
    await screen.getByTestId('unlock.submit').tap();
    await screen.getByTestId('vault.settings').waitFor({ timeout: 60_000 });
    await openErasure(screen);

    await confirmWith(screen, SECOND);

    await expect(screen.getByTestId('entry.Banque personnelle')).toBeVisible({ timeout: 60_000 });
  });
});
