import {expect, test, type Page} from '@playwright/test';

async function advance(page: Page, ticks: number) {
  return page.evaluate(n => (window as unknown as {
    advanceTicks: (ticks: number) => {
      paused: boolean; choices: number[];
      match: {phase: string; arenaTick: number; scores: number[]};
      players: {hips: number[]; grips: {region?: number; arena?: number}[]; stamina: number}[];
    };
  }).advanceTicks(n), ticks);
}

test('two players start rooftop melee by keyboard, grab, lift, release and pause', async ({page}) => {
  await page.goto('/');
  const link = page.getByRole('link',{name:'Rooftop melee'});
  await expect(link).toHaveAttribute('href','/melee/');
  await page.goto('/melee/?step');
  const start = page.getByRole('button',{name:'Start match'});
  await expect(start).toBeEnabled({timeout:15000});
  await page.keyboard.press('Space');
  await expect(start).toBeHidden();
  const opening = await advance(page,210);
  expect(opening.match.phase).toBe('playing');
  const hold = async (keys:string[], ticks:number) => {
    for (const key of keys) await page.keyboard.down(key);
    await advance(page,ticks);
    for (const key of keys) await page.keyboard.up(key);
  };
  await hold(['KeyW','KeyD','ArrowDown','ArrowLeft'],47);
  await advance(page,21);
  await hold(['KeyD','ArrowLeft'],14);
  await advance(page,22);
  await hold(['KeyW','KeyD'],16);
  await advance(page,15);
  await page.keyboard.down('KeyJ');
  await page.keyboard.down('KeyK');
  const held = await advance(page,50);
  expect(held.players[0]!.grips.every(g => g.region !== undefined)).toBe(true);
  expect(held.players[0]!.stamina).toBeLessThan(100);
  await page.keyboard.down('KeyE');
  const lifted = await advance(page,45);
  expect(lifted.players[1]!.hips[1]!).toBeGreaterThan(held.players[1]!.hips[1]! + .1);
  await page.keyboard.up('KeyJ');
  await page.keyboard.up('KeyK');
  await page.keyboard.up('KeyE');
  expect((await advance(page,1)).players[0]!.grips).toEqual([{},{}]);
  await page.keyboard.press('Escape');
  await expect(page.getByRole('button',{name:'Resume'})).toBeVisible();
  const frozen = await advance(page,120);
  expect(frozen.paused).toBe(true);
  expect(frozen.match.arenaTick).toEqual(lifted.match.arenaTick+1);
  await page.keyboard.press('Space');
  expect((await advance(page,1)).paused).toBe(false);
});

test('players cycle independent costumes and keep their selections after pausing', async ({page}) => {
  await page.goto('/melee/?step');
  const start = page.getByRole('button',{name:'Start match'});
  await expect(start).toBeEnabled({timeout:15000});
  await page.keyboard.press('KeyA');
  await expect(page.getByText('Reef shark',{exact:true})).toBeVisible();
  await page.keyboard.press('ArrowRight');
  await expect(page.getByText('Sous chef',{exact:true})).toBeVisible();
  await page.keyboard.press('Space');
  await advance(page,210);
  await page.keyboard.press('Escape');
  await expect(page.getByRole('button',{name:'Resume'})).toBeVisible();
  await expect(page.getByRole('button',{name:'Next Blue outfit'})).toBeHidden();
  await expect(page.locator('header')).toBeHidden();
  await expect(page.locator('footer')).toBeHidden();
  await page.keyboard.press('Escape');
  const result = await advance(page,1);
  expect(result.paused).toBe(false);
  expect(result.choices).toEqual([5,2]);
});
