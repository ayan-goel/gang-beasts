import { WebGLRenderer } from 'three';

export class GraphicsUnavailable extends Error {
  constructor(cause: unknown) {
    super('WebGL 2 could not start. Check that hardware acceleration is enabled or try a browser with WebGL 2 support.', {cause});
  }
}

export function createSceneRenderer(antialias=true) {
  try { return new WebGLRenderer({antialias}); }
  catch (cause) { throw new GraphicsUnavailable(cause); }
}
