import init, {LocalDuel} from '../src/generated/rolling/brawler_wasm.js';
import configuration from '../src/generated/physics.json?raw';
import {GLTFLoader} from 'three/addons/loaders/GLTFLoader.js';
import {MeshoptDecoder} from 'three/addons/libs/meshopt_decoder.module.js';
import {looks} from '../src/rendering/relay/Wardrobe';
import {RelayScene} from '../src/rendering/relay/RelayScene';
import {graphicsPreference} from '../src/rendering/graphicsPreference';
import {FixedClock} from '../src/game/FixedClock';
import {MovementInput} from '../src/game/MovementInput';
import detailedUrl from '../../assets/fighters/sprout.glb?url';
import lightUrl from '../../assets/fighters/sprout-light.glb?url';

import {SoundOutput} from '../src/audio/SoundOutput';
import {MatchCues} from '../src/audio/MatchCues';
import {RoundCues} from '../src/audio/RoundCues';
import {readVolume, saveVolume} from '../src/audio/volumeSettings';
import {conditionNotice, lowStamina} from '../src/game/fighterCondition';

import {configure} from './selection';
import {stageInfo,warning} from '../src/rendering/relay/TourStage';
import {TourAudio} from '../src/audio/TourAudio';

const start = document.querySelector('#start');
const mute = document.querySelector('#mute');
const menu = document.querySelector('section');
const title = document.querySelector('h1');
const goal = document.querySelector('#goal');
const levels = readVolume();
const sound = new SoundOutput(levels);
const music=new TourAudio(levels);
const effects = new MatchCues();
const rounds = new RoundCues();
function showVolume() {
  mute.textContent = levels.muted ? 'Sound off' : 'Sound on';
  mute.setAttribute('aria-pressed', String(levels.muted));
}
showVolume();
mute.onclick = () => {
  levels.muted = !levels.muted;
  sound.setLevels(levels);
  music.setLevels(levels);
  if (!levels.muted) sound.unlock();
  saveVolume(levels);
  showVolume();
};

async function boot() {
  const detailed = graphicsPreference() === 'high';
  const loader = new GLTFLoader().setMeshoptDecoder(MeshoptDecoder);
  const [, {scene: model}] = await Promise.all([init(), loader.loadAsync(detailed ? detailedUrl : lightUrl)]);
  model.userData.detailed = detailed;
  const container = document.querySelector('main');
  const label = document.querySelector('output');
  const drawScreen = document.querySelector('#draw-screen');
  const drawNext = document.querySelector('#draw-next');
  const teams = Array.from(document.querySelectorAll('.team'), el => ({
    score:el.querySelector('b'), stamina:el.querySelector('meter'), notice:el.querySelector('small'),
  }));
  let names = ['Coral', 'Blue'];
  const clock = new FixedClock();
  let game = LocalDuel.skyline_match(configuration);
  const rig = JSON.parse(game.definition_json());
  let map = JSON.parse(game.map_json());
  const scene = await RelayScene.create(container,rig,model,map);
  const selection=configure(scene,levels,()=>{sound.setLevels(levels);music.setLevels(levels);});
  const manual = import.meta.env.DEV && new URLSearchParams(location.search).has('step');
  let paused = true;
  let started = false;
  const choices = [24,25];
  const selectors = Array.from(document.querySelectorAll('.outfit'));
  const controls = document.querySelector('#controls');
  const help = document.querySelector('#help');
  function setHelp(open) {
    controls.hidden = !open;
    help.setAttribute('aria-expanded', String(open));
    help.textContent = open ? 'Hide controls' : 'Controls';
  }
  help.onclick = () => setHelp(controls.hidden);
  function cycle(slot,delta) {
    choices[slot] = (choices[slot]+delta+looks.length)%looks.length;
    selectors[slot].querySelector('span').textContent = looks[choices[slot]][1];
    scene.choose(slot,choices[slot]);
    if (manual) draw(0);
  }
  selectors.forEach((panel,id) => {
    panel.querySelector('span').textContent=looks[choices[id]][1];
    scene.choose(id,choices[id]);
    for (const button of panel.querySelectorAll('[data-dir]')) {
      button.disabled=false;
      button.onclick = () => cycle(id,Number(button.dataset.dir));
    }
  });
  let last = performance.now();
  let lastDraw = last;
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
  function overlay(open) {
    menu.hidden = !open;
    document.querySelector('header').hidden = open;
    document.querySelector('footer').hidden = open;
  }
  function pause() {
    clear();
    paused = true;
    overlay(true);
    title.textContent = 'Paused';
    menu.classList.add('break');
    setHelp(true);
    start.textContent = 'Resume';
    music.stop();
    sound.silence();
    effects.reset();
    rounds.reset();
    start.focus({preventScroll:true});
  }
  async function play() {
    if (!paused || start.disabled) return;
    if (!started || match.phase === 'match_results') {
      game.free();
      game=LocalDuel.tour_match(configuration,selection.seed(),selection.wins());
      map=JSON.parse(game.map_json());
      match=JSON.parse(game.match_json());
      names=selection.names();
      latestHit=undefined;
      effects.reset();
      rounds.reset();
      start.disabled=true;
      start.textContent='Loading '+stageInfo(map.id).name+'…';
      sound.unlock();
      music.play(map.id,true);
      try { await scene.setArena(map); }
      catch (err) {
        console.error(err);
        music.stop();
        start.disabled=false;
        start.textContent='Retry';
        goal.textContent='Stage unavailable. Select another or retry.';
        return;
      }
      start.disabled=false;
    }
    music.play(map.id,true);
    setHelp(false);
    started = true;
    paused = false;
    last = lastDraw = performance.now();
    clock.clearDebt();
    sound.unlock();
    overlay(false);

    draw(0);
  }
  start.onclick = play;
  function key(event) {
    if (selection.open()) return;
    if (event.altKey || event.metaKey || event.ctrlKey) return;
    const down = event.type === 'keydown';
    if (paused) {
      if (down && !event.repeat && !started && controls.hidden) {
        const change = {KeyA:[0,-1],KeyD:[0,1],ArrowLeft:[1,-1],ArrowRight:[1,1]}[event.code];
        if (change) {
          event.preventDefault();
          cycle(...change);
          return;
        }
      }
      if (down && event.code==='Escape' && !controls.hidden && !started) { setHelp(false); return; }
      if (down && !event.repeat && event.code === 'Escape' && started && match.phase !== 'match_results') play();
      else if (down && !event.repeat && event.code === 'Space' && !event.target.closest?.('a,#mute,#help,.outfit button')) {
        event.preventDefault();
        play();
      }
      return;
    }
    if (down && !event.repeat && ['Escape','KeyP'].includes(event.code)) {
      event.preventDefault();
      pause();
      return;
    }
    if (down && !event.repeat && ['KeyZ','KeyX'].includes(event.code)) {
      scene.groupCamera.turn(event.code === 'KeyZ' ? -1 : 1);
      return;
    }
    const mapped = second[event.code];
    if (players[mapped ? 1 : 0].key(mapped ?? event.code, down, event.repeat)) event.preventDefault();
  }
  window.addEventListener('keydown', key);
  window.addEventListener('keyup', key);
  window.addEventListener('blur', () => { if (!paused) pause(); });
  document.addEventListener('visibilitychange', () => {
    if (document.hidden && !paused) pause();
    sound.visibility();
    last = lastDraw = performance.now();
    clock.clearDebt();
  });
  function step() {
    game.step();
    const hits = game.hits_json();
    if (hits) latestHit = JSON.parse(hits)[0];
    const next = JSON.parse(game.match_json());
    if (next.phase !== match.phase) clear();
    if(next.epoch!==match.epoch) {
      map=JSON.parse(game.map_json());
      latestHit=undefined;
      music.play(map.id,true);
      scene.setArena(map).then(()=>{last=performance.now();clock.clearDebt();}).catch(err=>{
        console.error(err);pause();title.textContent='Stage unavailable';
        start.textContent='Reload match';start.onclick=()=>location.reload();
      });
    }
    match = next;
  }
  function poses() { return [game.body_states(0),game.body_states(1)]; }
  function draw(dt,frameSeconds=0) {
    if (!started) {
      scene.portrait(rig,game.arena_poses(),match,dt,frameSeconds);
      return;
    }
    if(scene.loading){label.textContent='Loading…';return;}
    const rotated = scene.renderSkyline(poses(), game.arena_poses(), match, dt);
    if (rotated) players.forEach((p,id) => {
      const [x,z,run] = p.command;
      if (x || z) game.set_input(id,...scene.groupCamera.movement(x,z),run);
    });
    if (paused) return;
    const now = performance.now();
    const live = match.phase === 'playing';
    const conditions = names.map((_, id) => JSON.parse(game.condition_json(id)));
    const stamina = names.map((_,id) => game.stamina(id));
    const gripTargets = names.map((_,id) => [0,1].map(hand => {
      const region = game.grip_region(id,hand);
      if (region !== undefined) return 1 + region + (1-id)*16;
      const arena = game.arena_grip(id,hand);
      return arena === undefined ? 0 : 65536 + arena;
    }));
    if (!live && match.phase==='match_results') music.stop();
    const cue = rounds.observe(match, now, 'local');
    if (cue) sound.playRound(cue);
    if (live) {
      conditions.forEach((c,id) => scene.particleCues(id,match.arenaTick,c.landing?.tick,stamina[id],
        latestHit?.defender === id && match.arenaTick-Number(latestHit.tick)<10 ? Number(latestHit.attackId) : undefined));
      const impacts = scene.impactSources(conditions,match.arenaTick);
      const cues = effects.observe(match.epoch,match.hazard,match.conditions,now,impacts,
        {stamina,gripTargets,breakaway:scene.breakawaySource(map,match.arenaTick)});
      if (Object.keys(cues).length) sound.play(cues);
    }
    teams.forEach(({score,stamina:meter,notice},i) => {
      score.textContent = match.scores[i];
      meter.hidden = !live || (stamina[i] >= 100 && !gripTargets[i].some(Boolean));
      meter.value = stamina[i];
      notice.textContent = live ? conditionNotice(names[i], match.conditions[i]) ||
        (stamina[i] <= lowStamina ? 'Low stamina' : gripTargets[i].some(Boolean) ? 'Holding' : '') : '';
    });
    // Only a settled verdict is a draw. During the grace interval both
    // the winner and score stay pending while the last body is simulated.
    const drawn = match.phase==='round_results' && match.winner===null;
    if (drawn && drawScreen.hidden) drawNext.textContent='Round '+(match.round+1)+' up next';
    drawScreen.hidden=!drawn;
    label.textContent = match.phase === 'countdown' ? Math.ceil(match.remaining/60)
      : live ? 'Round ' + match.round : match.winner == null ? 'Round '+match.round : names[match.winner] + ' wins';
    label.nextElementSibling.textContent = map.tour
      ? (warning(map,match.arenaTick) || stageInfo(map.id).name)
      : live ? ({
      west_warning:'West walkway cracking', east_warning:'East walkway cracking',
      gust_warning:'High winds coming', gust:'High winds',
    }[match.hazard] ?? 'First to '+match.wins) : '';
    if (match.phase === 'match_results') {
      clear();
      paused = true;
      overlay(true);
      menu.classList.add('break');
      setHelp(false);
      title.textContent = names[match.winner] + ' wins!';
      goal.textContent = names[0]+' '+match.scores[0]+'  /  '+names[1]+' '+match.scores[1];
      celebrate();
      start.textContent = 'Rematch';
      start.focus({preventScroll:true});
    }
  }
  function celebrate() {
    if(matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    for(let i=0;i<64;i++) {
      const piece=document.createElement('i');
      piece.className='confetti';
      piece.style.left=(i*37%100)+'%';
      piece.style.animationDelay=(i%13)*.095+'s';
      piece.style.background=['#ff865f','#ffdb57','#4bf4d7','#ff89db'][i%4];
      piece.onanimationend=()=>piece.remove();
      menu.append(piece);
    }
  }
  function simulate(now) {
    const dt = Math.max(0, (now - last) / 1000);
    last = now;
    if (!paused && !document.hidden && !scene.loading) {
      const ticks = clock.advance(dt, 0, 1);
      for (let i = 0; i < ticks && !scene.loading; i++) step();
    }
  }
  let lastFrame=performance.now();
  function animate() {
    const now = performance.now();
    const frameSeconds=(now-lastFrame)/1000;
    lastFrame=now;
    simulate(now);
    const idle = !started && !selection.open() && scene.animatePreview && !document.hidden && now-lastDraw>65;
    if (!paused || scene.needsRedraw || idle) {
      draw((now - lastDraw) / 1000,frameSeconds);
      lastDraw = now;
    }
    requestAnimationFrame(animate);
  }
  if (import.meta.env.DEV) window.render_game_to_text = () => JSON.stringify({
    paused, match, latestHit, choices, axes:'Y up, -Z toward the far side', players:poses().map((pose,id) => ({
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
      if (!paused) for (let i = 0; i < ticks && !scene.loading; i++) step();
      draw(ticks / 60);
      return JSON.parse(window.render_game_to_text());
    };
  } else {
    // A busy software renderer can delay animation frames while keyboard
    // events continue to arrive. Keep the fixed clock responsive between draws.
    window.setInterval(() => {
      const now = performance.now();
      if (!paused && now - last >= 50) simulate(now);
    }, 50);
    requestAnimationFrame(animate);
  }

  draw(0);
  start.textContent = 'Start match';
  start.disabled = false;
  scene.onGraphicsChange = lost => {
    if (lost && !paused) pause();
    start.disabled = lost;
    if (lost) title.textContent = 'Restoring graphics…';
    else title.textContent = started ? 'Paused' : 'Jelly Melee';
  };
}

boot().catch(error => {
  console.error(error);
  goal.textContent = 'The rooftop could not load. Check your connection and graphics settings.';
  start.disabled = false;
  start.textContent = 'Retry';
  start.onclick = () => location.reload();
});
