import { NodeIO } from '@gltf-transform/core';
import { EXTMeshoptCompression } from '@gltf-transform/extensions';
import { MeshoptEncoder } from 'meshoptimizer';

await MeshoptEncoder.ready;
const io = new NodeIO().registerExtensions([EXTMeshoptCompression])
  .registerDependencies({'meshopt.encoder': MeshoptEncoder});
for (const name of ['sprout', 'sprout-light']) {
  const doc = await io.read(`.cache/${name}.glb`);
  // Keep positions in metres. CLI position quantization bakes a compensating
  // transform into inverse bind matrices that the simulation replaces at runtime.
  doc.createExtension(EXTMeshoptCompression).setRequired(true)
    .setEncoderOptions({method: EXTMeshoptCompression.EncoderMethod.QUANTIZE});
  await io.write(`../../assets/fighters/${name}.glb`, doc);
}
