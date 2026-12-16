// Development-only entry. It loads a separate WASM output so playing a preview
// can never change the physics used by a regular room or local match.
import init, {LocalDuel} from '../src/generated/rolling/brawler_wasm.js';
import configuration from '../src/generated/physics.json?raw';
import {GLTFLoader} from 'three/addons/loaders/GLTFLoader.js';
import {MeshoptDecoder} from 'three/addons/libs/meshopt_decoder.module.js';
import {FixtureScene} from '../src/rendering/FixtureScene';
import {graphicsPreference} from '../src/rendering/graphicsPreference';
import {FixedClock} from '../src/game/FixedClock';
import {MovementInput} from '../src/game/MovementInput';
import detailedUrl from '../../assets/fighters/sprout.glb?url';
import lightUrl from '../../assets/fighters/sprout-light.glb?url';

const detailed = graphicsPreference() === 'high';
const loader = new GLTFLoader().setMeshoptDecoder(MeshoptDecoder);
const [, {scene: model}] = await Promise.all([init(), loader.loadAsync(detailed ? detailedUrl : lightUrl)]);
model.userData.detailed = detailed;
const container = document.querySelector('main');
const label = document.querySelector('output');
const scores = [document.querySelector('#coral'), document.querySelector('#blue')];
const names = ['Coral', 'Blue'];
const clock = new FixedClock();
let game = LocalDuel.skyline_match(configuration);
const rig = JSON.parse(game.definition_json());
const scene = new FixtureScene(container, rig, {model, map:JSON.parse(game.map_json())});
scene.addOpponent(rig);
const manual = new URLSearchParams(location.search).has('step');
let paused = false;
let last = performance.now();
let match = JSON.parse(game.match_json());
let latestHit;
const players = [0,1].map(id => new MovementInput({
  setInput: (x,z,run) => game.set_input(id, ...scene.groupCamera.movement(x,z), run),
  setKick: held => game.set_kick(id,held),
  clearKick: () => game.clear_kick(id),
  setHeadbutt: held => game.set_headbutt(id,held),
  clearHeadbutt: () => game.clear_headbutt(id),
  setLift: held => game.set_lift(id,held),
  setJump: held => game.set_jump(id,held),
  clearJumpInput: () => game.clear_jump(id),
  setHand: (hand,held) => game.set_hand(id,hand,held),
  clearHands: () => game.clear_hands(id),
}, () => !paused && match.phase === 'playing'));
const clear = () => players.forEach(p => p.clear());
const second = {ArrowLeft:'ArrowLeft',ArrowRight:'ArrowRight',ArrowUp:'ArrowUp',ArrowDown:'ArrowDown',
  Comma:'KeyJ', Period:'KeyK', Slash:'KeyE', KeyN:'KeyF', KeyM:'KeyQ', Enter:'Space', ShiftRight:'ShiftRight'};
function key(event) {
  if (event.altKey || event.metaKey || event.ctrlKey) return;
  const down = event.type === 'keydown';
  if (down && !event.repeat && event.code === 'KeyP') {
    clear();
    paused = !paused;
    clock.clearDebt();
    return;
  }
  if (down && !event.repeat && event.code === 'KeyR') {
    clear();
    game.free();
    game = LocalDuel.skyline_match(configuration);
    match = JSON.parse(game.match_json());
    paused = false;
    latestHit = undefined;
    clock.clearDebt();
    return;
  }
  const mapped = second[event.code];
  if (players[mapped ? 1 : 0].key(mapped ?? event.code, down, event.repeat)) event.preventDefault();
}
window.addEventListener('keydown', key);
window.addEventListener('keyup', key);
window.addEventListener('blur', clear);
document.addEventListener('visibilitychange', () => {
  clear();
  last = performance.now();
  clock.clearDebt();
});
function step() {
  game.step();
  const hits = game.hits_json();
  if (hits) latestHit = JSON.parse(hits)[0];
  const next = JSON.parse(game.match_json());
  if (next.phase !== match.phase) clear();
  match = next;
}
function poses() { return [game.body_states(0),game.body_states(1)]; }
function draw(dt) {
  scene.renderSkyline(poses(), game.arena_poses(), match, dt);
  scores.forEach((el,i) => el.textContent = names[i] + '  ' + match.scores[i]);
  label.textContent = paused ? 'Paused' : match.phase === 'countdown' ? Math.ceil(match.remaining/60)
    : match.phase === 'playing' ? 'Skyline  /  Round ' + match.round
    : match.winner == null ? 'Draw' : names[match.winner] + ' wins';
}
function animate(now) {
  const dt = Math.max(0, (now - last) / 1000);
  last = now;
  if (!paused && !document.hidden) {
    const ticks = clock.advance(dt, 0, 1);
    for (let i = 0; i < ticks; i++) step();
  }
  draw(dt);
  requestAnimationFrame(animate);
}
window.render_game_to_text = () => JSON.stringify({
  paused, match, latestHit, axes:'Y up, -Z toward the far side', players:poses().map((pose,id) => ({
    hips:Array.from(pose.slice(28,31)), head:Array.from(pose.slice(0,3)),
    stamina:game.stamina(id),
    grips:[0,1].map(hand => ({region:game.grip_region(id,hand), arena:game.arena_grip(id,hand)})),
    palms:[7,8].map(i=>Array.from(pose.slice(14*i,14*i+3))),
    ...JSON.parse(game.condition_json(id)),
  })),
});
// Step through a keyboard sequence without depending on the GPU's frame rate.
if (manual) {
  window.advanceTicks = ticks => {
    if (!paused) for (let i = 0; i < ticks; i++) step();
    draw(ticks / 60);
    return JSON.parse(window.render_game_to_text());
  };
  draw(0);
} else {
  requestAnimationFrame(animate);
}
