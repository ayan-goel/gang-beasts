"""Ice Radio, a polar rescue outpost surrounded by calving blue ice."""
from spectacle_common import *

NAVY, IRON, AQUA, SKY, SNOW = '172e50','2b4665','4bd9d7','93d8ff','ebfcff'
PERSIMMON, BUTTER, RED = 'ef5a2b','ffce55','be3540'


def shelf(rng,b):
    x,y,z,g=b.x,b.y,b.z,b.g
    # Each visible ice shelf keeps its authored rectangle at the snow line.
    # Only its submerged facets taper and break into irregular chunks.
    rim=[(x,-z+.16),(x,z-.16),(x-.16,z),(-x+.16,z),(-x,z-.16),(-x,-z+.16),(-x+.16,-z),(x-.16,-z)]
    border=[]
    for j,(a,c) in enumerate(rim):
        u,v=rim[(j+1)%8]
        n=max(1,round(hypot(u-a,v-c)/.58))
        border.extend([(a+(u-a)*k/n,c+(v-c)*k/n) for k in range(n)])
    levels=[]
    for height,min_s,max_s,dy in [(y, .98, 1.,0),(.14,.976,1.,.056),(-.09,.976,1.01,.046),(-y,.94,.99,0)]:
        levels.append([(a*rng.uniform(min_s,max_s),height+rng.uniform(-dy,dy),c*rng.uniform(min_s,max_s)) for a,c in border])
    skirt(g,levels,[[SNOW,'c8eaf3','d7eefa','c3fff9'],['82cbe7','87e8ec','79c4f6','b2dff8'],
                     ['458ac7','62a7e9','4989be','5fa4ba']])
    # A flat, rounded snow crust joins the jagged side profile cleanly.
    box(g,(0,.23,0),(2*x,.135,2*z),'b3e4f5',.064)
    box(g,(0,.27,0),(2*x-.13,.056,2*z-.13),'bceafb',.023)
    low=[(a*rng.uniform(.48,.93),-.78-rng.uniform(0,.94),c*rng.uniform(.5,.87)) for a,c in border]
    skirt(b.rig,[levels[-1],low],[['327fbd','358aca','427aae']])
    for edge in range(4):
        side=1 if edge%2 else -1
        for i in range(int(2*(x if edge<2 else z))):
            t=rng.uniform(-.86,.86)
            px,pz=(t*x,side*(z-.13)) if edge<2 else (side*(x-.13),t*z)
            oval(g,(px,y-.01,pz),(.156,.038,.138),SNOW,n=8)
            if rng.random()<.65:
                p=Vector((px,y+.01,pz))
                for k in range(rng.randint(2,4)):
                    q = p + Vector(((rng.random()-.5)*.38,0,-side*.29) if edge<2 else (-side*.29,0,(rng.random()-.5)*.37))
                    line(g,p,q,.052-k*.009,'76bee7')
                    line(g,p+Vector((.027,.004,.014)),q+Vector((.027,.004,.014)),.024,SNOW)
                    p=q
    for i in range(int(x*z*5)):
        px,pz=rng.uniform(.16-x,x-.16),rng.uniform(.16-z,z-.16)
        w=rng.uniform(.053,.278)
        box(g,(px,y+.004,pz),(w,.004,.024),rng.choice(['dcf5ff','8ccae9','a5d7ee']),0,.46)
    if b.art=='floe':
        for i in range(5):
            a=(i-2)*.416
            oval(g,(a,y+.007,.24*sin(i*3)),(.105,.006,.168),'8cc9e1',.42,'Y',8)
        return
    for i in range(6):
        a=i*pi/3
        u=Vector((cos(a),0,sin(a)))
        v=Vector((sin(a),0,-cos(a)))
        o=up*(y+.014)
        line(g,o,o+u*1.96,.135,'4297ba')
        for s in SIDES:
            line(g,o+u*1.24,o+u*1.71+v*s*.486,.122,'4297ba')
        ring(g,o,2.21,.049,'5894c0',a+.06,pi/3-.12,12)
    layered_disk(g,0,y+.017,0,[(.566,'4186ad'),(.506,SNOW),(.36,PERSIMMON)])
    star(g,(0,y+.034,0),.278,BUTTER,4,.42,floor=True)
    text(g,(0,y+.015,3.02),'P O L A R    4',2.58,'3b739c',floor=True)


def beacon(b):
    g=b.g
    for base,top,r,c in [(-1.30,-1.05,.311,IRON),(-1.05,-.78,.267,BUTTER),(-.78,.55,.176,PERSIMMON),
                         (.55,.63,.312,NAVY),(.63,1.12,.208,'ffb632'),(1.12,1.23,.283,RED)]:
        drum(g,(0,(base+top)*.5,0),r,top-base,c,16)
    for i in range(3):
        drum(g,(0,-.56+i*.396,0),.184,.116,SNOW)
    for i in range(6):
        a=i*tau/6
        rod(g,(.25*cos(a),.61,.25*sin(a)),(.25*cos(a),1.13,.25*sin(a)),.024,IRON,6)
    drum(b.glow,(0,.89,0),.216,.416,'fff2a1')
    drum(g,(0,1.262,0),.269,.08,RED,16,.42)


def iceberg(rng,x,z,r,h):
    n=rng.randint(7,11)
    shape=[(cos(i*tau/n)*rng.uniform(.84,1.12),sin(i*tau/n)*rng.uniform(.86,1.14)) for i in range(n)]
    levels=[]
    for y,k,shift,jitter in [(h,.32,-.14,.065),(h*.78,.55,-.10,.125),(h*.18,.92,0,.12),(-2.,1.1,0,.04)]:
        levels.append([(x+r*(u*k+shift),y+rng.uniform(-jitter,jitter)*h,z+v*k*r) for u,v in shape])
    skirt(SET,levels,[[SNOW,'ccf5ff','d3f8fc'],['5fa1d9','81cfec','76bed7','5194b9'],['31578e','4487b1','3e6fa5']])
    for k in range(4):
        a=k*tau/4
        oval(SET,(x+cos(a)*r*.8,-.58,z+sin(a)*r*.8),(r*.36,r*.06,r*.29),'a9eaff',n=8)


def base():
    x,z=-9.3,-16.6
    drum(SET,(x,-1.8,z),6.05,3.87,'454e7b',17,.83)
    drum(SET,(x,.126,z),5.1,.311,SNOW,17)
    for xx,zz in [(-10.51,-15.61),(-7.45,-15.28),(-11.05,-18)]:
        box(SET,(xx,1.37,zz),(2.71,2.19,2.14),PERSIMMON,.09)
        box(SET,(xx,2.51,zz),(2.96,.235,2.31),NAVY,.047)
        box(SET,(xx,2.66,zz),(2.89,.219,2.27),SNOW,.079)
        for side in SIDES:
            box(SET,(xx+side*.57,1.52,zz+1.08),(.86,.8,.092),NAVY,.038)
            box(LAMP,(xx+side*.57,1.52,zz+1.13),(.727,.65,.039),'ffba5b',.014)
            box(SET,(xx+side*.57,1.52,zz+1.17),(.042,.71,.042),IRON,0)
        for i in range(4):
            box(SET,(xx+1.36,1.73,zz-.831+i*.544),(.052,.59,.36),NAVY,.023)
    box(SET,(-9,2.48,-14.05),(4.66,.864,.146),NAVY,.07)
    text(LAMP,(-9,2.49,-13.93),'ICE RADIO',4.02,'ffc473',slant=.10)
    for dx in SIDES:
        for dz in SIDES:
            rod(SET,(x+dx*.76,2.75,z+dz*.76),(x+dx*.36,4.07,z+dz*.36),.066,NAVY,8)
            rod(SET,(x+dx*.81,2.75,z+dz*.83),(x-dx*.34,4.07,z+dz*.34),.049,RED,7)
    drum(SET,(x,4.04,z),.612,.183,IRON,16)
    # The dish and receiver rotate as one around the tower bearing.
    rod('Relay',(0,0,0),(0,.86,0),.174,NAVY)
    rod('Relay',(0,.76,-.39),(0,1.22,.39),.39,SNOW,30,3.75)
    rod('Relay',(0,1.21,.36),(0,1.25,.434),1.51,SKY,30)
    for i in range(3):
        a=i*tau/3
        rod('Relay',(1.42*cos(a),1.2+1.21*sin(a),.38-.71*sin(a)),(0,2.02,1.6),.055,IRON)
    oval('Relay',(0,2.02,1.6),(.18,.17,.23),PERSIMMON)
    for i in range(5):
        p=-12+i*1.45
        rod(SET,(p,-.2,-12.95),(p,1.27,-12.95),.054,RED)
        oval(LAMP,(p,1.29,-12.95),(.113,.123,.113),'ffcb7a',n=6)
    for y in [.83,1.16]:
        rod(SET,(-12,y,-12.95),(-6.21,y,-12.95),.035,IRON,6)


def penguin():
    g='Penguin'
    oval(g,(0,.44,0),(.305,.482,.30),NAVY,n=12)
    oval(g,(0,.35,.111),(.259,.337,.242),SNOW,n=12)
    oval(g,(0,.77,0),(.296,.283,.267),NAVY,n=12)
    for side in SIDES:
        oval(g,(side*.112,.771,.206),(.097,.099,.062),SNOW)
        oval(g,(side*.105,.771,.26),(.034,.045,.021),NAVY)
        oval(g,(side*.313,.46,0),(.083,.298,.142),NAVY,side*.414)
        oval(g,(side*.138,.049,.102),(.126,.064,.2),BUTTER)
    rod(g,(0,.673,.231),(0,.65,.42),.083,BUTTER,8,.06)
    drum(g,(0,.945,0),.278,.086,RED)
    oval(g,(0,.988,0),(.251,.15,.239),PERSIMMON)
    oval(g,(0,1.157,0),(.085,.087,.085),SNOW,n=8)


def build():
    scene=Stage('ice-radio','Watch the pale cracks. Outer floes drift apart before sinking.',
                ['253d76','638dcc','ffd3bc','a9e3ff','71bbc8'],[-8,9,4])
    rng=scene.rng
    for b in scene.body.values():
        if b.art=='beacon':
            beacon(b)
        else:
            shelf(rng,b)
    # Floe 5 overlaps the main shelf at spawn. Inset its snow level by
    # 4 cm so the two coplanar caps cannot fight while it drifts away.
    points = batches['Body5'][0]
    points[:] = [(x,y,z-.04) for x,y,z in points]
    base()
    scene.actor('Relay',[-9.3,4.14,-16.6],spin=[0,.39,0])
    for j in range(35):
        a=j*tau/35
        r=rng.uniform(28,50)
        iceberg(rng,r*sin(a),-r*cos(a),rng.uniform(2.2,6.1),rng.uniform(1.2,11))
    for i in range(24):
        a=i*tau/24
        if i in [21,22,23]: continue
        r=rng.uniform(15,23)
        iceberg(rng,r*sin(a),-r*cos(a),rng.uniform(1.,2.7),rng.uniform(.36,2.45))

    penguin()
    drum('Drifter',(0,-.155,0),1.43,.31,'7ed4e1',10)
    drum('Drifter',(0,-.016,0),1.42,.151,SNOW,10)
    for i,(x,z) in enumerate([(-2.2,-11.2),(-13.6,1),(11,-9),(4.4,-13.62),(8,12),(-16,8)]):
        motion=dict(drift=[.36,.102,-.47],period=4.45+i)
        scene.actor('Drifter',[x,-.47,z],**motion)
        for step in range(1+i%3):
            scene.actor('Penguin',[x+(step-1)*.69,-.411,z+.16*(-1)**step],**motion)
    # Low-poly ribbons undulate at different rates behind the outpost.
    for layer,color in enumerate(['2bcfc7','82f2d7','afabff']):
        points=[]
        for i in range(76):
            x=(i-38)*.95
            y=.53*layer+.94*sin(.25*x)+.31*cos(.53*x)
            z=2.4*cos(.235*x)-layer*.08
            points.extend([(x,y,z),(x,y+.22+layer*.09,z)])
        add('Borealis',points,[(i,i+2,i+3,i+1) for i in range(0,150,2)],color)
    scene.actor('Borealis',[0,5.4,-29],drift=[3,.48,0],period=19,glow=True)
    for i in range(74):
        x,y,z=rng.uniform(-12,12),rng.uniform(-8,8),rng.uniform(-13,13)
        oval('Snow',(x,y,z),(.022,.032,.022),SNOW,n=6)
    for i in range(2):
        scene.actor('Snow',[0,4-i*6,0],drift=[-2,-15,1.8],period=10+i*3,loop=True,glow=True)
    return scene
