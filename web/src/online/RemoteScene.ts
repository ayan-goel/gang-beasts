import type {RelayScene} from '../rendering/relay/RelayScene';
import type { MatchAudioState } from '../audio/MatchCues';
import { fighterPhases, type FighterPhase } from '../game/fighterCondition';
import { writeLinearVelocity, writePose } from './samplePose';
import { bindRemoteControls } from './RemoteControls';
import { FixtureScene } from '../rendering/FixtureScene';
import type { MatchView } from '../rendering/SkylineView';
import type { SkylineContent } from '../lobby/content';
import type { Snapshot } from '../net/snapshot';
import type { MatchFeed } from './MatchFeed';
import { followedFighter, type CameraChoice } from './spectatorCamera';

const colors = ['#ff5047','#24aeeb','#ffbd24','#45d894','#a77aee','#f982b6','#aacd39','#98a6cd'];
const phases = ['countdown','playing','round_results','match_results'] as const;

type RemoteMatch = MatchView & MatchAudioState & { arena:SkylineContent['map']; conditions: FighterPhase[]; gripTargets: [number,number][]; stamina: number[]};

export function matchView(frame: Snapshot, content: SkylineContent): RemoteMatch {
  const t = frame.arenaTick;
  const seed = Number(frame.round >> 32n);
  const arena = seed && content.mapForRound ? content.mapForRound(seed, frame.number) : content.map;
  const s = arena.schedule;
  return {arena, mapId:arena.id, arenaTick:t, phase: phases[frame.phase]!, round: frame.number, epoch: String(frame.round), remaining: frame.remaining,
    scores: frame.fighters.map(f => f.score), winner: frame.winner,
    gripTargets: frame.fighters.map(f => f.grips),
    stamina: frame.fighters.map(f => f.stamina),
    conditions: frame.fighters.map(f => fighterPhases[f.consciousness]!),
    visible: frame.fighters.map(f => f.consciousness !== 3),
    timeLeft: Math.max(0, (!arena.tour && t < s.gust_tick ? s.gust_tick : s.end_tick) - t),
    hazard: t >= s.gust_tick ? 'gust' : t >= s.east_tick ? 'gust_warning' : t >= s.west_tick ? 'east_warning' : t >= s.warn_tick ? 'west_warning' : 'quiet'};
}

export function startRemoteScene(container: HTMLElement, content: SkylineContent, feed: MatchFeed, update: (match: RemoteMatch) => void, setWaiting: (value: boolean) => void, choice: {readonly current: CameraChoice | null}, prepared?: FixtureScene, jelly?:RelayScene, onError?:(message:string)=>void) {
  const kit = feed.fighters[0]!.color;
  const scene = jelly ?? prepared ?? new FixtureScene(container, content.fighter, {online:true, map:content.map, model:content.model, kit, color:colors[kit]});
  const bodies = feed.fighters.map(() => new Float32Array(15*14));
  let arena = jelly ? matchView(feed.latest!,content).arena : content.map;
  let objects = new Float32Array(8*arena.objects.length);
  let animation = 0, priorTime = performance.now(), prior: Snapshot | null = null, match: RemoteMatch | null = null;
  let previousWaiting = false;
  let unbind: (() => void) | undefined;
  try {
    prepared?.mountSkyline(container, colors[kit]!, kit);
    if (scene instanceof FixtureScene) for (const fighter of feed.fighters.slice(1)) scene.addOpponent(content.fighter, colors[fighter.color], fighter.color);
    unbind = bindRemoteControls(container.querySelector('canvas')!, feed, scene.groupCamera!, container.closest('section') ?? container);
    function render(now: number) {
      const sample = feed.timeline.sample(now);
      if (sample) {
        for (const [slot, buffer] of bodies.entries()) {
          for (let i = 0; i < 15; i++) writePose(sample, 1 + slot*16 + i, buffer, i*14);
          writeLinearVelocity(sample, 3 + slot*16, buffer, 2*14 + 7);
        }
        if (sample.state !== prior) {
          match = matchView(sample.state, content);
          if (arena.id !== match.arena.id) {
            arena = match.arena;
            if (jelly) {
              void jelly.setArena(arena).catch(()=>onError?.('Could not load the next arena.'));
            } else scene.setArena(arena);
            objects = new Float32Array(8*arena.objects.length);
          }
        }
        arena.objects.forEach(({id}, i) => {
          objects[i*8+7] = Number(writePose(sample, 65536+id, objects, i*8));
        });
        const waiting = feed.timeline.isSilent(now);
        if (waiting !== previousWaiting) { setWaiting(waiting); previousWaiting = waiting; }
      }
      if (match) scene.renderSkyline(bodies, objects, match, (now-priorTime)/1000,
        feed.own === null ? undefined : bodies[feed.own], followedFighter(match, feed.own, choice.current));
      if (sample && match && sample.state !== prior) {
        match.breakaway = arena.tour ? undefined : scene.breakawaySource(arena, sample.state.arenaTick);
        match.impacts = scene.impactSources(sample.state.fighters, sample.state.arenaTick);
        if (jelly && !jelly.loading) {
          sample.state.fighters.forEach((fighter,i)=>{
            const previous=prior?.fighters[i];
            jelly.particleCues(i,sample.state.arenaTick,fighter.landing?.tick,fighter.stamina,
              previous && previous.health>fighter.health ? sample.state.tick : undefined);
          });
        }
        update(match);
        prior = sample.state;
      }
      priorTime = now;
      animation = requestAnimationFrame(render);
    }
    animation = requestAnimationFrame(render);
  } catch (error) { unbind?.(); scene.dispose(); throw error; }
  return () => { cancelAnimationFrame(animation); unbind?.(); scene.dispose(); };
}
