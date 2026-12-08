# Fighting feel: punches, headbutts, knockdowns, grabs and throws

Playtesting found that punches did not connect, headbutts barely mattered, fighters fell over with nobody touching them and grabbing felt unreliable. This slice reworks the server's fight physics against the [Gang Beasts mechanics research](../research/gang-beasts-mechanics.md). Everything still runs inside the authoritative `Duel` step, so private rooms, local play and the playground share one implementation. New tuning lives in `config/combat.json` schema 1. `hands.json` and `grip.json` move to schema 2, `impact.json` to schema 2 and `consciousness.json` to schema 2.

## What was wrong

| Symptom | Measured cause |
| --- | --- |
| Punches did not land | The arm swung up and outward about the shoulder. Across 40 staged taps at 0.5–0.8 m the fist passed above and beside the opponent's chest and never touched. The few hits in older fixtures came from the attacker toppling forward. |
| Fighters fell on their own | The pelvis tilt motor is capped at 30 N·m, which cannot hold a 40 kg rig past about 10°. A scripted minute of approaching, circling, running and jumping without strikes produced 12 falls. A 30 N·s nudge toppled a standing fighter. |
| Hits did not knock anyone down | Damage came only from reduced-mass contact energy, so a landed punch was worth 0–8 of 100 points depending on solver timing. Knockback came only from contact, about 6 N·s from a fist into a 40 kg body. |
| Headbutts were weak | Neck and chest pitch moved the head about 10 cm, so a headbutt only landed chest to chest. It used the same small energy-based damage as a punch. |
| Grabs and throws felt poor | A held reach stayed at chest height, so a second hand caught only when both fighters toppled together, and a knocked-out fighter lying on the floor could not be picked up at all. Letting go of a lifted body kept only arm momentum, about 0.6 m of travel. |

## Decisions

**Upright assist (poise).** Conscious fighters get a world-referenced tilt torque on the pelvis (110 N·m cap) and chest (70 N·m). It engages past 14° and is full at 26°, so gait sway, ledge catches and mantles keep their old dynamics. It needs foot support on a floor that is not dropping away, or an intentional jump (half strength for up to 60 ticks). Ledge drops, collapsing walkways, carried fighters and anything past 66° get none, so real falls complete. Knocked-out, recovering and hanging fighters get none. Yaw is never assisted. While lifting with an attached hand the caps rise 2.5x. This is the same family of assist active-ragdoll brawlers use; Human: Fall Flat's support force and TABS's grounded upright forces are described in the research. It departs from §12.2's 30 N·m standing cap on purpose and remains bounded.

**Targeted punches.** When target selection finds an opponent within arm length plus 15 cm, the punch cocks at shoulder height and extends straight. During the 7 strike ticks a capped velocity drive (8 m/s, 5 N·s per tick) carries the fist toward the opponent's head, falls back to the sternum on the centerline when the head is closer than 0.6 m, and to the selected surface beyond 0.8 m. The equal and opposite impulse goes into the planted feet, so a punch adds no net momentum. Aim ranks head, then trunk, above limbs. Untargeted punches keep the original swing and get no drive.

**Damage.** Each move has a base value: punch 21, headbutt 32. Region multiplies it (head 1.4, chest 1.0, pelvis 0.8, limbs 0.5–0.6), as does angle against the defender's facing (side 1.2, behind 1.5). Closing speed against a per-move reference (fist 3.0 m/s, head 2.6 m/s) scales it within 0.6–1.3. A single hit is capped at 90. Energy is still reported for audio and replays.

**Hit reactions.** Every accepted hit adds knockback along the attacker's heading: punch 26 N·s, headbutt 52 N·s, times the hit's angle and speed multiplier. 10% of it points upward and 45% is concentrated on head and chest so the trunk rocks back. For 24 ticks the defender's upright assist drops 50% (punch) or 85% (headbutt). A punch whose button is still held is a grab attempt and gets no knockback. For 180 ticks after a hit, or after a headbutt's own lunge, a tipped body latches full assist until it is within about 6° of vertical, and the thighs and shins get up to 40 N·m each. That stops a struck fighter from freezing at an angle on its heels, which browser play exposed.

**Knockdowns.** 40 or more damage in one tick knocks a fighter down whatever its health. This is the rule Gang Beasts' developers describe, and it is what makes a clean headbutt, a hit from behind or a head punch from behind a one-hit knockdown. Lighter hits accumulate against 100 health with the existing 2 s regeneration delay. Knockdown time is 3 s the first time and 1 s longer for each later one, capped at 9 s. A 2 s first knockdown was tried and dropped: gameplay footage shows downed fighters lying long enough to be dragged to an edge and thrown, and at 2 s a fighter woke during the lift. Fighters wake at full health, as in Gang Beasts, so the growing downtime carries the escalation. Button mashing still does not shorten it.

**Headbutt lunge.** For the first 4 strike ticks the head, chest and pelvis seek 1.2 m/s forward, capped at 6 N·s per tick and braced through the planted feet. Airborne headbutts get no lunge. A whiff over-commits the trunk, which is the risk.

**Grabbing and stooping.** A held, unattached reaching hand is pulled toward the nearest opponent surface within 0.3 m, at up to 3.5 m/s and 2.5 N·s per tick, bracing through the feet so the trunk leans in. When the nearest opponent's pelvis is 25 cm below the reacher's, within 0.9 m in front, the fighter stoops. The arms point down, the waist bends 0.45 rad, the chest's upright assist yields to the bend and the assist range grows to 0.5 m.

**Throws.** Letting go of the last hold while lifting a body at least 30 cm above the lifter's hips adds a 3 m/s forward and 1.5 m/s upward velocity change. It applies once per throw, not per hand, and the thrown fighter tumbles for 45 ticks with no upright assist. A plain release keeps only existing momentum, as before. §13.8 described release assistance as small and optional; this is a deliberate, bounded increase so a throw can clear an edge.

## Verification

| Behavior | Evidence |
| --- | --- |
| No unprovoked falls | A minute of scripted approaching, bumping, circling, running and jumping without strikes: 0 falls, against 12 before. A 120 N·s body check still topples a fighter, and a knocked-out fighter falls limp. `poise_tests.rs` |
| Punches land | Taps at 0.5, 0.55, 0.6 and 0.65 m: at least 6 of 8 land on head or trunk, against 0 before. An untargeted punch keeps its swing and gets no drive. `punch_drive_tests.rs` |
| Headbutts outrank punches | A landed headbutt outdamages the best landed punch. A headbutt lands at 0.55 and 0.65 m and whiffs at 0.85 m. A headbutt to the back knocks down in one hit. `punch_drive_tests.rs`, `knockdown_tests.rs` |
| Bounce back | A punch drives the defender back at least 5 cm further than contact alone, without flooring them, and they finish upright. A headbutt drives them further. After a headbutt exchange that floors nobody, both fighters finish standing straight. `reaction_tests.rs`, `knockdown_tests.rs` |
| Escalating knockdowns | Alternating punches in a scripted chase knock a fighter down. They fall limp, stand again, and the second knockdown lasts longer than the first. Unit tests check 2 s, +1 s, capped at 8 s, and the 40-point single-hit rule. `knockdown_tests.rs`, `combat/vitals.rs` |
| Pick up and throw | Walking up to a knocked-out fighter, both hands catch it and lift it above the lifter's hips without the lifter toppling. A lifted release throws it more than 2 m; a plain release moves it under 1.2 m. `throw_tests.rs` |
| Browser, local sparring (WASM) | Punches landed and rocked Blue back, and Blue righted. Five punches with small steps took Blue from 100 to a knockdown: 64, 51, 34, 6, then knocked out. The page's tick counter recorded the knockdown at tick 143, recovery at 268 and active play at 295, which is the 2 s first knockdown plus the 30-tick wake ramp. |
| Browser, private room | Two Chromium profiles created and joined a two-player room on a local server, readied and started a match. Both fighters stood on their spawns with no unprovoked falls. |

Several older fixtures encoded the old behavior and were updated with the reason in each commit. The landing-sound test expected a sprinting fighter to trip on the deck; it now asserts the sprint stays upright and the ring-out is silent. The walkway catch sweep drops its latest stop, about 4 cm further back, which no longer tips toward the lip. The same-tick ring-out fixture moves Coral's start from tick 221 to 211. The room hit fixture now walks Coral to punching range instead of scoring on a passing forearm. Two health fixtures set remaining health directly, because a 99-point setup hit is now a knockdown of its own. The two-hand grip fixture accepts both hands on the same torso.

The workspace passed 352 Rust tests, formatting and Clippy. The web suite passed 127 unit tests and the type check. The WASM build succeeded. Human playtesting of timing and feel, kicks and dropkicks, and the full latency matrix remain open.
