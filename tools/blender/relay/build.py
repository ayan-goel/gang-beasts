"""Sunset Relay, a pirate radio studio above the viaduct."""

from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).parent))
from city import *

bpy.ops.wm.read_factory_settings(use_empty=True)
folder = Path(sys.argv[sys.argv.index('--')+1]).resolve()
folder.mkdir(parents=True,exist_ok=True)
deck='Deck'
mint, paint, rust = '55dfc7','ffe6a6','b54132'


def plant(x,z,y=0):
    drum('Garden',(x,y+.22,z),.29,.44,'b65a44',12,1.2)
    drum('Garden',(x,y+.43,z),.37,.1,'f18157',12)
    drum('Garden',(x,y+.485,z),.328,.02,shade,12)
    for i in range(11):
        a=i*2.399
        r=rng.uniform(.06,.39)
        oval('Garden',(x+cos(a)*r,y+.61+rng.random()*.44,z+sin(a)*r),(.13,.24+rng.random()*.24,.12),
             pick(['009988','1abe8e','75d455','b3df52','37ad77']),-cos(a)*.87,n=8)


def marquee():
    # A neighbouring transmitter building leaves the entire playable rim exposed.
    for x,z in [(-7,-13.5),(8,-14.5),(-17,6)]:
        box('Studio',(x,-9.5,z),(7,18.5,5.4),'874451',.16)
        box('Studio',(x,-.3,z),(7.3,.36,5.7),'342f52',.09)
        for i in range(7):
            for j in range(6):
                box('Studio',(x-2.75+1.1*j,-1.7-2.15*i,z+2.72),(.9,1.3,.08),pick([iron,'37416a','feba71']),.02)
    tower(-9,-.1,-13.4,1.35,7)
    tank(8.3,-14.4,-.15,1.72)
    for x in [-8.3,-6.4,-4.5]:
        rod('Studio',(x,-3,-11.9),(x,3.24,-11.9),.12,iron)
        rod('Studio',(x,2.1,-11.9),(x-1,-.6,-12.7),.055,iron)
    for dx in range(3):
        box('Studio',(-6.4,2.22,-11.89+dx*.09),(6.6-.16*dx,2.13-.15*dx,.21),
            [iron,'ff6348','582348'][dx],.10)
    text('Lights',(-6.4,2.32,-11.58),'KITE  FM',5.43,'fff4bf',slant=.12)
    for i in range(23):
        for y in [1.43,3.01]:
            oval('Lights',(-9.26+i*.26,y,-11.54),(.045,.045,.042),'ffae48',n=6)
    box('Studio',(-5.6,.8,-11.77),(4.55,.59,.18),iron,.064)
    text('Lights',(-5.6,.82,-11.64),'98.6   /   ON AIR',3.93,'ff8a50')
    cables((-10,4.3,-12.6),(6,3.8,-14.2),2.3,True)
    cables((-9,5.1,-12.9),(8,4.1,-13.8),2.65)
    cables((-9,6.3,-13.),(-15,3.4,5),2.05,True)
    cables((7.9,4,-14),(18,3.2,7),2.8,True)
    for x in [-10,-9.65,-9.1,-5.21,-4.76,5.3,6.4,7.9,9.5,10.2]:
        plant(x,-11.5,-.1)
    for x in (13.6,-14.):
        for j in range(3):
            rod('Steam',(x+j*.38,-9,-8),(x+j*.38,1.4+j*.4,-8),.14,'d69960')
            drum('Steam',(x+j*.38,1.48+j*.4,-8),.24,.16,iron)
    for i,(x,z,col,label) in enumerate([(14,-7,'ee604a','O   P   E   N'),(-17,6,'326580','WAVE   CLUB'),(4,17,'a03d52','SODA   POP')]):
        box('Studio',(x,1.6,z),(5,1.45,.25),col,.12)
        text('Lights',(x,1.6,z+.18),label,4.5,cream)
        for s in [-1,1]: box('Studio',(x+s*1.6,-2,z),(.15,7,.15),iron)


def rooftop():
    box(deck,(0,-.57,0),(20,1.10,20),'263751',.11)
    box(deck,(0,-10.1,0),(18.4,18.,18.4),'b75249',.065)
    for side in [-1,1]:
        for i in range(7):
            y=-1.25-2.5*i
            box(deck,(0,y,9.2*side),(18.6,.19,.3),'542d49')
            box(deck,(9.2*side,y,0),(.3,.19,18.6),'542d49')
            for j in range(-5,6):
                pos=j*1.58
                for dim in [0,1]:
                    a=[pos,y-1.15,9.22*side]
                    size=[1.08,1.46,.14]
                    if dim: a.reverse(); size.reverse()
                    box(deck,a,size,pick(['383453','484566','6d4258','ffb869']),0)
        for y,c,h in [(-.12,'df6550',.19),(-.63,iron,.64),(-.97,'eda85a',.075)]:
            box(deck,(0,y,side*9.985),(20,h,.1),c,.025)
            box(deck,(side*9.985,y,0),(.1,h,20),c,.025)
        for i in range(-8,9):
            for swap in [False,True]:
                p=[i,.006,side*9.73]
                size=[.52,.01,.28]
                if swap: p.reverse();size.reverse()
                box('Paint',p,size,paint,0,.38*side)
        for offset in [-6.1,6.1]:
            # Conduit tails follow the facade. Keep them below the ledge.
            for k in range(3):
                x=offset+k*.205
                curve(deck,[(x,-.5,10*side),(x,-.68,10.21*side),(x,-2.2,10.21*side),(x+.28,-2.6,9.58*side),(x+.28,-15,9.58*side)],.08,[iron,brass,'668482'][k])
            for y in [-1,-1.9]: box(deck,(offset+.21,y,10.23*side),(.74,.13,.22),shade)
        for x in [-6,6]:
            for i in range(5):
                box('Paint',(x+.30*i,.007,side*5.6),(.13,.012,.7),brass,0,-.39)
        for a in [-1,1]:
            for i in range(3):
                box('Paint',(side*(8.55+.11*i),.004,a*7),(.055,.006,4.55),'e6a958',0)
        for k in [-8,-4,0,4,8]:
            box('Paint',(k,.004,0),(.018,.006,19.2),'29415d',0)
            box('Paint',(0,.004,k),(19.2,.006,.018),'29415d',0)
        for i in range(9):
            x=-8+i*2
            box('Paint',(x,.006,side*8.85),(1.94,.01,.20),'172e4b',0)
            for j in range(10):
                box('Paint',(x-.85+j*.19,.013,side*8.85),(.04,.008,.2),'87929a',0)
    for i in range(90):
        x,z=rng.uniform(-9,9),rng.uniform(-9,9)
        box('Paint',(x,.006,z),(rng.uniform(.012,.055),.006,rng.uniform(.05,.47)),pick(['44647b','59798b','7f9397']),0,rng.uniform(-.85,.85))
    for i in range(5):
        for j in range(5):
            for dx in [-.09,.09]:
                drum('Paint',(-8+i*4+dx,.011,-8+j*4+.09),.025,.01,'a8a8a0',6)
    # Inlaid cable runs are flush with the plates so they never suggest a
    # collision edge where the physics deck is traversable.
    for side in [-1,1]:
        for j,colour in enumerate([shade,'e88134',iron]):
            z=side*(5.43+j*.1)
            curve('Paint',[(side*4,.017,z),(side*5.3,.017,z),(side*5.85,.017,z-side*.45),
                (side*5.85,.017,side*3.),(side*6.23,.017,side*2.56),(side*9.7,.017,side*2.56)],.029,colour,6)
        for i in range(11):
            box('Paint',(side*4.53,.017,-2.9+i*.59),(.07,.004,.25),paint,0)
    # Shallow rain left in the low seams catches the sky without adding
    # a collision surface. Separate glints keep it legible at a distance.
    for x,z,rx,rz in [(-3.38,-3.63,1.25,.52),(4.74,1.64,.93,.47),(-6.13,3.24,.85,.6),(1.32,6.21,1.36,.53)]:
        outline = [(x,.021,z)]
        faces = []
        for j in range(42):
            a=2*pi*j/42
            r=1+.14*sin(3*a+.22)+.09*cos(6*a)
            outline.append((x+rx*cos(a)*r,.021,z+rz*sin(a)*r))
            faces.append((0,(j+1)%42+1,j+1))
        add('Rain',outline,faces,'78babe')
        for dz,span in [(-.15,.36),(-.23,.18),(.22,.28)]:
            box('Glints',(x+dz*1.6,.024,z+dz),(span*rx,.003,.015),cream,0)
    # Radio-wave emblem and split perimeter marks reserve a quiet fighting area.
    for radius,width,color in [(3.66,.065,paint),(3.52,.027,paint),(3.37,.045,'f2794b')]:
        for i in range(4): ring('Paint',(0,.014,0),radius,width,color,i*pi/2+.08,pi/2-.16,42)
    for i in range(64):
        a=pi*i/32
        box('Paint',(3.83*cos(a),.015,3.83*sin(a)),(.14 if i%4==0 else .055,.005,.035),cream,0,-a)
    for side in [0,pi]:
        for i in range(3):
            ring('Paint',(0,.015,0),.79+i*.43,.164,'e9b86a',side-.90,1.80,26)
    drum('Paint',(0,.018,0),.395,.009,'f37346',36)
    ring('Paint',(0,.019,0),.48,.052,paint)
    text('Paint',(0,.015,2.38),'K I T E    9 8 . 6',2.66,paint,floor=True)
    for x,z in [(-7.4,4.7),(7.2,-4.6)]:
        text('Paint',(x,.017,z),'R F   /   0 8',2.,paint,floor=True)
    for side in [-1,1]:
        for i in range(9):
            p=(side*10.42,-1.65,-9+i*2.15)
            rod('Guard',p,Vector(p)+up*1.25,.048,brass)
        for y in [-.45,-1.0]:
            rod('Guard',(side*10.42,y,-9),(side*10.42,y,8.2),.044,brass)
        for i in range(10):
            plant(side*9.47,-8.6+i*1.85,-1.45)


def props():
    # Origins and dimensions correspond to Skyline's physics boxes. Local meshes
    # are instanced by the renderer at the authoritative body transforms.
    v='Cooler'
    box(v,(0,0,0),(2.48,1.07,1.4),'c8c3b4',.095)
    for y in [-.47,.47]: box(v,(0,y,0),(2.5,.13,1.42),iron,.035)
    for s in [-1,1]:
        box(v,(.23,-.015,.706*s),(1.83,.72,.036),'27304a')
        for i in range(12):
            box(v,(.23,.29-i*.055,.733*s),(1.78,.022,.047),'7b8790',.009)
        box(v,(-.956,0,.718*s),(.44,.67,.042),'e69842')
        for i in range(5):
            box(v,(-.96,.20-i*.10,.753*s),(.28,.041,.015),'71394b',0)
        for x in [-1.13,-.79]: drum(v,(x,-.33,.752*s),.028,.04,cream,8)
        for z in [-.35,.35]:
            rod(v,(s*1.22,-.49,z),(s*1.22,.49,z),.048,'e88845')
    text(v,(-.953,-.184,.751),'K–8',.3,shade,depth=.005)
    # A hand-painted lightning tag over the right-hand louvres.
    curve(v,[(.67,.27,.774),(.48,.065,.774),(.695,.087,.774),(.462,-.245,.774)],.047,coral)
    curve(v,[(.57,.265,.789),(.38,.05,.789),(.59,.065,.789),(.38,-.254,.789)],.033,cream)
    for j in range(8):
        a=pi*j/4
        rod(v,(.855+.068*cos(a),.18+.068*sin(a),.77),(.855+.102*cos(a),.18+.102*sin(a),.77),.011,brass,6)
    rod(v,(.855,.18,.762),(.855,.18,.78),.045,brass,16)
    for x in [-.6,.6]:
        for h,r,col in [(.534,.54,iron),(.555,.491,'a5aeaa'),(.58,.45,shade)]:
            drum(v,(x,h,0),r,.046,col,32)
        drum(v,(x,.62,0),.096,.084,brass)
        for i in range(6):
            a=i*pi/3
            box(v,(x+.23*cos(a),.614,.23*sin(a)),(.35,.03,.127),'657892',.012,-a+.28)
        for i in range(7):
            z=(i-3)*.115
            box(v,(x,.656,z),(.91*(1-(z/.46)**2)**.5,.018,.023),'c2bda8',.004)
    crate='Case'
    box(crate,(0,0,0),(.99,1.08,.99),'dd5f35',.064)
    for s in [-1,1]:
        for y in [-.448,.407]:
            box(crate,(0,y,0),(1.02,.086,1.02),'663345',.019)
        for j in [-1,1]:
            box(crate,(j*.365,0,0),(.104,1.1,1.012),'f4a62d',.021)
            for y in [-.43,.438]:
                box(crate,(j*.44,y,s*.483),(.15,.17,.07),iron)
                rod(crate,(j*.44,y,s*.512),(j*.44,y,s*.532),.027,'d2b298',8)
            box(crate,(j*.365,.25,s*.513),(.153,.18,.055),shade)
            box(crate,(j*.365,.236,s*.55),(.082,.074,.012),cream,0)
        box(crate,(0,-.156,.505*s),(.53,.336,.018),'ffdd88',.006)
        box(crate,(0,.224,.506*s),(.35,.11,.028),shade,.014)
        for i in range(4):
            box(crate,(.506*s,-.24+i*.09,0),(.024,.037,.55),rust,0)
    text(crate,(0,-.155,.52),'FM',.406,shade,depth=.004)
    panel='Bridge'
    box(panel,(0,0,0),(2,.41,8),iron,.065)
    for k in range(20):
        z=-3.8+.4*k
        box(panel,(0,.202,z),(1.94,.046,.365),brass,.022)
        for s in [-1,1]:box(panel,(s*.49,.23,z),(.55,.012,.08),iron,0,-s*.25)
    for s in [-1,1]:
        box(panel,(.93*s,0,0),(.15,.44,8),coral,.05)


rooftop()
marquee()
props()
district()
finish()
bpy.ops.export_scene.gltf(filepath=str(folder/'relay.glb'), export_format='GLB',
                          export_animations=False, export_materials='NONE', export_yup=True,
                          export_vertex_color='ACTIVE')
if '--bake' in sys.argv:
    from bake import bake
    bake(folder)
