import type { Group } from 'three';
import fighterUrl from '../../../../assets/fighters/roof-crew.glb?url';

import lightUrl from '../../../../assets/fighters/roof-crew-light.glb?url';
import { graphicsPreference } from '../graphicsPreference';

const models = new Map<boolean, Group>();

export async function loadFighterModel(signal?: AbortSignal, detailed = graphicsPreference() === 'high') {
  signal?.throwIfAborted();
  const cached = models.get(detailed);
  if (cached) return cached;
  const {GLTFLoader} = await import('three/addons/loaders/GLTFLoader.js');
  const response = await fetch(detailed ? fighterUrl : lightUrl, {signal});
  if (!response.ok) throw new Error('Fighter download failed');
  const data = await response.arrayBuffer();
  signal?.throwIfAborted();
  const result = await new GLTFLoader().parseAsync(data, new URL('.', response.url).href);
  signal?.throwIfAborted();
  result.scene.userData.detailed = detailed;
  models.set(detailed, result.scene);
  return result.scene;
}
