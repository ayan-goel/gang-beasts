import {venues,stageInfo,thumbnail,palette} from '../src/rendering/relay/TourStage';
import {chooseGraphics,graphicsPreference} from '../src/rendering/graphicsPreference';
import {colors} from '../src/lobby/api';
import {saveVolume} from '../src/audio/volumeSettings';

export function configure(scene,levels,applySound) {
  const picker=document.querySelector('#venues');
  const panel=document.querySelector('#options');
  const list=document.querySelector('#cards');
  const button=document.querySelector('#stage');
  const goal=document.querySelector('#goal');
  const swatches=[0,1];
  const wins=document.querySelector('#wins');
  let pick=1;
  const detail=document.querySelector('#description');
  function choose(i) {
    pick=i;
    const id=venues[i-1];
    const name=i?stageInfo(id).name:'Shuffle';
    button.textContent=name+' ▾';
    goal.textContent=name+'  ·  First to '+wins.value+' wins';
    list.querySelectorAll('button').forEach((b,j)=>b.setAttribute('aria-pressed',String(i===j)));
    detail.textContent=i?stageInfo(id).hint:'Play all ten venues in a different order each series.';
  }
  for(const [i,id] of ['shuffle',...venues].entries()){
    const card=document.createElement('button');
    card.type='button';
    const name = i?stageInfo(id).name:'Shuffle';
    card.textContent=name;
    card.dataset.stage=id;
    const image=thumbnail(id);
    if(image)card.style.backgroundImage='linear-gradient(transparent 10%,#1d112dca 95%),url("'+image+'")';
    card.onclick=()=>choose(i);
    card.onfocus=()=>detail.textContent=i?stageInfo(id).hint:'A different order each series.';
    card.onmouseenter=card.onfocus;
    list.append(card);
  }
  wins.onchange=()=>choose(pick);
  button.onclick=()=>{choose(pick);picker.showModal();};
  document.querySelector('#settings').onclick=()=>panel.showModal();
  const quality=document.querySelector('#quality');
  quality.value=graphicsPreference();
  quality.onchange=()=>{chooseGraphics(quality.value);scene.setQuality(quality.value);};
  scene.setQuality(quality.value);
  panel.querySelectorAll('input').forEach(input=>{
    input.value=levels[input.name];
    input.oninput=()=>{
      levels[input.name]=Number(input.value);
      saveVolume(levels);
      applySound();
    };
  });
  const teams=[...document.querySelectorAll('.team')];
  const suits=[...document.querySelectorAll('.outfit')];
  function tint(i) {
    let n=swatches[i];
    do {n=(n+1)%palette.length;} while(n===swatches[1-i]);
    swatches[i]=n;
    scene.tint(i,n);
    suits[i].querySelector('small').textContent='0'+(i+1)+'  '+colors[n];
    teams[i].querySelector('strong').firstChild.textContent=colors[n]+' ';
    for (const node of [teams[i],suits[i]]) node.style.setProperty('--paint',palette[n]);
  }
  suits.forEach((s,i)=>{
    s.querySelector('.color').onclick=()=>tint(i);
    s.querySelector('.spin').onclick=()=>scene.spin(i);
  });
  const query=new URLSearchParams(location.search);
  const initial=venues.indexOf(query.get('stage'));
  choose(initial>=0?initial+1:query.get('stage')==='shuffle'?0:1);
  return {
    pick:()=>pick, wins:()=>Number(wins.value), names:()=>swatches.map(i=>colors[i]),
    seed:()=>((crypto.getRandomValues(new Uint32Array(1))[0]&0x7ffffff0)||16)+pick,
    open:()=>picker.open||panel.open,
  };
}
