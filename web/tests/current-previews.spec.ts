import {expect,test} from '@playwright/test';

test('lobby previews follow the venue, outfit and tint without loading a match',async({page})=>{
  const modules:string[]=[];
  // Vite serves ?import&url as a tiny JavaScript module specifying the
  // asset URL. Only binary responses mean the preview loaded the actual rig.
  page.on('response',r=>{
    if(/\.(wasm|glb)$/.test(new URL(r.url()).pathname) && !r.headers()['content-type']?.includes('javascript')) {
      modules.push(r.url());
    }
  });
  await page.goto('/rooms/?game=jelly');
  const portrait=page.getByRole('img',{name:'Coral Heartbreaker'});
  await expect(portrait).toBeVisible();
  const gallery=page.getByRole('region',{name:'Arena previews'});
  const stage=page.getByLabel('Arena selection');
  await stage.selectOption({label:'Drum Machine'});
  await expect(gallery.getByRole('figure')).toHaveText('Drum Machine');
  await page.getByLabel('Fighter color').selectOption({label:'Lilac'});
  await page.getByRole('combobox',{name:'Outfit',exact:true}).selectOption({label:'Cherub'});
  const chosen=page.getByRole('img',{name:'Lilac Cherub'});
  await expect(chosen).toHaveCSS('background-position','60% 100%');
  const dimensions=await chosen.evaluate(async el=>{
    const image=new Image();
    image.src=getComputedStyle(el).backgroundImage.slice(5,-2);
    await image.decode();
    return [image.naturalWidth,image.naturalHeight];
  });
  expect(dimensions).toEqual([960,800]);
  await stage.selectOption({label:'Orbital Dock'});
  await expect(gallery.getByRole('figure')).toHaveText('Orbital Dock');
  await expect.poll(()=>gallery.locator('img').evaluate(img=>(img as HTMLImageElement).naturalWidth)).toBe(1280);
  await stage.selectOption('classic');
  await expect(chosen).toHaveCount(0);
  expect(modules).toEqual([]);
});

test('all public pages share the current cover and fighter icon',async({request})=>{
  for(const route of ['/','/melee/','/rooms/?code=ABCDEF','/play/']){
    const html=await (await request.get(route)).text();
    expect(html).toContain('rel="icon" href="/fighter.png"');
    for(const key of ['property="og:image"','name="twitter:image"']){
      expect(html).toContain(key+' content="https://gangbbeasts.vercel.app/jelly-melee.jpg"');
    }
  }
  for(const [url,type] of [['/fighter.png','image/png'],['/jelly-melee.jpg','image/jpeg']] as const){
    const response=await request.get(url);
    expect(response.headers()['content-type']).toContain(type);
    expect((await response.body()).length).toBeGreaterThan(1000);
  }
});
