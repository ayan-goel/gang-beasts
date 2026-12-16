# Jelly Melee

Choose **Local melee** for two players on a keyboard. **Host a room** opens the same ten-stage game for two to eight people. The host can choose a fixed arena or shuffle and set a target of 3, 5 or 7 wins. The last fighter left scores. If the last two fighters go out within half a second, the round is a draw and nobody scores. The 22-stage classic series remains an option for existing room clients.

![Ten stage overviews captured in the browser](stages.png)

| Venue | Watch for |
| --- | --- |
| [Sunset Relay](arena/skyline.png) | The walkways shear off and the crosswind builds. |
| [Cloud Courier](arena/cloud-courier.png) | The plane banks and the wings shudder out of phase. |
| [Ice Radio](arena/ice-radio.png) | The outer ice drifts away and sinks. Stay close to the beacon. |
| [Orchid Central](arena/metro-splice.png) | Two trains enter the central trench from opposite ends. |
| [Ember Works](arena/kiln-line.png) | Trapdoors swing open before a kiln cart sweeps the firing floor. |
| [Orbital Dock](arena/orbital-dock.png) | The docking collar spins and both shuttle berths retract. |
| [Pelican Pier](arena/crane-yard.png) | Container loads swing over the deck and an outer landing tips. |
| [Carnival Wheel](arena/carnival-wheel.png) | The gondolas rock as the boarding pier sinks. |
| [Tamarack Run](arena/rolling-stock.png) | The end coaches uncouple and a low signal bar sweeps through. |
| [Drum Machine](arena/drum-machine.png) | Pads start bouncing, the record spins and the cymbals tilt. |

Moving parts flash before their scheduled change. Check the round callout for the next hazard. Hold jump in the water to swim and reach for the lip before tiring. In a room, close the pause overlay to resume input. The other players keep moving while the overlay is open.

The last five outfits use the supplied character reference. See the [new poses and controller changes](../contact/README.md) and [frame review](../../research/contact-review.md).

![The 29 costumes in the browser selector](wardrobe.png)

## Local controls

| Action | Player one | Player two |
| --- | --- | --- |
| Choose outfit | A / D | Left / right |
| Move | WASD | Arrow keys |
| Run | Left Shift | Right Shift |
| Jump or pull up | Space | Enter |
| Punch or hold to grab | J / K | Comma / period |
| Lift | E | Slash |
| Kick | F | N |
| Headbutt | Q | M |

Z and X orbit the camera. Escape opens the menu. Face a downed opponent and hold both hands to stoop. Hold lift to wind up, then release lift or both hands to throw. Run toward the edge for more distance. For a tall wall, hold jump and alternate hands, setting the higher grip before releasing the other. Jump before kicking to dropkick. See [mechanics research](../../research/gang-beasts-mechanics.md) and [the frame review](../../research/footage-timings.md) for the source observations.

## Rebuild and test

Use the [Sunset Relay setup](../art/README.md). From the repository root, build the other stages into a separate cache, then compress the Blender scenes. Rebuild the web modules after any Rust changes.

```sh
blender -b -t 2 --python-exit-code 1 -P tools/blender/tour/industrial.py -- tools/blender/.cache/industrial
node tools/blender/tour/industrial.mjs tools/blender/.cache/industrial
blender -b -t 2 --python-exit-code 1 -P tools/blender/tour/spectacle.py -- tools/blender/.cache/spectacle
node tools/blender/tour/spectacle.mjs tools/blender/.cache/spectacle
node tools/blender/tour/spectacle_check.mjs
npm --prefix web run wasm
npm --prefix web run test:e2e -- jelly-tour.spec.ts rooftop-melee.spec.ts
```

The server picks the seed and delivers it in the upper 32 bits of the series epoch. The low four seed bits identify a fixed stage, with zero for a shuffle. The same Rust lookup decodes it on reconnect, in the spectator client and for keyboard matches. The room assignment version separates Jelly from the old tour. It packs an outfit index and a tint into one validated byte. All positions still come from the server.

Sky illustrations, ambient tracks and music are original generated assets. The geometry, moving props and wardrobe are scripted Blender models. Screenshots depict real gameplay with browser rendering and include no reference footage.
