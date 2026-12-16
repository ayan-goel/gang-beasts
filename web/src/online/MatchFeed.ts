import { InputSampler } from '../net/InputSampler';
import { decodeSnapshot, type Snapshot } from '../net/snapshot';

import { SnapshotTimeline } from './SnapshotTimeline';

export interface Fighter { outfit?: number; slot: number; color: number; name: string }

export class MatchFeed {
  latest: Snapshot | null = null;
  inputs = new InputSampler();
  readonly timeline = new SnapshotTimeline();
  onRoundChange?: () => void;
  onSnapshot?: () => void;
  readonly fighters: readonly Fighter[];
  readonly jelly:boolean;
  readonly own: number | null;

  constructor(packet: Uint8Array, readonly transmit: (packet: Uint8Array) => void, readonly assignmentRound?: bigint) {
    this.jelly = packet[1] === 2;
    const duel = packet[0] === 23;
    const count = duel ? 2 : packet[3];
    const own = packet[2];
    if ((!duel && packet[0] !== 26) || (!this.jelly && packet[1] !== 1) || count === undefined ||
        count < (duel ? 2 : 3) || count > 8 || own === undefined || (own !== 255 && own >= count)) {
      throw new Error('Invalid match assignment');
    }
    this.own = own === 255 ? null : own;
    let offset = duel ? 3 : 4;
    const read = (): Fighter => {
      const slot = packet[offset++], color = packet[offset++], size = packet[offset++];
      if (slot === undefined || slot > 7 || color === undefined || color > (this.jelly ? 29*8-1 : 7) || !size || size > 96 || offset + size > packet.length) throw new Error('Invalid fighter identity');
      const name = new TextDecoder('utf-8', {fatal: true}).decode(packet.subarray(offset, offset + size));
      offset += size;
      // Only version two packs costume and tint together. The legacy
      // assignment remains byte-for-byte compatible with existing rooms.
      return this.jelly ? {slot, color:color & 7, outfit:color >> 3, name} : {slot, color, name};
    };
    this.fighters = Array.from({length:count}, read);
    if (offset !== packet.length || this.fighters.some((p,i) => i > 0 && this.fighters[i-1]!.slot >= p.slot)) {
      throw new Error('Invalid starting roster');
    }
  }

  reassign(packet: Uint8Array, transmit: (packet: Uint8Array) => void) {
    if (!this.latest || packet.length < 13 || packet[0] !== 34 || packet[1] !== 1) throw new Error('Invalid roster change');
    const epoch = new DataView(packet.buffer, packet.byteOffset, packet.byteLength).getBigUint64(2, true);
    if (epoch <= this.latest.round || (epoch >> 32n) !== (this.latest.round >> 32n)) throw new Error('Invalid roster epoch');
    return new MatchFeed(packet.subarray(10), transmit, epoch);
  }

  receive(packet: Uint8Array) {
    const frame = decodeSnapshot(packet);
    if (!this.latest && this.assignmentRound !== undefined && frame.round !== this.assignmentRound) throw new Error('Wrong first roster snapshot');
    if (frame.fighters.length !== this.fighters.length) throw new Error('Snapshot roster changed');
    if (!this.timeline.push(frame, performance.now())) return false;
    const entering = this.latest === null;
    if (this.latest?.round !== frame.round) {
      this.onRoundChange?.();
      this.inputs = new InputSampler();
      const ack = new Uint8Array(10);
      ack.set([24, 1]);
      new DataView(ack.buffer).setBigUint64(2, frame.round, true);
      this.transmit(ack);
    }
    this.latest = frame;
    // A reconnect establishes a neutral input before the GPU is ready. Keep its
    // sequence with the feed so mounting or retrying a renderer cannot restart it.
    if (entering && this.own !== null && frame.phase === 1 && frame.fighters[this.own]!.consciousness !== 3 && !this.onSnapshot) {
      for (const packet of this.inputs.sample(frame.tick)) this.transmit(packet);
    }
    this.onSnapshot?.();
    return true;
  }
}
