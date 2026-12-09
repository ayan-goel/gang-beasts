import { expect, test } from '@playwright/test';
import { decodeSnapshot } from '../src/net/snapshot';
import { gripMatch, keyboardApproach } from './support/gripMatch';

if (process.platform === 'darwin') test.use({launchOptions:{args:['--use-gl=angle','--use-angle=metal']}});

test('losing the holding socket releases its grip and restores a neutral fighter', async ({page:host,browser}) => {
  // Keep real-time input on the native socket. Only the disconnect itself needs an intervention.
  await host.addInitScript(() => {
    window.WebSocket = class extends WebSocket {
      constructor(url: string | URL, protocols?: string | string[]) {
        super(url, protocols);
        if (new URL(url, location.href).pathname === '/ws') {
          Object.assign(window, {dropGripSocket: () => this.close(4012, 'Temporary outage')});
        }
      }
    };
  });
  await gripMatch(host, browser, async (peer,start) => {
    const assignments: number[] = [];
    const approach = {dx:0, dz:0, held:false};
    const steer = keyboardApproach(host, approach);
    let inputAfterReturn: number[] | undefined;
    let cut = false, releasedAt: number | undefined, lastTick = 0, staleGrip = false;
    host.on('websocket', socket => {
      socket.on('framereceived', ({payload}) => {
        if (!Buffer.isBuffer(payload)) return;
        if (payload[0] === 23) assignments.push(payload[2]!);
        if (payload[0] !== 2 || cut) return;
        const frame = decodeSnapshot(payload);
        const self = frame.bodies.get(3)!.position, opponent = frame.bodies.get(19)!.position;
        approach.dx = opponent[0] - self[0];
        approach.dz = opponent[2] - self[2];
        const target = frame.fighters[0]!.grips[0];
        approach.held = target >= 17 && target <= 31;
      });
      socket.on('framesent', ({payload}) => {
        if (Buffer.isBuffer(payload) && payload[0] === 1 && assignments.length === 2) {
          inputAfterReturn ??= [payload.readInt8(10),payload.readInt8(11),payload.readUInt16LE(12)];
        }
      });
    });
    peer.on('websocket', socket => socket.on('framereceived', ({payload}) => {
      if (!cut || !Buffer.isBuffer(payload) || payload[0] !== 2) return;
      const frame = decodeSnapshot(payload);
      lastTick = frame.tick;
      const held = frame.fighters[0]!.grips.some(Boolean);
      if (!held) releasedAt ??= frame.tick;
      if (held && releasedAt !== undefined) staleGrip = true;
    }));
    await start();
    try {
      // Walk into grabbing range before the single press. A momentarily stale input
      // during the walk expires a reach begun at spawn and requires a fresh press.
      await expect.poll(async () => {
        await steer(false);
        return Math.hypot(approach.dx, approach.dz);
      }, {intervals:[50], timeout:10_000}).toBeLessThan(1.55);
      await host.keyboard.down('KeyJ');
      await expect.poll(async () => {
        await steer(approach.held);
        return approach.held;
      }, {intervals:[50], timeout:25_000}).toBe(true);
      await steer(true);
      for (const player of [host,peer]) {
        await expect(player.getByLabel('Mint grips')).toContainText('hand on Blue', {timeout:25_000});
      }
      cut = true;
      await host.evaluate(() => Reflect.get(window, 'dropGripSocket')());
      await expect.poll(() => assignments, {timeout:15_000}).toEqual([0,0]);
      await expect.poll(() => inputAfterReturn, {timeout:15000}).toEqual([0,0,0]);
      await expect.poll(() => releasedAt !== undefined && lastTick - releasedAt >= 60).toBe(true);
      expect(staleGrip).toBe(false);
      for (const player of [host,peer]) {
        await expect(player.getByLabel('Round number')).toHaveText('Round 1');
        await expect(player.getByLabel('Mint grips')).toHaveCount(0);
        await expect(player.getByLabel('Blue score')).toHaveText('0');
      }
    } finally { await steer(true); await host.keyboard.up('KeyJ'); }
  });
});
