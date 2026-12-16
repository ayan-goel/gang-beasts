# Clay fighters and contact

The same fifteen body slots now drive longer arms and rounded mittens. Shoulder to wrist is 0.56 m, with the centre of the palm another 7 cm below the wrist. Hats, hair and wings are visual attachments. The solver uses the same colliders for all 29 outfits.

| Previous selector | Current selector |
| --- | --- |
| ![Before](before.png) | ![Heartbreaker and Heart knit](after.png) |
| ![Love notes and Cherub](notes.png) | ![Violet and Cherub](violet.png) |

## Keyboard and private rooms

* **Q** drives a short, planted headbutt. Tap then hold again during wind-up to charge it. Jump first for a forward dive. The second player on one keyboard uses **M**.
* Tap **J** or **K** to punch. Hold to reach. A hand held through strike recovery stays available for grabbing.
* Face the nearest part of a fallen rival. Hold both hands and press **E** to lift. Keeping lift held during the initial reach works too. Move and let go to throw.
* Grab a ledge and hold **Space** to pull up. On a taller surface, alternate hands while holding jump. The hands must find real contacts. Releasing a hand too early can drop you.

Check [the footage and replay measurements](../../research/contact-review.md) for the timing comparisons. The browser exercises the diagonal approach, both the hit and the miss, lifting and release. The hosted input test uses packed controls. The floor tests cover 16 combinations of approach, pose and button order.

## Art

Run the [Blender build](../art/README.md) to rebuild both body meshes, the Cycles normal maps and the wardrobe. The five new sets are in `tools/blender/fighter/valentines.py`. Fabric coordinates are evaluated in the bind pose in `web/src/rendering/relay/knit.ts`. Only character select applies the greeting poses. Captures come from the running game and exclude the source photograph.

## A continuous keyboard exchange

A single tap of Q connects. Coral then walks up with both hands held, crouches to grip Blue's foot and pelvis, and lifts. The opponent's hip rose from 0.19 to 1.06 m in 38 simulation ticks. The browser regression continues through release.

![Headbutt, floor grab and lift in one round](pickup.png)
