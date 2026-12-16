# Preview images

Both arena galleries use the same Blender model, current Wardrobe materials and arm poses as the Jelly fighter selector. The arena cards show the two default outfits at the real spawn positions. The room form previews the chosen outfit and tint separately. The title illustration already depicts those outfits. It supplies the illustration for the branded link card. Earlier artwork remains in the documentation archive only.

## Regeneration

Run the [fighter bake](../art/README.md) after editing the Blender source. From the repository root, build the current WASM modules with `npm --prefix web run wasm`. Run `npm --prefix web run dev -- --port 5325 --strictPort` and use a separate shell with agent-browser on the path.

```sh
node web/scripts/render-previews.mjs .cache/previews
node web/scripts/install-previews.mjs .cache/previews
npm --prefix web test -- --run PreviewAssets.test.ts
```

Review the images before installing them. The renderer writes to staging so Vite cannot reload a half-finished export. The source and output checksums tie the selected render batch to the current fighter models. The studio and its high-resolution WebGL context are absent from production pages.
