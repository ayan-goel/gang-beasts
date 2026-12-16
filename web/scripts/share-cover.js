import art from '../src/menu/sunset-relay.webp?url';
import font from '../src/brand/bricolage-latin.woff2?url';

// Render the actual menu illustration and display face to a standalone image.
// Link unfurlers cannot rely on the page's scripts, styles, or relative URLs.
export async function shareCover(){
  const canvas=document.createElement('canvas');
  canvas.width=1200;
  canvas.height=630;
  const ctx=canvas.getContext('2d');
  const image=new Image();
  image.src=art;
  const face=new FontFace('Bricolage','url('+font+')',{weight:'800'});
  await Promise.all([face.load(),image.decode()]);
  document.fonts.add(face);
  ctx.drawImage(image,299,0,945,630);
  const paper=new Path2D('M0 0 L450 0 L355 630 L0 630 Z');
  ctx.fillStyle='#fff0c8';
  ctx.strokeStyle='#351d37';
  ctx.lineWidth=10;
  ctx.fill(paper);
  ctx.stroke(paper);
  ctx.translate(35,276);
  ctx.rotate(-Math.PI/26);
  ctx.font='800 143px Bricolage';
  ctx.letterSpacing='-9px';
  ctx.lineJoin='round';
  ctx.lineWidth=15;
  for(const [word,x,y,width,color] of [['jelly',28,0,300,'#ff9e8d'],['melee',-10,112,331,'#ffda64']]){
    ctx.strokeText(word,x+4,y+8,width);
    ctx.strokeText(word,x,y,width);
    ctx.fillStyle=color;
    ctx.fillText(word,x,y,width);
  }
  return canvas.toDataURL('image/jpeg',.92).split(',')[1];
}
