import { expect, test } from '@playwright/test';
import {readFileSync} from 'node:fs';
import { releaseRoom } from '../tests/support/releaseRoom';

const stages: {tour:{name:string; water?:number}}[] = JSON.parse(
  readFileSync(new URL('../../assets/maps/tour.json', import.meta.url), 'utf8'),
);

for (const mode of ['Classic shuffle','Jelly Ice Radio']) {
  test(mode+' scores through direct sockets on a separate site', async ({ page, browser }, info) => {
    const backend = String(info.project.metadata.backend);
    const sockets: string[] = [];
    page.on('websocket', socket => sockets.push(new URL(socket.url()).host));
    const guest = await browser.newContext();
    let invite: string | undefined;
    try {
      const jelly = mode === 'Jelly Ice Radio';
      await page.goto(jelly ? '/rooms/?game=jelly' : '/rooms/');
      if (jelly) {
        await page.getByLabel('Arena selection').selectOption({label:'Ice Radio'});
        await page.getByRole('combobox',{name:'Outfit',exact:true}).selectOption({label:'Skipper'});
      }
      await page.getByLabel('Player name').fill('Mint');
      await page.getByRole('button', {name: 'Create room', exact: true}).click();
      invite = await page.getByLabel('Invite link').inputValue();
      await expect(page.getByRole('button', {name: 'Ready up'})).toBeEnabled();
      await page.reload();
      await expect(page.getByLabel('Invite link')).toHaveValue(invite);
      const friend = await guest.newPage();
      await friend.goto(invite);
      await friend.getByLabel('Player name').fill('Gold');
      await friend.getByRole('button', {name: 'Join room', exact: true}).click();
      await friend.getByRole('button', {name: 'Ready up'}).click();
      await page.getByRole('button', {name: 'Ready up'}).click();
      await page.getByRole('button', {name: 'Start match'}).click();
      await expect(friend.getByLabel('Round phase')).toHaveText('Playing', {timeout: 15000});
      await expect(page.getByLabel('Round phase')).toHaveText('Playing');
      expect(sockets.length).toBeGreaterThanOrEqual(2);
      expect(new Set(sockets)).toEqual(new Set([new URL(backend).host]));
      for (const context of [page.context(), guest]) {
        expect(await context.cookies(backend)).toHaveLength(0);
        expect(await context.cookies(invite)).toEqual(expect.arrayContaining([
          expect.objectContaining({name: '__Host-skyline', httpOnly: true, sameSite: 'Strict'}),
        ]));
      }
      await friend.bringToFront();
      // A random opener and a fixed venue must both agree across sites before input.
      const arena = await friend.getByLabel('Arena', {exact:true}).innerText();
      expect(arena.trim()).not.toBe('');
      if (jelly) {
        expect(arena).toBe('Ice Radio');
        for (const client of [page,friend]) {
          await expect(client.locator('.tour-score [data-outfit="Skipper"]')).toContainText('Mint',{timeout:15000});
        }
      }
      await expect(page.getByLabel('Arena', {exact:true})).toHaveText(arena);
      await expect(friend.getByLabel('Round number')).toHaveText('Round 1');
      await friend.getByRole('region', {name:'Online ' + arena + ' arena', exact:true}).locator('canvas').focus();
      await friend.keyboard.down('ShiftLeft');
      await friend.keyboard.down('KeyD');
      // A swimmer floats for 12 seconds, then tires for 3 and loses air over 6.
      // Include the run to the edge and the round verdict on water stages only.
      const water = stages.some(s=>s.tour.name===arena && s.tour.water!=null);
      await expect(friend.getByLabel('Mint score')).toHaveText('1', {timeout: water ? 40000 : 20000});
      await expect(page.getByLabel('Mint score')).toHaveText('1');
    } finally {
      await releaseRoom(invite, [page.context(), guest]);
      await guest.close();
    }
  });
}
