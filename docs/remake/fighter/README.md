# Sprout on Skyline

![Two Sprout fighters on Skyline during a punch](contact.webp)

Sprout is a two-leaf rooftop mascot with an asymmetrical crown, knotted scarf, seed badge and tintable body. The models have 7,928 and 3,186 triangles. Both have the same fifteen independent bones as the physics rig. The eyes close with the `ClosedEyes` shape key. The material samples the existing 16-slot palette. The meshes use meshopt compression and retain metre-space positions and inverse bind matrices.

## Build and check

Use Blender 4.2 LTS and Node 24. From the repository root, after the [normal development setup](../../../README.md), run the following.

```sh
npm --prefix tools/blender ci
npm --prefix tools/blender run fighter
npm --prefix web test -- --run src/rendering/fighter
npm --prefix web run wasm
npm --prefix web run dev
```

Open `/melee/` on the Vite server. The separate WASM output under `web/src/generated/rolling` prevents this match from changing the room client. The match uses the existing two-player keyboard layout. Coral moves with WASD, jumps with Space and punches with J and K. Blue uses the arrows, Enter, comma and period. Use the corresponding Shift key to run. Press Escape to pause or resume. At the end of the series choose Rematch. Z and X rotate the view. Hold a hand to grab a nearby fighter or surface. Coral lifts with E and Blue lifts with slash. Build momentum, then release the hand keys to throw. Coral kicks with F and headbutts with Q. Blue uses N and M. Water and private rooms are outside this match.

![Coral lifting Blue with two grips on Skyline](lift.webp)

For reproducible pose checks, open `/melee/?step` on the development server and press Space to start. Send keyboard events as usual and call `advanceTicks(210)` to complete the countdown and settle the fighters for half a second. Each call returns the current round, hip and head positions, vitals and latest contact. The manual clock lets the same input sequence reach the same physics tick on software rendering.

## Checks on the first playable build

A close right punch contacted the head on tick 204 in a keyboard exchange. The next two hits rocked Blue and knocked it down. Blue recovered before Coral ran off the west side. The score changed only on elimination. A second playthrough covered a simultaneous draw, first to three wins, restart and pause. Quick jump taps between ticks and a press held during a previous punch both have regression tests. On this software renderer, frame rate does not predict performance on a hardware GPU.

## Edge recovery

![A one-handed catch near the south rim](ledge.webp)

Hold either hand near an exposed edge and steer back toward it while falling. Hold jump once a hand catches to pull up. An obstructed landing blocks the pull. Release both hands to drop. In the manual build, advance 210 ticks after starting a fresh game, hold S for 270, switch to W with J and K for 24, then release W for 90. Coral catches the south edge with the right hand. Hold Space for another 165 ticks to return to the deck.

## Dropkick

![An airborne two-foot strike in the keyboard preview](dropkick.webp)

Jump, then press kick in the air. A missed kick leaves the fighter down on the deck. Both feet can make contact, but the same attack can only score once against a given opponent. In a short-range browser test, the hit registered on tick 202 and the kicker fell back to the roof. This build still allows substantial landing damage after a successful hit.
