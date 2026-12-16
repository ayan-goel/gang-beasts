# What the footage shows

I reviewed the **Crane Trailer** (Steam video 257075225) and **Announce Trailer** (256703371) on the [official store page](https://store.steampowered.com/app/285900/). Both are edited. The [store metadata](https://store.steampowered.com/api/appdetails?appids=285900) links the H.264 playlists. I counted decoded frames in the 1280 × 720 streams. Both decode at 60 frames/s even though the master playlists advertise 30. Times start at the first video frame. I scanned whole shots, sampled at 100 ms and checked the short transitions every two decoded frames. Each row describes **one observation**. An event hidden by a cut, camera motion or another fighter has no exact endpoint.

| Shot and clock | Visible motion | Confidence and use |
| --- | --- | --- |
| Crane, 00:00.70–00:01.17 | The striped fighter leaves its shadow around 0.70–0.73, tilts sideways in flight, then meets the near rim around 1.10–1.17. About 0.37–0.47 s clear of the surface. | Medium for airborne motion, low for cause. Other fighters are close and the surface ends. Check that a fighter can rotate in the air and catch an edge. This is a poor sample for free jump height or launch speed. |
| Crane, 00:01.20–00:02.10 | The same fighter tips below the edge, reverses around 1.5 and is upright above the deck by about 2.1. | Low. Contact points are obscured. Check for continuous movement through an edge recovery. No button sequence can be inferred. |
| Crane, 00:24.00–00:25.90 | Green hangs below a second fighter for at least 1.9 s. Its hips swing out and back while its hands remain near the rail. | High for the lower bound, low for the anchor. Test a loaded grip over several swings. The shot reveals no stamina limit. |
| Announce, 00:24.40–00:24.70 | Blue lies on the grating, starts lifting the upper body around 24.50–24.53 and brings the torso over the hips by about 24.67–24.70. Roughly 0.14–0.20 s for that part of the rise. It rocks back again immediately. | Medium for the torso motion. A vertical torso does not establish control, full recovery or an earlier knockout. Track torso and pelvis separately in recovery tests. |
| Announce, 00:29.00–00:30.60 | The striped player lifts red from low down, holds it overhead around 29.7–30.2, then tips. Clear separation appears around 30.32–30.35 and red is down around 30.50–30.55. | Low. This is the football montage and another player is pulling. Use only to check the order of lift, release and fall. It gives no reliable melee throw distance. |

## Still unknown

The clips do not show inputs, a calibrated floor, or a full uncontested knockout. No reliable walking or sprint speed, tap threshold, strike windup, grip failure time, clean jump arc, knockout duration or return of control can be extracted from these shots. For those, use uninterrupted gameplay with a visible surface and record the frame rate, time, number of clean repetitions and any occlusion. Compare measured ranges to local results with the same start and end events. Keep the game's tuning separate from observations. Keep all footage and contact sheets outside the repository.

## Uninterrupted control demonstrations

[BlastUniverse, *Gang Beasts | All Controls | PS4/PS5*](https://www.youtube.com/watch?v=hm4j99LBiHg) gives a clearer look at individual motions than the trailers. The downloaded video is 1280 × 720 at 29.97 fps. Each row uses one demonstration. The overlay identifies the action and platform. It does not show the exact instant of a button press.

| Demonstration | Observed interval | Interpretation |
| --- | --- | --- |
| [Jump](https://www.youtube.com/watch?v=hm4j99LBiHg&t=1s) | At 1.502 s the foot is still near the shadow. At 1.535 s it is clear. The first foot approaches the shadow at 2.102 s and the landing compresses the body by 2.169 s. | About 0.57–0.67 s in flight, medium confidence. The arms open during flight and settle after landing. There is no floor scale to infer metres. |
| [Standing headbutt](https://www.youtube.com/watch?v=hm4j99LBiHg&t=65s) | Backward lean by 65.33 s, deepest forward dip around 65.50–65.58 s, mostly upright at 65.92 s. Sampled every 83 ms. | One unopposed swing, medium confidence. Separate the recoil from the return to neutral. |
| [Climb](https://www.youtube.com/watch?v=hm4j99LBiHg&t=131s) | At 131.67 s the climber is low against the sign. It rises by 132.0 s and reaches the top at about 132.67 s. It slips back before trying again. | Low confidence. The cut and angle hide hand contact. A single reach does not guarantee standing on the lip. |
| [Prop lift](https://www.youtube.com/watch?v=hm4j99LBiHg&t=192s) | A cone begins rising at about 192.36–192.40 s. Its base clears the head at about 192.60–192.68 s. Sampled every 40 ms. | Medium confidence for a light prop. A player is a much heavier, jointed load. Test those independently. |
| [Punch](https://www.youtube.com/watch?v=hm4j99LBiHg&t=238s) | At 238.95 s both hands are low. One arm moves by 239.00 s, reaches forward around 239.10–239.20 s and drops around 239.30 s. A second motion follows immediately. Sampled every 50 ms. | Medium confidence for visible extension, low for recovery. No opponent, so there is no impact or hit-stun measurement. |

### Local observations

In the 60 Hz Skyline WASM build, a jump after 210 steps reached its apex at step 21, 0.59 m above the initial hip height. The hips crossed that height again after 42 steps (0.70 s). The slight difference between a hip-height crossing and the first toe contact makes finer calibration unreliable. A separate carry test put the opponent's hips at 0.96 m after 45 lift steps, up from 0.58 m. Both hands remained attached during the next 40 running steps. After release the opponent traveled about 1.06 m horizontally in 18 steps. This measures one run with a conscious target, not the cone lift shown above.

## Running dropkick

[BlastUniverse, *How To Dropkick*, 00:52.8–00:54.3](https://www.youtube.com/watch?v=FnJw5jgMHQc&t=52s) shows a running attempt with no opponent. I sampled the 29.97 fps clip every 50 ms. The feet separate from the shadow around 53.15–53.25 s. The legs come forward as the trunk tips back around 53.55–53.70 s. The back reaches the floor by 53.80–53.90 s and the torso starts rising again around 54.10–54.25 s. This is one clear miss. It supports checking that the fighter commits to the rotation and lands on its back. It gives no damage, contact or stun threshold.
