# Browser melee roadmap

Two to eight players share a stage. A hit can rock a fighter or leave them limp. Getting knocked out gives opponents a chance to carry you to the edge. The last player still on the stage wins. Keep keyboard play, local matches and private rooms. Build original characters, sets, sound and presentation.

## How to read the evidence

- [Mechanics](../research/gang-beasts-mechanics.md) covers balance, strikes, recovery and grips. [Melee reference](../research/melee-reference.md) covers rules, inputs and framing. Check the relevant source before adding a move. Skip moves that have no support, including a dedicated punch charge.
- [Footage review](../research/footage-timings.md) lists visible events and uncertainty. A shot ending during a grip gives a lower bound. A moving camera or a hidden input cannot establish a speed or button threshold. Document new observations alongside the local measurement that they inform.
- The project owns its physics constants. Use fixed 60 Hz inputs and compare travel, tilt, contact, recovery and drift across multiple starting orientations. Evaluate normal play from the shared camera too.

## What is running

The server and standard browser build use `character::Duel`. A [separate local preview](fighter/README.md) runs the rolling fighter on Skyline with the original Sprout skin, punches, recovery, ring-outs and scoring. Lab and arena use the same stage collision mask. Elimination sensors cannot support a jump or recovery. Both hands now hit in the practice fixture. Held buttons reach without punching.

The preview supports independent grips, fatigue, lifts and release in motion. Breath is still a placeholder. Standing kicks and headbutts now drive the rig. A jump followed by kick drives both feet forward. Other variants are still pending. Keep the working game in place until these paths have working replacements and the same behavior tests pass on both builds.

## Order of work

| Step | Change and evidence | What proves it works |
| --- | --- | --- |
| 1. Support and movement | Keep the rolling support and fifteen visible body parts. Check the actual arena, moving surfaces, sensors, jumps and falls. Mechanics §2, Crane opening. | Test 20 s idle, reversals, diagonal movement, single jump per press, light and heavy shoves, a ride on a translating surface and a fall past a sensor. Check torso recovery separately from resuming control. |
| 2. Strike and recovery | Give each hand its own tap and hold state. Let contact impulse and the body part hit determine damage. Mechanics §§3–5, patch 1.13. | Test both hands at several ranges, clear misses, windup and recovery boundaries, simultaneous impacts, no repeated damage for one strike, no damage while limp, and progressively longer knockouts. Test a real round on the new rig. |
| 3. Grip and release | Attach each hand to a body or the world. Preserve momentum through lifts and releases. Support grip fatigue, dangling and pulling up. Mechanics §§6–7, Crane 00:24. | Compare one hand with two, carry a limp fighter, release at rest and in motion, swing at a ledge, pull up, exhaust a hold and disconnect during a grab. Check that no joint survives release or reset. |
| 4. Other moves and hazards | Kick, headbutt and airborne variants, crouch, slide and self-stun on misses. Retain prop impacts, water and existing stage interactions. Melee §3, mechanics §§3–4 and patch 0.6.0. | Each move needs contact and miss cases. Repeat on moving decks, near a drop and in a crowd. Retain the existing map, water, replay and network regression tests. |
| 5. Switch the playable game | Use one simulation for WASM and the server. Keep the snapshot format and audit every consumer of the body definition. | Replay matching inputs locally and online. Verify poses, grip ownership, landing sounds, elimination, spectating, score and rematches at two and eight players. Remove superseded code only after parity. |
| 6. Keyboard and rounds | Melee only. WASD, Space to jump or hold to run, comma and period for hands, Shift to lift, Q to headbutt and M to kick. Reserve arrows for the second local player. Keep camera keys separate. Melee §§1–3 and 5. | Test simultaneous keys, focus loss, short taps, held keys, both local players, draw, win target, spectator controls and framing of distant survivors. Keep development fixtures out of the public menus. |
| 7. Blender fighters | Build the skin against the same fifteen segment centers as the engine. Give the cast distinctive faces, silhouettes and headwear. Support tint, blinking and closed eyes while limp. Melee §4. | Generate both detail levels in Blender. Verify bone names and order, four normalized weights per vertex, eye morphs, palette, poses and meshopt decoding. Review renders and gameplay at near and far zoom. |
| 8. Blender stages and sound | Author original sets, props and lighting in Blender. Start with one playable stage using a documented hazard from Melee §6. Expand only after checking collision and sight lines. | Test moving anchors, visible edges, detached props, lighting and shadow cost. Confirm the bell fires once per elimination and that impacts, grabs and landings remain distinguishable. |

## Shipping a change

Keep each step small enough to test in isolation. For each change, record the source, run its focused tests and exercise it in play. Capture a screenshot for visual changes. A lab-only improvement stays on the development branch until it works in a match. A complete, independently playable improvement can ship without waiting for unrelated art or stages.

Before **any push**, run the locked Rust workspace tests, formatting and lint checks, WASM build, web type checks, unit tests, production build and all browser tests. Run the browser shards on a temporary 32-vCPU computer and release it when done. Apply runner patches with `git apply --index` so new files are included. Verify the tested revision still matches the merge candidate. Merge each passing, finished change into main and check the deployed client and server together.
