# Contact and recovery review

For the December 16 pass I compared the supplied still with eight gameplay recordings. I sampled overview sheets first, then cropped continuous stretches around contact at 2–20 samples per second. Times below are seconds from the start of each recording. Allow a sampling interval either side of a boundary. Cuts, screen perspective and edits rule out inferring world velocities, input latency or exact damage. These are visible motion targets for the original game. No frames ship.

| Recording | What is visible | Consequence for play |
| --- | --- | --- |
| [Basic controls](https://www.youtube.com/watch?v=hm4j99LBiHg&t=65s), 29.97 fps, 20 samples/s | The standing headbutt winds back at 65.30–65.40, dives down around 65.50–65.60, and is upright again by 65.85. The feet never leave the roof. | A missed tap should recover on its feet. Drive the neck briefly and stop forcing the torso through the floor. |
| [Diving headbutt](https://www.youtube.com/watch?v=bMENEa7hZ9M&t=103s), 59.94 fps, 20 samples/s | Red closes on blue between 103.95 and 104.20, first visible head contact is around 104.25, and blue tips sideways by 104.35. Blue moves about one displayed head width in the next 0.15 s. Red is upright again near 104.95, while blue remains down at 105.67. | The dive commits the body. Its distance is not a standing attack range. Check opponent displacement separately from damage and prevent a second hit from the same swing. |
| [Throw guide](https://www.youtube.com/watch?v=auorLDRlvEw&t=38s), 60 fps, 10 samples/s | Red has both arms down toward green on the floor at 38.60. The load rises around 39.2, clears at 39.4, is high by 39.5 and separates around 39.6. The edit obscures initial contact. | Reach down before lifting. Keep a physical wrist attachment throughout the rise, then preserve momentum on release. |
| [Ring bout](https://www.youtube.com/watch?v=lbHLIEq0go4&t=236s), 10 samples/s | Blue lies across the ring at 236.0. The other fighter steps around, holding one end at 236.7–237.1. The near end rises at 237.2, the far end still trails at 237.5, and the load swings into the air by 238.2. | Aim arms at reachable limbs as well as the chest. A feet-first lift should pivot differently from a sideways lift. |
| [Same bout](https://www.youtube.com/watch?v=lbHLIEq0go4&t=225s), 2 samples/s | Both fall at 225.5–226.0. Blue starts rising by 228.5 and the other fighter by 229.5. A later fall between 234.5 and 235.0 lasts through 237.0. | Roughly 2.5–3.5 s on the floor in the first exchange, with no input telemetry or reliable knockout indicator. Retain the existing 3 s first knockout. |
| [Wall climb](https://www.youtube.com/watch?v=STCV73bTJLY&t=148s), 30 fps, 3 samples/s | At 148.33 the arms are up against the wall. The body rises in stages, head at lip by 152.0, torso above by 153.67, roll over the edge around 155.0. The failed attempt at 94.6–95.2 slips back. | Check catches below the lip, alternating holds, and support after the hips clear. |
| [Punch demonstration](https://www.youtube.com/watch?v=hm4j99LBiHg&t=238s) and [ring exchange](https://www.youtube.com/watch?v=lbHLIEq0go4&t=211s) | A free punch extends over roughly 0.15–0.20 s, as recorded in [the first timing pass](footage-timings.md). In the bout the extended arm is already between fighters by 212.0, before they crowd together at 212.5. | Test short taps from either side, including small lateral offsets. Require actual collision during extension. |

I also checked [four-player play](https://www.youtube.com/watch?v=I_T0mdIoMyE&t=226s), [the station](https://www.youtube.com/watch?v=bp1aoh6OmY8&t=154s) and [a moving deck](https://www.youtube.com/watch?v=Xd2Qji6Qft0&t=32s). The camera tracks multiple people and occludes the wrists, so those sequences are useful for judging readability but poor samples for contact timing.

In the supplied image the central red fighter's round head spans about 28% of standing height. Its shoulder to mitten spans about 40% with the elbow bent. The head and belly have distinct contours. Use the wrist and shoulder centres of the physical rig when skinning so extended hands visually meet their grips.

## Shared engine checks

On the previous build the isolated keyboard miss left the head at 0.58 m after 29 steps, with health down to 93.94. All eight pickups starting from the ground failed. The old carry test started with a standing player already attached.

The new 60 Hz tests measure displacement one second after contact input, with starting gaps from 0.49 to 0.84 m and offsets up to 0.14 m. Require at least 0.22 m for a standing headbutt and 0.08 m for a punch, with one collision per attack and none across a 1.48 m gap. These are local playability thresholds above ordinary sway, not converted video pixels. Check both a running miss and a planted miss. For pickups, rotate a free, unconscious rig onto its front and back, then approach from four directions. Require both hands to attach and the held centre of mass to clear 0.78 m, with the lifter still upright after 80 steps.

## Variants and inputs

The [headbutt and climbing references, sections 4 and 7](gang-beasts-mechanics.md) distinguish a tap, a follow-up hold and a jump into a forward dive. The physical dive uses the same free rotation principle as the existing dropkick, with the direction reversed. The second press extends the wind-up of a single hit. Holding a hand during recovery preserves the grab request without queuing an extra punch. The high-wall test climbs 2.4 m using alternating contacts and waits for the landing to settle. Keeping a single contact cannot walk up the wall.

## Browser replay

After the same diagonal keyboard approach, the revised WASM build produced one head contact on simulation tick 176. The opponent's hips moved about 1.9 m horizontally after the hit and fall, while the attacker stayed standing. With a left punch the chest contact was at tick 172 and the opponent moved about 0.84 m. A miss at spawn left the head at 1.24 m and health at 100. These values describe one replay, not every fight.

A wrist-to-wrist grip exposed a second lifting problem. The wrists reached 1.6 m while the opponent's hips stayed at 0.58 m. Two hands now share the carried mass. The same replay raises the hips from 0.61 to 1.40 m in 45 ticks. The floor tests also run with lift held before the hands connect, for 16 cases in total.

## Second timing pass

I compared the [standing swing](https://www.youtube.com/watch?v=hm4j99LBiHg&t=65s) against the keyboard replay. In the 20 Hz samples, 65.25 s is near neutral, 65.40 is the end of the backward tilt, 65.55–65.60 the deepest forward dip and 65.85 the upright return. This suggests roughly 9–12 simulation steps back, 9–12 into contact and another 15–18 to reset. Before the revision the trunk barely loaded. An unopposed test recorded only 6.2 cm of head travel behind the hips and 2 cm at the chest. In the [dive](https://www.youtube.com/watch?v=bMENEa7hZ9M&t=104s), the other fighter goes from vertical around 104.25 to sideways around 104.4. The diving distance does not establish standing range.

In the [throw guide](https://www.youtube.com/watch?v=auorLDRlvEw&t=38s) the carrier leans away from the load at 39.3–39.5 and the two bodies separate around 39.6. By 39.7 the thrown fighter is above and beyond the corner. Rechecking the [Steam announce trailer](https://store.steampowered.com/app/285900/) in two-frame increments at 60 fps, the held body tilts at about 30.15, the hands come apart around 30.32–30.35 and the thrown body crosses most of its own length by 30.48. The angle and a second grab prevent metre calibration. On the keyboard replay before this change, release from a stationary two-hand carry moved the hips only 2.6 cm horizontally in 38 steps. The new throw should have a separate wind-up and launch, with extra range from running or swinging as described in [mechanics §6](gang-beasts-mechanics.md). Numerical launch speeds are local tuning.

### Revised replay

With the same 60 Hz test, the head reaches 0.30 m behind the pelvis, then 0.31 m forward. The chest travels 0.07 m back. The rotating neck and spine stop driving as the head passes the torso. The browser's diagonal approach still produced one head contact and a knockdown. In a second run starting with two wrist grips, the opponent's hips travelled 3.44 m horizontally in the first 38 steps after release. A run-up increases launch speed. The same commands interrupted by focus loss simply remove the grips.

Reaching prefers a nearby upper arm or torso on a standing rival. A low approach can instead catch the nearest ankle, leg or other exposed part, with a tolerance of one mitten radius and the usual obstruction test. The player keeps direction control. The short assisted approach stops after 48 simulation ticks in range, and tests reject grabs at 1.9 m.
