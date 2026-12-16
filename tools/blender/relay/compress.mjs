import {NodeIO} from '@gltf-transform/core';
import {ALL_EXTENSIONS} from '@gltf-transform/extensions';
import {meshopt, weld} from '@gltf-transform/functions';
import {MeshoptEncoder} from 'meshoptimizer';

await MeshoptEncoder.ready;
const io = new NodeIO().registerExtensions(ALL_EXTENSIONS)
  .registerDependencies({'meshopt.encoder':MeshoptEncoder});
const doc = await io.read('.cache/relay.glb');
// Avoid depth flicker between the floor paint and metal at wide zooms.
await doc.transform(weld(), meshopt({encoder:MeshoptEncoder, level:'medium', quantizePosition:16}));
await io.write('../../assets/maps/relay/district.glb',doc);
