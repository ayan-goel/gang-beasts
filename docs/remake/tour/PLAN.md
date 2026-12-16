# Jelly tour

The title screen offers one keyboard or an invite link for the same Melee game. Both use the rolling rig, the same ten-stage rotation, the same match targets and player cosmetics. Keep existing tour rooms compatible while introducing the new room type. Use the [melee evidence](../../research/melee-reference.md) for rules, costumes and shared camera, [movement and strikes](../../research/gang-beasts-mechanics.md) for fight mechanics. Stage architecture and obstacle combinations are original.

## Shared contracts

* Stages in order are `skyline` (Sunset Relay), `cloud-courier`, `ice-radio`, `metro-splice`, `kiln-line`, `orbital-dock`, `crane-yard`, `carnival-wheel`, `rolling-stock`, `drum-machine`. Read object sizes, spawn points and transformation schedules from `assets/maps/tour.json`. Use all existing physics solids, including vents, without moving them for decoration.
* A new stage exports one meshopt GLB in `assets/maps/relay-tour/<id>.glb`. Export Y up, metres, linear vertex colours, following the Blender helpers in `tools/blender/relay/geometry.py`. Each named mesh `Body1`, `Body2`, etc. is in local coordinates, centred on its own collision volume. A body starts at its authored center. The renderer supplies position and quaternion including parent motion. Optional `Glow1` etc. attach to the same parent, using an unlit material. Static art is absolute, named `Set` and `Lights`. Keep the view from positive Z clear and the visual walkable top within 5 cm of the physical top. Surrounding structures are backdrop only. Keep all moving transforms on an outer group to preserve meshopt scale and offset.
* Animated background meshes start at a local pivot. Each stage has `assets/maps/relay-tour/<id>.json` containing `name`, `hint`, `sky`, `haze`, `sun`, `fill`, `floor` (colours as CSS hex), `sunPosition` (three numbers), and `actors`. Each actor is `{mesh, at:[x,y,z], spin?:[x,y,z], drift?:[x,y,z], period?:number, loop?:boolean, glow?:boolean}`. Spin is radians per second about local axes. Drift is sine amplitude or total travel for a looping translation, with period in seconds. Starting position is at time zero. Additional scenery can be animated by repeating a mesh with multiple entries. Sky, floor textures and ambience are loaded separately in the web client.
* The wardrobe uses `web/src/rendering/relay/Wardrobe.ts` and the existing Blender skeleton. The first seven looks keep their order. Use at most 32 looks and eight body tints. Each chosen look and tint has one integer index. A fixed seed plus round number identifies a stage on every machine.

## Checkpoints

1. Add a shared stage catalog and deterministic fixed/random rounds in the engine and WASM. Test all spawns, opening platforms, transformations and score retention.
2. Build Blender sets in two independent groups and extend the wardrobe. Validate each exported mesh with a loader, check the alignment, and play each map from the shared camera. Test every costume in the selector.
3. Assemble the keyboard tour with stage selection, soundscapes, wins, settings and a celebration. Inspect each scene during play. Keep PNG evidence under this folder.
4. Expose the same tour through the server, room handshake and remote scene. Test two independent browsers, reconnect and a complete series.
5. Before release, run builds, native and browser tests and the split-host check. Verify the deployed game against the chosen revision.
