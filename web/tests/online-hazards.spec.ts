import { breakawayPans, observeWarningAudio, warningSamples, windVoices } from './support/warningAudio';
import { arenaMeshes, observeArenaMeshes } from './support/arenaMeshes';
import {releaseRoom} from './support/releaseRoom';
import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';
import type { SkylineMap } from '../src/rendering/SkylineView';
const catalog: SkylineMap[] = JSON.parse(readFileSync(new URL('../../assets/maps/tour.json', import.meta.url), 'utf8'));
const liftCenters = catalog.find(m => m.id === 'express-lifts')!.objects.filter(o => o.art === 'lift-car').map(o => o.center.map(Math.fround));

test('the online rooftop warns both players before each hazard and clears the warning at round end', async ({page:host, browser}) => {
  test.setTimeout(300_000);
  const profile = await browser.newContext();
  await Promise.all([observeWarningAudio(host), observeArenaMeshes(host)]);
  await host.goto('/rooms/');
  await host.getByLabel('Player name').fill('Mint');
  await host.getByRole('button', {name:'Create room', exact:true}).click();
  const invite = new URL(await host.getByLabel('Invite link').inputValue());
  try {
    const guest = await profile.newPage();
    await Promise.all([observeWarningAudio(guest), observeArenaMeshes(guest)]);
    await guest.goto(invite.href);
    await guest.getByLabel('Player name').fill('Blue');
    await guest.getByRole('button', {name:'Join room', exact:true}).click();
    for (const player of [guest,host]) await player.getByRole('button', {name:'Ready up'}).click();
    await host.getByRole('button', {name:'Start match'}).click();
    const players = [host,guest];
    const reloadGuest = async () => {
      await guest.reload();
      // Both reloads should restore Blue's own seat before checking its live warnings.
      await expect(guest.getByRole('heading', {name:'Playing as Blue'})).toBeVisible({timeout:15_000});
    };
    const notices = players.map(player => player.getByRole('status', {name:'Arena hazard'}));
    for (const notice of notices) await expect(notice).toHaveText('');
    let hostCues = 0;
    for (const [message, deadline] of [
      ['West walkway failing', 110_000],
      ['East walkway failing', 45_000],
      ['High winds approaching', 45_000],
      ['Sudden death · Crosswind', 45_000],
    ] as const) {
      await Promise.all(notices.map(notice => expect(notice).toHaveText(message, {timeout:deadline})));
      await expect.poll(() => warningSamples(host)).toHaveLength(++hostCues);
      if (message !== 'Sudden death · Crosswind') {
        for (const player of players) expect(await windVoices(player)).toEqual({started:0,active:0});
      } else {
        await Promise.all(players.map(player => expect.poll(() => windVoices(player)).toEqual({started:1,active:1})));
        await Promise.all(players.map(player => expect.poll(async () =>
          (await arenaMeshes(player)).filter(mesh => !mesh.visible).map(mesh => mesh.name)
        ).toEqual(['panel-8', 'panel-9'])));
      }
      if (message === 'West walkway failing') {
        await Promise.all(players.map(player => expect.poll(async () =>
          (await arenaMeshes(player)).filter(mesh => mesh.visible && mesh.emissive !== 0).map(mesh => mesh.name)
        ).toEqual(['panel-8'])));
        await expect.poll(() => warningSamples(guest)).toHaveLength(1);
      }
      if (message === 'East walkway failing') {
        await expect.poll(() => warningSamples(guest)).toHaveLength(2);
        for (const player of players) await expect.poll(() => breakawayPans(player)).toHaveLength(1);
        await reloadGuest();
        await expect(notices[1]!).toHaveText(message);
        await guest.bringToFront();
        await guest.locator('canvas').press('KeyX');
        expect(await warningSamples(guest)).toHaveLength(0);
        expect(await breakawayPans(guest)).toEqual([]);
      }
      if (message === 'High winds approaching') {
        await expect.poll(() => breakawayPans(host)).toHaveLength(2);
        await expect.poll(() => breakawayPans(guest)).toHaveLength(1);
      }
    }
    const [west,east] = await breakawayPans(host);
    expect(west! * east!).toBeLessThan(0);
    await expect.poll(() => warningSamples(guest)).toEqual([{wave:'sine',state:'running'}, {wave:'sine',state:'running'}]);
    await reloadGuest();
    await expect(notices[1]!).toHaveText('Sudden death · Crosswind');
    await guest.bringToFront();
    await guest.locator('canvas').press('KeyX');
    await expect.poll(() => windVoices(guest)).toEqual({started:1,active:1});
    expect(await warningSamples(guest)).toHaveLength(0);
    await Promise.all(players.map(async player => {
      await expect(player.getByLabel('Round phase')).toHaveText('Round results', {timeout:45_000});
      await expect.poll(() => windVoices(player)).toEqual({started:1,active:0});
      await expect(player.getByRole('status', {name:'Arena hazard'})).toHaveText('');
      const scores = await player.getByLabel(/^(Mint|Blue) score$/).allTextContents();
      expect(scores).toHaveLength(2);
      await expect(player.getByLabel('Round number')).toHaveText('Round 2', {timeout:10_000});
      await expect(player.getByLabel('Round phase')).toHaveText('Countdown');
      // Seed four advances to Express Lifts. Its two cars start level and replace the rooftop panels.
      await expect(player.getByLabel('Arena',{exact:true})).toHaveText('Express Lifts');
      await expect.poll(() => player.evaluate(() => {
        const scene = window.skylineScenes.map(ref => ref.deref()).find(s => s?.getObjectByName('lift-car'));
        if (!scene) return [];
        const cars: number[][] = [];
        scene.traverse(node => { if (node.name === 'lift-car' && node.visible) cars.push(node.position.toArray()); });
        return cars;
      })).toEqual(liftCenters);
      await expect(player.getByRole('status', {name:'Arena hazard'})).toHaveText('');
      await expect(player.getByLabel(/^(Mint|Blue) score$/)).toHaveText(scores);
      await expect(player.getByLabel('Round phase')).toHaveText('Playing', {timeout:10_000});
      await expect(player.getByLabel(/^(Mint|Blue) eliminated$/)).toHaveCount(0);
    }));
  } finally {
    try {
      await releaseRoom(invite.href,[host.context(),profile]);
    } finally { await profile.close(); }
  }
});
