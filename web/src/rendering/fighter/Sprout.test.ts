import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { Box3, SkinnedMesh, Vector3 } from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { MeshoptDecoder } from 'three/addons/libs/meshopt_decoder.module.js';
import { FighterSkin } from './FighterSkin';
import type { RigDefinition } from '../../game/rigDefinition';

it.each(['sprout', 'sprout-light'])('binds %s to the engine in metres with a working knockout morph', async name => {
  const file = new URL(`../../../../assets/fighters/${name}.glb`, import.meta.url);
  const bytes = new Uint8Array(readFileSync(file));
  const model = (await new GLTFLoader().setMeshoptDecoder(MeshoptDecoder).parseAsync(bytes.buffer, '')).scene;
  model.updateMatrixWorld(true);
  const mesh = model.getObjectByName('Sprout') as SkinnedMesh;
  const rig: RigDefinition = JSON.parse(readFileSync(new URL('../../../../config/character.json', import.meta.url), 'utf8'));
  const states = new Float32Array(15 * 14);
  rig.bodies.forEach((body, i) => {
    const bone = mesh.skeleton.bones[i]!;
    expect(bone.name).toBe(body.part);
    const p = bone.getWorldPosition(new Vector3());
    body.position = p.toArray();
    p.toArray(states, 14 * i);
    states[14 * i + 6] = 1;
  });
  expect(rig.bodies[0]!.position[1]).toBeCloseTo(1.24);
  const fighter = new FighterSkin(model, rig, '#ed4525', 2);
  fighter.update(states);
  fighter.root.updateMatrixWorld(true);
  const { geometry } = fighter.mesh;
  const weights = geometry.getAttribute('skinWeight');
  expect(geometry.getAttribute('uv1').count).toBe(weights.count);
  const bounds = new Box3();
  const open = [];
  let maxError = 0;
  for (let i = 0; i < weights.count; i++) {
    const sum = weights.getX(i) + weights.getY(i) + weights.getZ(i) + weights.getW(i);
    maxError = Math.max(maxError, Math.abs(1 - sum));
    const point = fighter.mesh.getVertexPosition(i, new Vector3());
    bounds.expandByPoint(point);
    open.push(point);
  }
  expect(maxError).toBeLessThan(.001);
  expect(bounds.min.y).toBeCloseTo(.04, 1);
  expect(bounds.max.y).toBeCloseTo(1.55, 1);
  expect(fighter.radii.every(r => r > .01 && r < .6)).toBe(true);
  fighter.setCondition('knocked_out');
  const moved = open.filter((p, i) => p.distanceTo(fighter.mesh.getVertexPosition(i, new Vector3())) > .002);
  expect(moved.length).toBeGreaterThan(40);
  expect(moved.every(p => p.y > 1.16 && p.z < -.1)).toBe(true);
  fighter.dispose();
});
