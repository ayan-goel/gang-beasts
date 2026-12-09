import { expect, test, type Page } from '@playwright/test';
import { gripPitches, observeWarningAudio } from './support/warningAudio';
import { decodeSnapshot } from '../src/net/snapshot';
import { gripMatch, keyboardApproach } from './support/gripMatch';

// Both views share the runner's compositor during a 25-second uninterrupted hold.
test.use({viewport:{width:640, height:480}});

function observeFatigue(page: Page) {
  const record = {dx: 0, dz: 0, target: 0, minimumHeld: 100, releasedTired: false, refilled: false, reattached: false};
  page.on('websocket', socket => socket.on('framereceived', ({payload}) => {
    if (!Buffer.isBuffer(payload) || payload[0] !== 2) return;
    const frame = decodeSnapshot(payload);
    const owner = frame.fighters[0]!;
    const self = frame.bodies.get(3)!.position, opponent = frame.bodies.get(19)!.position;
    record.dx = opponent[0] - self[0];
    record.dz = opponent[2] - self[2];
    record.target = owner.grips[0];
    if (owner.grips[0]) {
      record.minimumHeld = Math.min(record.minimumHeld, owner.stamina);
      if (record.releasedTired) record.reattached = true;
    } else if (record.minimumHeld < 1) {
      record.releasedTired = true;
      if (owner.stamina === 100) record.refilled = true;
    }
  }));
  return record;
}

test('owner and opponent see a tiring grip, its release and stamina recovery', async ({page: host, browser}) => {
  await gripMatch(host, browser, async (guest, start) => {
    const pages = [host, guest];
    const records = pages.map(observeFatigue);
    await Promise.all(pages.map(observeWarningAudio));
    await start();
    await host.keyboard.down('KeyJ');
    // A debugging relay can delay a held input past its real 250 ms expiry. Steer with
    // ordinary keys so this measures fatigue over the same socket that players use.
    const owner = records[0]!;
    const steer = keyboardApproach(host, owner);
    try {
      await expect.poll(async () => {
        await steer(!!owner.target);
        return owner.target >= 17 && owner.target <= 31;
      }, {intervals:[50], timeout:25_000}).toBe(true);
    } finally { await steer(true); }
    await Promise.all(pages.map(async page => {
      await expect(page.getByLabel('Mint grips')).toContainText('Blue', {timeout: 25_000});
      await expect(page.getByRole('meter', {name: 'Mint stamina'})).toBeVisible();
      await expect(page.getByRole('meter', {name: 'Blue stamina'})).toHaveCount(0);
      await expect(page.getByText('Low stamina', {exact: true})).toBeVisible({timeout: 30_000});
      await expect(page.getByLabel('Mint grips')).toBeVisible();
      await expect(page.getByLabel('Mint grips')).toHaveCount(0, {timeout: 10_000});
      await expect(page.getByRole('meter', {name: 'Mint stamina'})).toBeVisible();
      await expect(page.getByRole('meter', {name: 'Mint stamina'})).toHaveCount(0, {timeout: 10_000});
    }));
    await expect.poll(() => records.every(r => r.refilled)).toBe(true);
    expect(records.every(r => !r.reattached)).toBe(true);
    for (const page of pages) expect(await gripPitches(page)).toEqual([320,145,180]);
    await host.keyboard.up('KeyJ');
  });
});
