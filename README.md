# gang bbeasts

A browser multiplayer physics brawler built around a shared Rust/Rapier simulation and Three.js presentation. The 22-arena tour is playable locally with two people on one keyboard. Two to eight friends can also play from separate browser sessions in a private room.

The [technical specification](TECHNICAL_SPEC.md) is canonical. See the [documentation index](docs/README.md) for implementation order, decisions, and acceptance evidence.

Deploy the game from GitHub using [Vercel and Railway](docs/deployment.md).

## Rooftop melee

Choose **Rooftop melee** on the title screen for a local, first-to-three match on Skyline. The [Sprout fighters](docs/remake/fighter/README.md) use the rolling rig in a separate WASM build. Both players share one keyboard. Press Escape for the controls or to pause. The legacy tour and private rooms keep their existing simulation and roster.

## Play the arena tour

Open the title screen and choose **Host a room** or **Join a room**. **How to play** in the upper left explains movement, grabs, throws, swimming and climbing. The host chooses first to 3, 5 or 7 wins. Each round opens on a shuffled arena. The last surviving fighter earns one win. Standings appear between rounds and everyone returns to the title screen after the champion announcement.

During an online fight the arena fills the window. Press Escape to return to or leave the match. The round continues while the menu is open. The local tour is at `/play/`. Physics practice at `/playground/` is available on the development server.

Hold a hand control near a crate, vent or exposed roof edge to grab it. The HUD shows which hand has the grip. Use the lift control to raise movable crates.

While standing still, tap Jump to jump or hold it to sit. Hold Kick to lie on your back. Hold Headbutt and steer to crawl, or hold it during a run to slide on your belly. Release the button to get up. [Boneloaf’s sitting controls](https://gangbeasts.game/posts?offset=1501593018458) and the [Gang Beasts Master Guide](https://steamcommunity.com/sharedfiles/filedetails/?id=880115067) describe these moves.

On water arenas, steer and hold jump to swim up. Grab a low deck with either hand and hold jump to climb. Staying immersed exhausts a fighter and keeping their head underwater drains breath. A swim stroke can shake off the Night Trawler shark. [Arena guide and gallery](docs/slices/21-arena-tour.md)

On Skyline, if a walkway falls, keep a hand held within reach of the main roof to catch the lip. Hold Space (Coral) or Enter (Blue) to pull onto a clear roof. Steer along the lip to shift where you pull onto the roof. To climb a wall, hold jump and alternate the hand buttons. Keep one hand attached until the other catches higher. For a punch-grab, tap the free hand and immediately hold its button on the second press. While hanging from a rim, tap jump again quickly to spring upward. Repeated springs lose height until your feet touch down. For a handstand mantle, keep a hand on the rim, hold headbutt, then hold jump. Release your grip when both feet swing over the edge. Release jump to stop pulling. Releasing your last hand lets you fall. [Catch behavior](docs/slices/10c2-ledge-catch.md) and [pull-up controls](docs/slices/10c3-mantling.md).

For the production build, run `npm --prefix web run build` followed by `npm --prefix web run preview`. Open `/play/` at the printed local address. [Local match rules](docs/slices/12a-local-rounds.md) and [browser verification](docs/slices/12b-play-skyline.md).

## Open a private room

Start the API and web app in separate terminals using `cargo run --release --locked -p brawler-server` and `npm --prefix web run dev`. Open [Private rooms](http://127.0.0.1:5173/rooms/) and create a room. Copy the invite into a separate browser profile to try joining as a second player on the same machine. Use **Ready up** to mark your seat ready. When all occupied seats are ready, the host can start a match with two to eight players. Focus the arena and use WASD, Shift, Space, J/K and E. Both browsers receive the server’s physical outcomes and scores. Reloading retains your seat and clears readiness. The host role passes to the next occupied slot when the host leaves. [Lobby design and tests](docs/slices/16b-browser-lobby.md)

## Native server

Run `cargo run --release --locked -p brawler-server` for the HTTP service. The [server guide](docs/server.md) lists the available endpoints and configuration.

## Native development

Install Rust using rustup. The repository pins Rust 1.88.0 with rustfmt and Clippy.

```sh
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --workspace --locked
```

The engine has no network, rendering, or wall-clock dependency. `config/physics.json` is the initial versioned configuration.

The passive character uses `config/character.json`. Run `cargo test --locked -p brawler-engine --test ragdoll -- --nocapture` for its mass, anchor, drop and reset fixtures. The same rig is available in the browser's **Test scene → Passive ragdoll**. See [native rig evidence](docs/slices/04a-native-passive-ragdoll.md) and [browser inspection](docs/slices/04b2-ragdoll-browser-inspector.md).

The native `PoseRagdoll` diagnostic adds bounded bind-pose motors using `config/motors.json`. Run `cargo test --locked -p brawler-engine --test pose_motors -- --nocapture`; see [motor contracts and evidence](docs/slices/05a-bounded-pose-motors.md). The separate `config/standing-motors.json` and `config/balance.json` presets enable support-aware standing. Run `cargo test --locked --release -p brawler-engine --test standing -- --nocapture`; see [standing evidence](docs/slices/05b1-native-standing.md). The same preset is available under **Test scene → Standing ragdoll**; see [browser standing and inspection](docs/slices/05b2-standing-browser.md).

The native `LocomotionRagdoll` adds assisted walking/running, turning, braking and procedural leg targets. Run `cargo test --locked --release -p brawler-engine --test locomotion --test locomotion_config`; see [locomotion contracts and evidence](docs/slices/06a-native-locomotion.md). The same controller is available under **Test scene → Locomotion**; see [browser movement and verification](docs/slices/06b-browser-locomotion.md). Native moving-platform response is covered by [moving-support fixtures](docs/slices/06c1-moving-supports.md). Native uphill/downhill walking, running and braking are covered by [slope fixtures](docs/slices/06c2a-native-slopes.md). Flat-ground direction changes and keyboard neutral gaps are covered by [reversal fixtures and native/WASM traces](docs/slices/06c2b1-reversals.md). Varied flat/forward-slope stops and short moving-deck stops are covered by [stopping fixtures](docs/slices/06c2b2-stopping.md), with an explicit moment cap and visible readout. [Rotating-deck traversal](docs/slices/06c2b3-rotating-traversal.md) adds native held/released movement coverage, twenty-second idle checks and bounded support compensation. The [native terrain controller](docs/decisions/0015-terrain-locomotion.md) covers backward and cross-slope travel, landing after release and stumble recovery. Steps and browser terrain acceptance remain in development.

## Browser playground

Use Node 24 (`.nvmrc`). Install project-local wasm-pack once, then build the shared engine before starting Vite:

```sh
rustup target add wasm32-unknown-unknown --toolchain 1.88.0
cargo install wasm-pack --version 0.13.1 --locked --root .tools
npm --prefix web ci
npm --prefix web run wasm
npm --prefix web run dev
```

Open the localhost URL printed by Vite. During development, re-run `npm --prefix web run wasm` after changing Rust or configuration; generated browser files are ignored. Production `npm run build` always rebuilds WASM and copies the current canonical configuration first. wasm-pack installs the matching wasm-bindgen generator on first use. React manages the playground inspector; per-frame rendering stays imperative.

```sh
npm --prefix web run typecheck
npm --prefix web test -- --run
npm --prefix web exec -- playwright install chromium
npm --prefix web run test:e2e
npm --prefix web run build
```

On a larger machine, `npm --prefix web run test:e2e:sharded -- 4` runs the whole browser suite in four isolated groups. Each group uses one browser worker, its own frontend and backend, and a separate results directory. On Linux, the groups use disjoint CPU sets. The default reserves about eight available CPUs per group. Set `BRAWLER_TEST_PORT` to move the consecutive port pairs from their default starting port of 5180.

Browser integration tests start their own local server if needed. For WebKit private-room playtests, use the [local HTTPS setup](docs/slices/19g-graphics-recovery.md#local-https-reproduction). They compare a 600-tick WASM trace against the native release fixture and test canvas resize containment. The production static bundle is in `web/dist`; its directory indexes serve the main menu, local play, private rooms and the diagnostic playground.

The [jump benchmark](docs/slices/15i-snapshot-clock.md#measuring-a-standing-jump) and [punch benchmark](docs/slices/15j-punch-feedback.md#measurement) each run 20 fresh private matches and can enforce the 150 ms p95 response target against the production build.

## Playground controls

Open `/playground/` directly. For a repeatable west walkway rescue, choose **Ledge rescue** or open `/playground/?scene=ledge`. Hold J and K to catch, then hold Space to pull up.

Choose **Passive ragdoll** to inspect the fifteen-body rig paused at tick zero. Select a limb for readings and impulses, enable joint frames/colliders, then resume to observe its unpowered fall. Joint limits and anchor separation are available in the inspector. Scene switching starts a fresh world with default tuning. Choose **Standing ragdoll** for the supported standing preset. Toggle character control, inspect support and per-joint effort/velocity targets, or shove the selected body with a 10 N·s +X impulse. Pale parent joint axes show the bind-pose target; saturated child axes show actual orientation. Reset and physics tuning preserve the control toggle. Scene changes discard unsubmitted tuning drafts. Ragdoll recording is not implemented; recording controls apply to the cuboid scene.

Choose **Locomotion**, resume and focus the canvas to walk with WASD/arrows and run with Shift. Directions use world axes (forward −Z, right +X). Hold the arrow buttons or activate them with Space/Enter for an alternative; the Run checkbox selects running. Pause, reset, disabling control and focus/visibility loss clear movement. Pale joint axes show the requested gait. The stopping-moment readout reports bounded righting assistance during release. The separate support-moment readout reports rotating-support compensation; it is zero on the current flat playground. Use Space in the focused canvas or the Jump button to jump. Holding Space gives one takeoff. Directional input provides limited steering in flight. Reset after falling from the open platform. A fallen character automatically attempts to get up after settling on a supporting surface. To inspect it, disable character control, select the chest, shove it, resume, then re-enable control after the fall. The movement inspector reports recovery effort.

With Locomotion running, click the canvas with either mouse button to punch with the corresponding hand. Hold to keep reaching after the punch. J and K and the two hand buttons provide the same controls. The inspector shows each hand’s phase.

Choose **Local sparring** for a two-fighter encounter on one keyboard. Resume to focus the canvas. Coral uses WASD, left Shift, Space and J/K or mouse buttons. Blue uses arrows, right Shift, Enter and comma/period. Tap a hand control to punch, or hold through the punch to grab a nearby opponent. For a charged standing headbutt, tap Q (Coral) or M (Blue), then immediately press and hold the same key. The fighter leans back before striking. Hold jump and headbutt together from a standstill for a belly flop. A torso hit shoves the opponent and does little damage. For a diving headbutt, get a running start, jump, and keep jump and headbutt held. To charge a flying headbutt, jump, tap headbutt, then immediately press and hold headbutt again. A hard head-first landing after a missed diving headbutt can knock you out. F kicks for Coral and N kicks for Blue. In a private room, F kicks for your fighter. Hold kick during a run to slide feet-first. Release kick to leave the slide early. Keep running and hold kick for about one second to lunge feet-first into a diving dropkick. Jump and hold kick to dropkick with both feet. Tap headbutt during the airborne dropkick for a forward boost. For a charged dropkick, tap jump and kick together, release both, then immediately hold both. For a drop slide, tap jump, tap kick separately, then hold both in the air through touchdown to slide forward. A clean charged hit deals more damage, and a hard miss costs more health. To flip kick, hold kick for half a second on the ground, then jump to backflip and kick upward. Moving forward weakens the counter. A hard landing after a miss can knock out the attacker. While knocked out, tap jump or an attack to wake sooner. A fresh tap counts up to twice per second. The first knockout lasts three seconds. Each repeat adds up to a second, capped at nine seconds. Staying conscious for ten seconds removes one second of that penalty. After control returns, damage ramps from zero to full over four seconds. Hold E (Coral) or slash (Blue) to raise both free arms, or to lift what you are holding. Release the last gripping hand while lifting to throw. A slow release sends the opponent forward. A running or spinning release follows the hand’s swing. Both fighters can move, punch with a free hand and see which limb each hand holds. The stamina readout drops while gripping and recovers once you have released both hands for half a second and have a foot on a surface. Walking with a grip uses up to 25% less base stamina. Heavy loads still strain the hands. Exhaustion releases the grip. The panel counts qualifying hits and displays the latest hit region and points. Punch damage can knock a fighter out. The condition readout tracks health, knockout and recovery. A downed fighter drops their grips and recovers on the same physical rig. Reset encounter starts both fighters at their original spawns and pauses the simulation.

**Throws and counters.** For a power throw, tap headbutt as you release a rising opponent while they are still in reach. For a slam, keep your grip and release Lift once the opponent is raised. Throwing someone hard into a wall or rail can also knock them out. A particularly fast running or spinning throw can break their own handholds. For a sunset flip, grip the opponent’s head or upper body with both hands, hold Lift and headbutt to bring your legs up, then release headbutt while steering over them. For Crouching Tiger, hold jump, kick and headbutt together from the ground. You lean back, move slowly and can punch upward. After jumping, new handholds take a moment to catch.

Choose **Strike practice** to punch a suspended 2 kg pad. Resume, then use either hand. The pad can swing and twist. The displacement readout measures horizontal distance from its resting line. Reset hangs the pad at rest again.

Choose **Low stairs** to inspect the same three 10 cm risers as the native traversal test. Resume and walk forward with W or ↑. The standard approach climbs all three risers. The same foot-placement check works on moving decks. [Fixture and reproduction](docs/slices/06c2b4b-stairs.md)

Pause to enable exact single-step. Reset reconstructs the fixture and preserves the paused/running mode. Slow motion changes playback cadence without changing physics dt. The upward impulse is queued once for the next tick. Enable **Show colliders** to inspect Rapier geometry.

**Apply tuning** validates gravity/solver settings and restarts paused. **Export configuration** downloads the running configuration. **Export recording** saves completed ticks and impulses; **Import recording** loads a compatible file paused at tick zero. Resume or single-step to its exact endpoint, then reset to return to live play. During replay, export preserves the entire imported recording. Logs are limited to 10 simulated minutes, 1,024 impulses and 256 KiB; reset starts a new log after a limit is reached.

Reproduce a browser recording with the same engine sources/toolchain natively:

```sh
cargo run --quiet --locked --release -p brawler-engine --example replay_fixture < fixture-recording-v1.json > trace.json
```

The trace includes initial state and every completed tick as position, XYZW quaternion, linear velocity, angular velocity and mass (14 floats). See [recording contracts and evidence](docs/slices/03b-recording-tuning.md). This validates the cuboid fixture, not full-game deterministic replay.
