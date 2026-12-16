# Playable content provenance

| Content | Authoring source | Current use |
| --- | --- | --- |
| Tour arenas, moving hazards and water | [Authored layouts](../tools/tour/build.py), [original deck prints and panoramas](../tools/skyline/tour_art.py), [props and water rendering](../web/src/rendering/tour) | 21 additional stages share the physical manifests between Rust and WASM |
| Skyline footprint, spawn layout, crates, ventilation units, breakaway walkways and schedule | [Original map manifest](../assets/maps/skyline/map.json) | Shared collision and gameplay data |
| Rooftop trim, vent grilles, crate bands, exterior buildings and materials | [Original procedural scene](../web/src/rendering/SkylineView.ts) | Geometry generated locally at scene creation |
| Broadcast bean fighters, raised eyes, mitten hands and coded wristbands | [Original mesh authoring source](../tools/fighter/model.py) and [exported GLB](../assets/fighters/roof-crew.glb) | Local and online Skyline fighters. Skin weights and joint pivots follow the physical rig |
| Coral and Blue diagnostic fighter geometry | [Rig dimensions](../config/character.json) and [procedural view](../web/src/rendering/RagdollView.ts) | Physics playground inspection and sparring |
| Match interface and rooftop mark | [Game screen](../web/src/app/SkylineGame.tsx) and [styles](../web/src/app/skyline.css) | Local start, scoreboard, pause and rematch |
| Main menu rooftop illustration | [Current cover](../web/src/menu/sunset-relay.webp) | Generated from the current Blender fighters. The [original illustrated poster](art-history/skyline-scramble.webp) is archived outside the client. |
| Arena paint and panoramic city | [Roof painter](../tools/skyline/roof_print.py), [sky painter](../tools/skyline/station_sky.py) and [district geometry](../web/src/rendering/StationDistrict.ts) | Seam lines, masonry, marquee, outlined test card and distant roofs |
| Bricolage Grotesque Latin variable | [Original font project](https://github.com/ateliertriay/bricolage), [redistributed license](../web/public/BRICOLAGE-OFL.txt) | Self-hosted display and interface typography |
| Lobby and stage previews | [Rendering source](../web/scripts/preview-studio.js) | The current Sprout rig and wardrobe appear in all 10 Jelly and 22 Classic scenes. The same pass renders the outfit portraits and favicon. |
| Walkway and wind warnings | [Original oscillator scores and envelopes](../web/src/audio/matchTone.ts) | Four runtime-synthesized global cues. [Pulse timings and peak level](slices/17c-hazard-audio.md#original-cues) |
| Grip acquisition, strain and release | [Original filtered oscillator sweeps](../web/src/audio/gripSound.ts) | Three camera-relative cues generated at runtime. [Peak levels and duration](slices/17f-grip-audio.md) |
| Sudden-death crosswind | [Original filtered noise and envelope](../web/src/audio/crosswindSound.ts) | Continuous wind during the active gust. [Level and loop measurements](slices/17l-crosswind.md) |
| Walkway detachment | [Original noise transient and decaying metallic modes](../web/src/audio/breakawaySound.ts) | One spatial crack at each roof connection. [Waveform and level measurements](slices/17k-breakaway-audio.md#original-sound) |
| Rooftop footsteps | [Original damped heel tap and filtered sole noise](../web/src/audio/footstepSound.ts) | Camera-relative walking and running on fixed surfaces. [Measured waveform](slices/17j-footsteps.md#sound-and-verification) |
| Rooftop landings | [Original downward triangle sweep](../web/src/audio/landingSound.ts) | Camera-relative thump scaled by solved upward impulse. [Measured levels and duration](slices/17g-landing-audio.md) |
| Combat impact | [Original synthesized thud](../web/src/audio/impactSound.ts) | A seeded noise transient and downward pitch sweep, generated once per audio context. [Spatialization and level limits](slices/17e-strike-audio.md) |
| Knockout and get-up announcements | [Original condition tone definitions](../web/src/audio/matchTone.ts) | One descending knockout tone and two rising get-up pulses. [Timing and peak level](slices/17d-fighter-condition.md#sound) |
| Round countdown and results | [Original sine sweeps and envelopes](../web/src/audio/matchTone.ts) | Five centered cues for countdown changes, the start of play, round wins, draws and match wins. [Pitch and level](slices/17h-round-audio.md) |
| Skyline arena music | [Original eight-bar score and synthesizer](../web/src/audio/arenaScore.ts) | Looped instrumental for active local and private rounds. [Source levels and mix](slices/17i-arena-mix.md#measurements) |

These entries use geometry, colors and layouts authored in this repository. Three.js supplies the MIT-licensed rendering library and geometry primitives. The fighter model uses original repository geometry and colors. Other core effects and final audiovisual acceptance remain open.
