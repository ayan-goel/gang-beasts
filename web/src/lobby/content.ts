import type { Group } from 'three';
import { loadFighterModel } from '../rendering/fighter/loadFighterModel';
import type { RigDefinition } from '../game/rigDefinition';
import type { SkylineMap } from '../rendering/SkylineView';

export interface SkylineContent {
  map: SkylineMap & { schedule: { warn_tick: number; west_tick: number; east_tick: number; gust_tick: number; end_tick: number } };
  mapForRound?: (seed:number, round:number) => SkylineContent['map'];
  jelly?: {fighter:RigDefinition; mapForRound:(seed:number,round:number)=>SkylineContent['map']};
  fighter: RigDefinition;
  model: Group;
  engineHash: string;
  mapHash: string;
}

let cached: SkylineContent | undefined;

export async function loadSkyline(signal: AbortSignal): Promise<SkylineContent> {
  if (cached) return cached;
  const [wasm, model] = await Promise.all([
    import('../game/loadPhysics').then(({loadPhysics}) => loadPhysics(signal)),
    loadFighterModel(signal),
  ]);
  signal.throwIfAborted();
  const content: Omit<SkylineContent, 'model'> = JSON.parse(wasm.skyline_content());
  const digest = /^[a-f0-9]{64}$/;
  if (!digest.test(content.engineHash) || !digest.test(content.mapHash) || content.fighter.bodies.length !== 15) {
    throw new Error('Invalid Skyline build');
  }
  let last: {seed:number; round:number; map:SkylineContent['map']} | undefined;
  let lastJelly: typeof last;
  const jelly = {fighter:JSON.parse(wasm.jelly_definition()),mapForRound(seed:number,round:number) {
    if(!lastJelly || lastJelly.seed!==seed || lastJelly.round!==round) {
      lastJelly={seed,round,map:JSON.parse(wasm.jelly_map(seed,round))};
    }
    return lastJelly.map;
  }};
  cached = {...content, jelly, model, mapForRound(seed, round) {
    if (!last || last.seed !== seed || last.round !== round) {
      last = {seed, round, map:JSON.parse(wasm.tour_map(seed, round))};
    }
    return last.map;
  }};
  return cached;
}

export function loadedPacket(content: SkylineContent) {
  const packet = new Uint8Array(130);
  packet.set([20, 1]);
  packet.set(new TextEncoder().encode(content.engineHash + content.mapHash), 2);
  return packet;
}
