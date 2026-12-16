import {expect,test} from '@playwright/test';
import {releaseRoom} from './support/releaseRoom';

test('a host can pick a Jelly venue, set the series and reconnect to a shared costumed match',async({page:host,browser},info)=>{
  const guest=await browser.newContext({viewport:{width:840,height:520}});
  let invite='';
  try {
    await host.goto('/rooms/?game=jelly');
    await host.getByLabel('Player name').fill('Melon');
    await host.getByLabel('Arena selection').selectOption('4');
    await host.getByRole('combobox',{name:'Outfit',exact:true}).selectOption('23');
    await host.getByLabel('Series target').selectOption('5');
    await host.getByRole('button',{name:'Create room',exact:true}).click();
    invite=await host.getByLabel('Invite link').inputValue();
    const friend=await guest.newPage();
    await friend.goto(invite);
    await friend.getByLabel('Player name').fill('Blue');
    await friend.getByRole('combobox',{name:'Outfit',exact:true}).selectOption('3');
    await friend.getByRole('button',{name:'Join room',exact:true}).click();
    await expect(friend.getByText('First to 5 wins')).toBeVisible();
    for(const p of [friend,host]){
      await p.getByRole('button',{name:'Ready up'}).click();
      await expect(p.getByRole('button',{name:'Cancel ready'})).toBeVisible({timeout:16000});
    }
    await host.getByRole('button',{name:'Start match'}).click();
    async function verify(p:typeof host) {
      await expect(p.getByLabel('Arena',{exact:true})).toHaveText('Orchid Central',{timeout:18000});
      await expect(p.locator('.tour-score [data-outfit="Wind-up"]')).toContainText('Melon',{timeout:18000});
      await expect(p.locator('.tour-score [data-outfit="Sous chef"]')).toContainText('Blue');
      await expect(p.locator('.online-scene canvas[tabindex="0"]')).toBeVisible({timeout:15000});
      await expect(p.getByLabel('Round phase')).toHaveText('Playing');
    }
    await Promise.all([verify(host),verify(friend)]);
    await host.screenshot({path:info.outputPath('jelly-online.png')});
    await friend.reload();
    await verify(friend);
    await friend.bringToFront();
    await friend.locator('canvas').focus();
    await friend.keyboard.down('ShiftLeft');
    await friend.keyboard.down('KeyD');
    for(const p of [host,friend]) await expect(p.getByLabel('Melon score')).toHaveText('1',{timeout:25000});
  } finally {
    try {await releaseRoom(invite,[host.context(),guest]);} finally {await guest.close();}
  }
});

test('changing venue and win target starts the selected local match',async({page})=>{
  await page.goto('/melee/?step');
  await expect(page.getByRole('button',{name:'Start match'})).toBeEnabled({timeout:18000});
  await page.getByRole('button',{name:'Choose stage'}).click();
  await page.getByRole('button',{name:'Orbital Dock',exact:true}).click();
  await page.getByRole('combobox',{name:'Series',exact:true}).selectOption('7');
  await page.getByRole('button',{name:'Ready',exact:true}).click();
  await page.getByRole('button',{name:'Change player one color'}).click();
  await page.getByRole('button',{name:'Start match'}).click();
  await expect(page.locator('header')).toBeVisible({timeout:15000});
  const m=await page.evaluate(()=> (window as unknown as {advanceTicks:(n:number)=>{match:{mapId:string;wins:number;phase:string}}}).advanceTicks(210).match);
  expect(m.mapId).toBe('orbital-dock');
  await expect(page.locator('main canvas')).toHaveAccessibleName('Orbital Dock melee');
  expect(m.wins).toBe(7);
  expect(m.phase).toBe('playing');
  await expect(page.locator('header')).toContainText('Gold');
});
