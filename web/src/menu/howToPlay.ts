const guideTab = document.querySelector<HTMLButtonElement>('#guide-open')!;
const guide = document.querySelector<HTMLDialogElement>('#fight-guide')!;

guideTab.hidden = false;
guideTab.addEventListener('click', () => guide.showModal());
guide.addEventListener('close', () => guideTab.focus({preventScroll:true}));

const sparks=document.createElement('div');
sparks.className='sparks';
sparks.setAttribute('aria-hidden','true');
for (let i=0;i<32;i++) {
  const mote = document.createElement('i');
  const size=2+(i*13)%7;
  mote.style.cssText='left:'+((i*37)%100)+'%;top:'+((i*17)%112)+'%;width:'+size+'px;height:'+size+'px;--delay:-'+(i*.37)+'s;--duration:'+(5+(i%7)*.61)+'s';
  sparks.append(mote);
}
document.querySelector('.poster')?.append(sparks);
