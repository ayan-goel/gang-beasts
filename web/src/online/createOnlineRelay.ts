import type {SkylineContent} from '../lobby/content';
import type {MatchFeed} from './MatchFeed';
import {matchView} from './RemoteScene';
import {RelayScene} from '../rendering/relay/RelayScene';
import {GLTFLoader} from 'three/addons/loaders/GLTFLoader.js';
import {MeshoptDecoder} from 'three/addons/libs/meshopt_decoder.module.js';
import {graphicsPreference,subscribeGraphics} from '../rendering/graphicsPreference';
import light from '../../../assets/fighters/sprout-light.glb?url';
import detailed from '../../../assets/fighters/sprout.glb?url';

export async function createOnlineRelay(container:HTMLElement,content:SkylineContent,feed:MatchFeed) {
  const high=graphicsPreference()==='high';
  const {scene:model}=await new GLTFLoader().setMeshoptDecoder(MeshoptDecoder).loadAsync(high?detailed:light);
  model.userData.detailed=high;
  const players=feed.fighters.map(f=>({color:f.color,outfit:f.outfit??1}));
  const scene=await RelayScene.create(container,content.fighter,model,matchView(feed.latest!,content).arena,players);
  scene.setQuality(graphicsPreference());
  const stop=subscribeGraphics(()=>scene.setQuality(graphicsPreference()));
  const dispose=scene.dispose.bind(scene);
  scene.dispose=()=>{stop();dispose();};
  return scene;
}
