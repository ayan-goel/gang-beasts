import {colors} from './api';
import {looks} from '../rendering/relay/Wardrobe';

const sheets=import.meta.glob<string>('./outfits/*.webp',{eager:true,import:'default'});

export function OutfitPortrait({outfit,tint}:{outfit:number;tint:number}) {
  const source=sheets['./outfits/outfits-'+tint+'.webp'];
  // CSS percentage offsets are fractions of the space left after subtracting
  // the viewport. A six-column sheet therefore has five steps between ends.
  const x=(outfit%6)*20;
  const y=Math.floor(outfit/6)*25;
  return <span className="outfit-portrait" role="img" aria-label={colors[tint]+' '+looks[outfit]![1]}
    style={{backgroundImage:'url("'+source+'")',backgroundPosition:x+'% '+y+'%'}}/>;
}
