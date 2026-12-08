import { expect, test, type Page } from '@playwright/test';
import { decodeSnapshot, type Snapshot } from '../src/net/snapshot';
import { gripMatch } from './support/gripMatch';
import { silhouettePixels } from './support/silhouettePixels';
import { observeArenaMeshes } from './support/arenaMeshes';
import type { SkinnedMesh } from 'three';

if (process.platform === 'darwin') test.use({launchOptions: {args: ['--use-gl=angle', '--use-angle=metal']}});

declare global {
  interface Window { westHangFrame?: HTMLCanvasElement }
}

async function captureHangOnDraw(page: Page) {
  await page.evaluate(() => {
    const scene = window.skylineScenes.map(ref => ref.deref()).find(s => s?.getObjectByName('deck-1'));
    const skin = scene?.getObjectByName('RoofCrew') as SkinnedMesh | undefined;
    const pelvis = skin?.skeleton.getBoneByName('pelvis');
    if (!scene || !pelvis) throw new Error('Missing fighter in the drawn rooftop scene');
    const after = scene.onAfterRender;
    scene.onAfterRender = function (...args) {
      after.apply(this,args);
      const pose = pelvis.matrixWorld.elements;
      if (pose[12] >= -10 || pose[13] >= -.4 || !document.querySelector('[aria-label="Mint grips"]')?.textContent?.includes('roof edge')) return;
      // Save the actual hanging frame. Encoding it or waiting for the other client’s
      // GPU must not decide when the player presses the pull-up control.
      const canvas = args[0].domElement;
      const saved = document.createElement('canvas');
      saved.width = canvas.clientWidth; saved.height = canvas.clientHeight;
      saved.getContext('2d')!.drawImage(canvas,0,0,saved.width,saved.height);
      window.westHangFrame = saved;
      scene.onAfterRender = after;
    };
  });
}

function observeRescue(page: Page) {
  const state = {tick: 0, x: 0, y: 0, heldBelow: false, caughtAt: 0, stood: false, grips: [0,0], phase: -1};
  page.on('websocket', socket => socket.on('framereceived', ({payload}) => {
    if (!Buffer.isBuffer(payload) || payload[0] !== 2) return;
    const frame = decodeSnapshot(payload);
    const [x,y] = frame.bodies.get(3)!.position;
    const grips = frame.fighters[0]!.grips;
    state.tick = frame.arenaTick;
    state.grips = grips;
    state.phase = frame.phase;
    state.x = x;
    state.y = y;
    state.heldBelow ||= frame.phase === 1 && frame.number === 1 && grips.includes(65537) && x < -10 && y < -.4;
    if (state.heldBelow && !state.caughtAt) state.caughtAt = frame.arenaTick;
    state.stood ||= state.heldBelow && frame.phase === 1 && frame.number === 1 && grips.every(id => id === 0)
      && x > -9.8 && y > .6 && frame.fighters.every(f => f.consciousness === 0 && f.score === 0);
  }));
  return state;
}

async function walkOntoWestPanel(host: Page) {
  // Only the approach axes are steered from server positions. The player supplies hand
  // and pull-up inputs through the canvas and the arena runs its ordinary two-minute schedule.
  await host.routeWebSocket(url => url.pathname === '/ws', client => {
    const server = client.connectToServer();
    let latest: Snapshot | undefined;
    let walkingBack = false;
    const pending = new Set<ReturnType<typeof setTimeout>>();
    let delayed = false;
    const forward = (send: () => void) => {
      if (!delayed) { send(); return; }
      // A fixed delay in both directions preserves message order and adds 120 ms
      // to a round trip during the fall, rescue and return to player control.
      const timer = setTimeout(() => { pending.delete(timer); send(); }, 60);
      pending.add(timer);
    };
    const clear = () => { for (const timer of pending) clearTimeout(timer); pending.clear(); };
    client.onClose((code, reason) => { clear(); server.close({code, reason}); });
    server.onClose((code, reason) => { clear(); client.close({code, reason}); });
    server.onMessage(message => {
      if (Buffer.isBuffer(message) && message[0] === 2) {
        latest = decodeSnapshot(message);
        delayed ||= latest.arenaTick >= 7100;
      }
      forward(() => client.send(message));
    });
    client.onMessage(message => {
      if (!latest || latest.arenaTick < 6600 || latest.arenaTick >= 7200 ||
        !Buffer.isBuffer(message) || message[0] !== 1) { forward(() => server.send(message)); return; }
      const x = latest.bodies.get(3)!.position[0];
      walkingBack ||= x <= -10.76;
      // Keep facing the roof until the panel drops. Neutral input allows the body to
      // turn while settling, so the same pelvis position can leave both hands facing away.
      const direction = walkingBack ? Math.min(.8, Math.max(1/127, (-10.5-x)*2)) : -1;
      const outgoing = Buffer.from(message);
      outgoing.writeInt8(Math.round(127*direction),10);
      outgoing.writeInt8(0,11);
      forward(() => server.send(outgoing));
    });
  });
}

test('a player catches the roof after the west collapse and pulls up in both views', async ({page: host, browser}) => {
  test.setTimeout(160_000);
  await walkOntoWestPanel(host);
  await gripMatch(host, browser, async (guest, start) => {
    const views = [host,guest];
    const states = views.map(observeRescue);
    await Promise.all(views.map(observeArenaMeshes));
    await start();
    await Promise.all(views.map(captureHangOnDraw));
    await expect.poll(() => states[0]!.tick, {timeout: 125_000, intervals:[250]}).toBeGreaterThanOrEqual(7120);
    await host.keyboard.down('KeyJ');
    await host.keyboard.down('KeyK');
    await expect.poll(() => states.map(s => ({tick:s.tick, x:s.x, y:s.y, heldBelow:s.heldBelow})),
      {timeout:7000,intervals:[40]}).toEqual(states.map(() => expect.objectContaining({heldBelow:true})));
    const hangNotices = Promise.all([
      expect(host.getByText('Hold Space to pull up', {exact:true})).toHaveCount(0),
      expect(guest.getByLabel('Mint grips')).toContainText('roof edge'),
      expect(guest.getByText('Hold Space to pull up', {exact:true})).toHaveCount(0),
    ]);
    await Promise.all([hangNotices, expect.poll(() => states[0]!.tick - states[0]!.caughtAt,
      {intervals:[20],timeout:4000}).toBeGreaterThanOrEqual(35)]);
    await host.keyboard.down('Space');
    await expect.poll(() => states.map(s => ({...s})), {timeout:9000}).toEqual(
      states.map(() => expect.objectContaining({stood:true})));
    await host.keyboard.up('Space');
    await host.keyboard.up('KeyJ');
    await host.keyboard.up('KeyK');
    const before = states.map(s => s.x);
    await host.keyboard.down('KeyD');
    try {
      await expect.poll(() => states.every((s,i) => s.x > before[i]! + .8)).toBe(true);
    } finally { await host.keyboard.up('KeyD'); }
    for (const page of [host,guest]) {
      await expect(page.getByLabel('Round phase')).toHaveText('Playing');
      await expect(page.getByLabel('Mint grips')).toHaveCount(0);
      await expect(page.getByLabel('Mint score')).toHaveText('0');
    }
    await expect(host.getByText('Hold Space to pull up', {exact: true})).toHaveCount(0);
    for (const [i, page] of views.entries()) {
      const png = await page.evaluate(() => window.westHangFrame?.toDataURL('image/png').split(',')[1]);
      expect(png, 'client drew the fighter hanging from the roof').toBeTruthy();
      const image = Buffer.from(png!, 'base64');
      await test.info().attach('west-hang-' + i, {body:image,contentType:'image/png'});
      const hidden = await silhouettePixels(page, image, [255, 80, 71]);
      expect(hidden.count).toBeGreaterThan(40);
      expect(hidden.height).toBeGreaterThan(8);
    }
  });
});
