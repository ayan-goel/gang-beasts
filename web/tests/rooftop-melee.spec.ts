import {expect, test, type Page} from '@playwright/test';

async function advance(page: Page, ticks: number) {
  return page.evaluate(n => (window as unknown as {
    advanceTicks: (ticks: number) => {
      paused: boolean; choices: number[]; latestHit?: {action:string;defender:number};
      match: {phase: string; arenaTick: number; scores: number[]};
      players: {hips: number[]; head:number[]; health:number; grips: {region?: number; arena?: number}[]; stamina: number}[];
    };
  }).advanceTicks(n), ticks);
}

test('two players start rooftop melee by keyboard, grab, lift, release and pause', async ({page}) => {
  await page.goto('/');
  const link = page.getByRole('link',{name:'Local melee'});
  await expect(link).toHaveAttribute('href','/melee/');
  await page.goto('/melee/?step');
  const start = page.getByRole('button',{name:'Start match'});
  await expect(start).toBeEnabled({timeout:15000});
  await page.keyboard.press('Space');
  await expect(start).toBeHidden();
  const opening = await advance(page,210);
  expect(opening.match.phase).toBe('playing');
  await approach(page);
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
  const launched=await advance(page,37);
  const from=lifted.players[1]!.hips, to=launched.players[1]!.hips;
  expect(Math.hypot(to[0]!-from[0]!,to[2]!-from[2]!)).toBeGreaterThan(2.7);
  await page.keyboard.press('Escape');
  await expect(page.getByRole('button',{name:'Resume'})).toBeVisible();
  const frozen = await advance(page,120);
  expect(frozen.paused).toBe(true);
  expect(frozen.match.arenaTick).toEqual(launched.match.arenaTick);
  await page.keyboard.press('Space');
  expect((await advance(page,1)).paused).toBe(false);
});

test('players cycle independent costumes and keep their selections after pausing', async ({page}) => {
  await page.goto('/melee/?step');
  const start = page.getByRole('button',{name:'Start match'});
  await expect(start).toBeEnabled({timeout:15000});
  await expect(page.getByText('Heartbreaker',{exact:true})).toBeVisible();
  await expect(page.getByText('Heart knit',{exact:true})).toBeVisible();
  await page.keyboard.press('KeyA');
  await expect(page.getByText('Wind-up',{exact:true})).toBeVisible();
  await page.keyboard.press('ArrowRight');
  await expect(page.getByText('Love notes',{exact:true})).toBeVisible();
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
  expect(result.choices).toEqual([23,26]);
});

// Replay the same camera-relative approach for strikes and grips. A target
// spawned facing the striker would hide the lateral error of keyboard motion.
async function approach(page:Page) {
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
}

for (const [key,action] of [['KeyQ','headbutt'],['KeyJ','punch']] as const) {
  test('keyboard '+action+' displaces the other fighter and keeps the attacker upright',async({page})=>{
    await page.goto('/melee/?step');
    await expect(page.getByRole('button',{name:'Start match'})).toBeEnabled({timeout:15000});
    await page.keyboard.press('Space');
    await advance(page,210);
    await approach(page);
    const before=await advance(page,0);
    await page.keyboard.down(key);
    await advance(page,3);
    await page.keyboard.up(key);
    const after=await advance(page,39);
    expect(after.latestHit).toMatchObject({action,defender:1});
    expect(after.players[1]!.health).toBeLessThan(before.players[1]!.health);
    expect(after.players[1]!.hips[0]!-before.players[1]!.hips[0]!).toBeGreaterThan(.1);
    expect(after.players[0]!.head[1]!).toBeGreaterThan(1.);
    if(action==='headbutt') {
      // Follow an actual knockout through the whole pickup. A preattached
      // standing grip would miss the low reach and the opposite ankle hold.
      expect(after.players[1]!.health).toBe(0);
      await page.keyboard.down('KeyJ');
      await page.keyboard.down('KeyK');
      await page.keyboard.down('KeyD');
      await advance(page,68);
      await page.keyboard.up('KeyD');
      // The stronger hit changes the fall angle. Require both hands to
      // close within a third of a second after the approach stops.
      const floor=await advance(page,20);
      expect(floor.players[1]!.hips[1]!).toBeLessThan(.35);
      expect(floor.players[0]!.grips.every(g=>g.region!==undefined)).toBe(true);
      await page.keyboard.down('KeyE');
      const carry=await advance(page,38);
      expect(carry.players[1]!.hips[1]!).toBeGreaterThan(.8);
      expect(carry.players[0]!.head[1]!).toBeGreaterThan(1.);
      for(const key of ['KeyJ','KeyK','KeyE']) await page.keyboard.up(key);
      expect((await advance(page,1)).players[0]!.grips).toEqual([{},{}]);
    }
  });
}

test('a standing headbutt that misses costs no health and recovers on foot',async({page})=>{
  await page.goto('/melee/?step');
  await expect(page.getByRole('button',{name:'Start match'})).toBeEnabled({timeout:15000});
  await page.keyboard.press('Space');
  await advance(page,210);
  await page.keyboard.press('KeyQ');
  const after=await advance(page,29);
  expect(after.players[0]!.head[1]!).toBeGreaterThan(1.);
  expect(after.players[0]!.health).toBe(100);
  expect(after.latestHit).toBeUndefined();
});

test('two ring-outs a fraction of a second apart show DRAW then restart with neither player scoring',async({page})=>{
  await page.goto('/melee/?step');
  await expect(page.getByRole('button',{name:'Start match'})).toBeEnabled({timeout:18000});
  await page.keyboard.press('Space');
  await advance(page,210);
  await page.keyboard.down('ShiftLeft');
  await page.keyboard.down('KeyA');
  await advance(page,12);
  await page.keyboard.down('ShiftRight');
  await page.keyboard.down('ArrowRight');
  const result=await advance(page,310);
  expect(result.match.phase).toBe('round_results');
  expect(result.match.scores).toEqual([0,0]);
  await expect(page.getByRole('heading',{name:'DRAW',exact:true})).toBeVisible();
  await expect(page.getByText('No point awarded')).toBeVisible();
  const next=await advance(page,300);
  expect(next.match.phase).toBe('countdown');
  expect(next.match.scores).toEqual([0,0]);
  await expect(page.locator('#draw-screen')).toBeHidden();
});
