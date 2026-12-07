import {expect, test} from '@playwright/test';
import {decodeSnapshot} from '../src/net/snapshot';
import {gripMatch} from './support/gripMatch';

test('each local kick key drives its own fighter', async ({page}) => {
  await page.goto('/playground/');
  await page.getByLabel('Test scene').selectOption('duel');
  await page.getByRole('button',{name:'Resume',exact:true}).click();
  for (const [key,name] of [['KeyF','Coral'],['KeyN','Blue']] as const) {
    await page.locator('canvas').press(key);
    await expect(page.getByLabel(name+' stamina')).toHaveText(/^9[5-9]$/);
  }
});

test('a kick moves the same native foot in both room views', async ({page:host,browser}) => {
  await gripMatch(host,browser,async (guest,start) => {
    const views = [host,guest].map(player => {
      const travel = [0,0];
      let origins: number[][] | undefined;
      player.on('websocket',ws => ws.on('framereceived',({payload}) => {
        if (!Buffer.isBuffer(payload) || payload[0] !== 2) return;
        const frame = decodeSnapshot(payload);
        if (frame.phase !== 1) return;
        const feet = [14,15].map(id => frame.bodies.get(id)!.position);
        if (!origins || frame.fighters[0]!.stamina === 100) origins = feet;
        else feet.forEach((foot, side) => {
          travel[side] = Math.max(travel[side]!,Math.hypot(...foot.map((v,i)=>v-origins![side]![i]!)));
        });
      }));
      return travel;
    });
    await start();
    await host.locator('canvas').press('KeyF');
    await expect.poll(() => [0,1].some(side => views.every(travel => travel[side]! > .15))).toBe(true);
  });
});
