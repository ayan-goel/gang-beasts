import { expect, type Browser, type Page } from '@playwright/test';
import { decodeSnapshot, type Snapshot } from '../../src/net/snapshot';
import { buttons, quantizeDirection } from '../../src/net/inputFrame';
import { GroupCamera } from '../../src/rendering/GroupCamera';
import { releaseRoom } from './releaseRoom';

export async function gripMatch(host: Page, browser: Browser, run: (guest: Page, start: () => Promise<void>) => Promise<void>) {
  const profile = await browser.newContext();
  let invite = '';
  try {
    const guest = await profile.newPage();
    await run(guest, async () => {
      await host.goto('/rooms/');
      await host.getByLabel('Player name').fill('Mint');
      await host.getByRole('button',{name:'Create room',exact:true}).click();
      invite = await host.getByLabel('Invite link').inputValue();
      await guest.goto(invite);
      await guest.getByLabel('Player name').fill('Blue');
      await guest.getByRole('button',{name:'Join room',exact:true}).click();
      for (const p of [guest,host]) await p.getByRole('button',{name:'Ready up'}).click();
      await host.getByRole('button',{name:'Start match'}).click();
      // Each client must receive the playing state before scripted input starts.
      // A player recovering graphics can still follow the authoritative scoreboard.
      await Promise.all([host,guest].map(player =>
        expect(player.getByLabel('Round phase')).toHaveText('Playing',{timeout:15_000})));
      await host.bringToFront();
      await host.locator('canvas').focus();
    });
  } finally {
    try { await releaseRoom(invite,[host.context(),profile]); } finally { await profile.close(); }
  }
}

export async function approachOpponent(page: Page, hand: 0 | 1, onConnection?: (disconnect: () => void) => void) {
  let steering = true;
  const handButton = hand === 0 ? buttons.leftHand : buttons.rightHand;
  // Steer toward the opponent using the latest server positions. Hand buttons still come from the keyboard.
  await page.routeWebSocket(url => url.pathname === '/ws', client => {
    const server = client.connectToServer();
    onConnection?.(() => {
      // Close the network link with the canvas still focused and the physical key still down.
      server.close({code:1000});
      client.close({code:4012,reason:'Temporary outage'});
    });
    let latest: Snapshot | undefined;
    server.onMessage(message => {
      if (Buffer.isBuffer(message) && message[0] === 2) latest = decodeSnapshot(message);
      client.send(message);
    });
    client.onMessage(message => {
      if (!steering || !latest || !Buffer.isBuffer(message) || message[0] !== 1) { server.send(message); return; }
      // Walk in with the reaching hand. Starting on the first idle heartbeat can
      // collide with the opponent before the browser delivers the physical keydown.
      if (!(message.readUInt16LE(12) & handButton)) { server.send(message); return; }
      const outgoing = Buffer.from(message);
      const self = latest.bodies.get(3)!.position, target = latest.bodies.get(19)!.position;
      const dx = target[0]-self[0], dz = target[2]-self[2], length = Math.max(.001,Math.hypot(dx,dz));
      const [x,z] = latest.fighters[0]!.grips[hand] ? [0,0] : quantizeDirection(dx/length,dz/length);
      outgoing.writeInt8(x,10); outgoing.writeInt8(z,11);
      server.send(outgoing);
    });
  });
  return () => { steering = false; };
}

export function keyboardApproach(host: Page, positions: {dx: number; dz: number}) {
  const [rx,rz] = new GroupCamera([]).movement(1,0);
  const held = new Set<string>();
  return async (stop: boolean) => {
    const x = positions.dx*rx + positions.dz*rz, z = positions.dz*rx - positions.dx*rz;
    const keys = new Set<string>();
    // Quantize the direction to the nearest of eight keyboard headings in the initial camera view.
    if (!stop && Math.abs(x) > Math.abs(z) * Math.tan(Math.PI/8)) keys.add(x > 0 ? 'KeyD' : 'KeyA');
    if (!stop && Math.abs(z) > Math.abs(x) * Math.tan(Math.PI/8)) keys.add(z > 0 ? 'KeyS' : 'KeyW');
    for (const key of held) if (!keys.has(key)) { await host.keyboard.up(key); held.delete(key); }
    for (const key of keys) if (!held.has(key)) { await host.keyboard.down(key); held.add(key); }
  };
}
