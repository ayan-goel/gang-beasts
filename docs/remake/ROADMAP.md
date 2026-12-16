# Remake roadmap: play like console Gang Beasts, melee only, keyboard in the browser

Goal: the browser game should play and look as close to Gang Beasts on Xbox as an original-art game can. Ayan's constraints: keyboard browser controls only, Melee mode only, and redoing much of the repository is fine.

References: [mechanics research](../research/gang-beasts-mechanics.md) (balance, damage, knockouts, grabs, stamina) and [melee reference](../research/melee-reference.md) (rules, PC bindings, move inputs, camera, look, hazards). Every mechanic below names its source. Anything no reliable source confirms is left out.

## What changes and why

The current fighter is a footed ragdoll that walks on stepping legs. Pose motors and a "poise" assist hold it up. Gang Beasts works differently: an invisible ball rolls under the hips, and capped steering forces keep footless capsule bodies upright and aim their limbs (Fandom "Beasts"; `RunCycleRotateBall` and `AlignToVector` in shipped code). Most of the old feel problems, such as unprovoked falls, missed punches and stiff hits, come from that difference. So the character layer is rebuilt from scratch on Gang Beasts' model. Transport, rooms, lobby, snapshots, audio plumbing and the deploy pipeline stay as they are.

Art follows the reference's look (melee reference §6). Beasts are soft gumdrop capsules about 1.45 m tall with no neck, white pupil-less eyes, tube arms ending in mitten fists, and short footless stumps. The material is soft, glossy and clay-like, with ambient occlusion and soft shadows, and **no ink outlines**, because the real game has none. All models, faces, costumes, maps, music and sounds are original. Blender, run headless from Python, is the main pipeline for fighters, maps, props and baked lighting.

## Chunks

Each chunk lands only after native tests, browser tests and a playtest. Merges to main (which deploys) happen at the marked milestones once the full suite passes.

| # | Chunk | Source for the mechanic | Done when |
|---|---|---|---|
| 1 | **Beast body.** Capsule rig with mitten hands and footless stumps; a ball rolled under the hips; whole-body upright steering about the ball; per-limb aim drives; walk, turn, jump. Falls only from impulses and ledges, then gets up on its own. | Wiki "Beasts", mod code `RunCycleRotateBall`/`AlignToVector`, HFF reference design | Native tests: stands 20 s without drifting, walks and runs at speed, survives reversals, jumps, a light shove only rocks it, a heavy shove topples it and it gets back up, a limp body stays down until revived |
| 2 | **Melee core on the new body.** New `Duel` built on beasts behind the existing server and WASM API. Per-hand tap-to-punch and hold-to-grab with a 0.2 s split. Damage from collision impulse with head/stomach weak points. 100 HP, a 40-point single-tick knockout, +1 s per knockout, 4 s of fading damage reduction after waking, mash jump to wake. Old character module and its tests removed. | Dev Discord quote, patch 1.13/1.16, mod code `armActionTimer` | Local and online matches run on beasts, the old suite's behaviour tests are rewritten against the new body, and the full suite passes |
| 3 | **Grapple.** Per-hand grab joints on bodies and the world, grip stamina (drains while holding, even on the ground), lift overhead, throw with momentum, drag a limp body, hang, climb by alternating hands, ledge pull-up | Patch 0.2.6/1.13 notes, mod code grab joints, Steam guides | Native fixtures for grab, lift, throw distance, hang time, climb; browser grab and throw |
| 4 | **Moves.** Kick (tap) and lie back (hold), dropkick (jump then kick) and backflip (kick then jump), headbutt (tap), charged headbutt (tap then hold), flying headbutt (jump then headbutt), duck and crawl, sit, belly slide (sprint, headbutt and kick together). Missing a dive can stun yourself. | Melee reference §3, patch 0.2.5/0.6.0 | One native fixture per move; browser move check |
| **M1** | **Merge: new physics fighting**, once chunks 1–4 beat what is live in a side-by-side playtest | | |
| 5 | **Keyboard controls and melee rules.** PC defaults adapted for the browser: WASD; Space to jump, held while moving to run, held while still to sit; Shift lift; `,`/`.` or the mouse buttons for the left/right hands; M kick; Q headbutt instead of Ctrl, because Ctrl+W closes the tab. Second local player on the arrows and numpad. Melee only: last beast standing, draws, a wins target of 1–8, a balloon scoreboard, Tab for scores, eliminated players spectate. Developer playground and test scenes are removed from the public build. | Melee reference §1–2 | Controls and rules tests; two-player local and online matches |
| 6 | **Party camera.** One shared camera from a high three-quarter angle that frames the group, with preset angles cycled by ←/→ and no free orbit | Melee reference §5 | Camera framing tests at 2 and 8 fighters |
| 7 | **Fighters in Blender.** Gumdrop beast mesh with eyes; skinned to the 15-part rig with blinking and closed eyes on knockout; twelve body colours plus original costumes; glossy clay material; soft shadows, ambient occlusion and colour grading in the renderer | Melee reference §6 | glTF exported with meshopt; renderer tests; screenshot review |
| **M2** | **Merge: controls, camera and new fighters** | | |
| 8 | **Stages in Blender.** About six original melee stages, each built on a hazard type the reference uses: pit/ring-out, train, grinders, conveyor into a fire pit, fans and wind, water with drowning, moving platforms and snapping cables, breakable glass and panels. Lighting baked in Blender, exported to glTF, compressed with meshopt. Some stages escalate over time. | Melee reference §6 hazard table | Each stage has a native hazard fixture and a browser load and playtest |
| **M3** | **Merge: stages** | | |
| 9 | **Sound and polish.** Original strike, grab, knockout, bell and crowd sounds, plus a music pass. Generated audio is used only where it beats synthesis, within a few dollars. | | |

## Left out because no source confirms it

- **Charged punch.** No source documents a charge input: holding the button grabs. The "haymaker" is just a punch thrown with run or spin momentum, and it arises from physics on its own (mechanics research §3, melee reference §3).
- The exact round timer, draw window, hold thresholds for Ctrl/M/Space, and frame timings of strikes are unpublished, and the footage was too edited to time. Values for these are marked as ours in code and config.

## Process

- Atomic chunks: each one is tested and playtested before the next starts.
- The browser suite runs in shards on a temporary 32-vCPU cloud computer, which is destroyed when idle.
- Comments follow Ayan's commenting standards: they explain why, document invariants, and avoid filler.
