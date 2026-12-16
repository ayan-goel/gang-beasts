# Sunset Relay

The local Rooftop melee stage is a radio station at sunset. KITE FM broadcasts above a pair of elevated train tracks. A crane slews above the district, birds cross the skyline and cars move on the road below. Turning the camera with Z or X reveals the neighbourhood. Private rooms and the tour keep their own assets.

| View | Previous build | Sunset Relay |
| --- | --- | --- |
| Title | [Original menu](before-title.png) | [Illustrated menu](after-blob-title.png) |
| Start | [Key guide](before-menu.png) | [Character selection](after-blob-menu.png) |
| Countdown | [Original skyline](before-wide.png) | [District overview](after-wide.png) |
| Play | [Original roof](before-play.png) | [Finished roof and fighters](after-blob-play.png) |

The [first costume pass](before-blob-menu.png) used a narrower waist, gloves, shoes and a detailed face. The [new silhouette](after-blob-menu.png) keeps the crown and belly continuous, with [hats and printed accents](jelly-and-frog.png) over the same soft body. Compare [the earlier poses](before-blob-play.png) to [the new ones](after-blob-play.png).

The [intermediate frame](stage-play.png) shows the first environment pass with the old fighters. The play comparison uses the same two spawns and 84 active physics ticks at 1440 × 810. The camera was lowered to show the landmarks behind the players. The lighting follows the camera distance during countdown so atmospheric haze stays behind the playable roof.

## Rebuilding the art

Use Node 24, Blender 4.2 LTS, Lato Black at `/usr/share/fonts/truetype/lato/Lato-Black.ttf` and KTX-Software 4.4.2. Run these commands from the repository root with Blender and toktx on the path.

```sh
npm --prefix tools/blender ci
tools/blender/relay/build.sh
npm --prefix tools/blender run fighter
npm --prefix web test -- --run src/rendering/relay src/rendering/fighter
```

The district script assembles the rooftop in metres. The export batches static meshes by material and separates the bodies that have live poses. Cycles bakes the procedural enamel, indirect and direct light, and ambient occlusion into three textures. The animation uses a parent node for each moving prop so its meshopt transform stays intact. The renderer combines a real shadow map, depth-based occlusion and focus, highlight bloom, colour grading and filmic tone mapping. The ground is dry around the centre mark. Rain collects in four shallow patches around the edges.

The painted sky and menu illustration are original generated art. The illustration used the character selection render as its visual reference. No gameplay footage or third-party game assets are packaged. Reference timing notes and source links are in [the footage review](../../research/footage-timings.md).
