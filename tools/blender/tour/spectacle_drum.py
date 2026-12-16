"""Drum Machine. A suspended vinyl dance floor inside a neon sound system."""
from spectacle_common import *

INK, BLACK, STEEL, MAGENTA = '302353','191329','594975','f93991'
AQUA, LIME, GOLD, IVORY = '45edff','c2ff58','ffb632','fff2d9'


def record(b):
    x,y,z,g=b.x,b.y,b.z,b.g
    box(g,(0,-.04,0),(2*x,.52,2*z),BLACK,.12)
    box(g,(0,.117,0),(2*x-.02,.187,2*z-.05),STEEL,.07)
    box(g,(0,.192,0),(2*x-.09,.089,2*z-.07),INK,.04)
    for s in SIDES:
        for t in SIDES:
            xx,zz=s*3.04,t*3.047
            drum(g,(xx,.245,zz),.388,.064,BLACK)
            drum(g,(xx,.276,zz),.291,.042,STEEL)
            ring(b.glow,(xx,.304,zz),.288,.042,LIME if s<0 else MAGENTA,pi/4,pi*1.53,20)
            box(g,(xx+s*.097,.316,zz),(.152,.022,.052),IVORY,.01)
        for i in range(12):
            box(b.glow,(-2.662+i*.486,.256,3.583*s),(.37,.021,.103),AQUA if i%3 else MAGENTA,.008)
            box(g,(x*s,-.046,(i-5.5)*.539),(.022,.269,.426),INK,0)
        box(b.glow,(0,-.091,s*z),(6.622,.051,.023),MAGENTA,.01)
    layered_disk(g,0,.244,0,[(3.441,BLACK),(3.339,STEEL),(3.143,BLACK)],64)
    for j in range(54):
        a=j*tau/54
        box(g,(3.27*cos(a),.271,3.27*sin(a)),(.128,.011,.047),IVORY,0,-a)
    # Separated arcs vary the specular appearance of the vinyl. Plain
    # complete grooves alone cannot signal that the record is turning.
    for j in range(14):
        r=1.325+.124*j
        for i in range(2):
            a=pi*i+j*.035
            ring(g,(0,.262,0),r,.023,'73649c',a,.687,10)
            ring(g,(0,.262,0),r,.026,'392d55',a+.698,2.438,32)
    for i in range(3):
        a=i*tau/3+.4
        for j in range(3):
            u=Vector((cos(a),0,sin(a)))
            v=Vector((-sin(a),0,cos(a)))
            pos=up*.278+u*2.08+v*(j-.96)*.248
            for s in SIDES:
                line(g,pos+u*.326*s,pos+v*.184,.082,'e972b0' if j<2 else IVORY)
    layered_disk(g,0,.272,0,[(1.26,MAGENTA),(1.167,'a02968'),(1.081,'f6449e')],56)
    text(g,(0,.3,-.177),'808',1.689,IVORY,floor=True,slant=.139)
    text(g,(0,.3,.425),'S I D E    A',.983,BLACK,floor=True)
    drum(g,(0,.311,.046),.085,.025,INK)
    for s in SIDES:
        # The drum chassis is purely below the playable lip.
        box(b.rig,(s*2.72,-.522,0),(.883,.64,6.77),STEEL,.085)
        box(b.rig,(s*2.72,-.673,0),(.91,.07,6.822),BLACK,.035)
    drum(b.rig,(0,-1.,0),2.1,1.73,BLACK,32)
    for j in range(5):
        drum(b.rig,(0,-.44-j*.276,0),2.142,.114,STEEL,32)
        drum(b.glow,(0,-.531-j*.276,0),2.117,.055,AQUA,32)


def pad(b,number,primary,secondary):
    g,x,y,z=b.g,b.x,b.y,b.z
    box(g,(0,-.015,0),(x*2,.56,z*2),INK,.165)
    box(g,(0,.209,0),(2*x-.133,.164,2*z-.133),secondary,.078)
    box(g,(0,.26,0),(2*x-.32,.083,2*z-.35),primary,.041)
    perimeter(b.glow,x,y+.008,z,.264,.055,primary)
    perimeter(g,x,y+.008,z,.376,.039,secondary)
    for side in SIDES:
        for i in range(7):
            box(g,((i-3)*.48,-.04,z*side),(.331,.248,.024),BLACK,.01)
            box(b.glow,((i-3)*.48,-.04,z*side),(.263,.099,.044),primary,0)
        box(b.glow,(x*side,-.091,0),(.028,.101,2*z-.687),primary,.014)
        line(g,(-1.26,.31,1.66*side),(1.26,.31,1.66*side),.064,secondary)
    ring(g,(0,.308,0),1.341,.099,secondary,0,tau,40)
    text(g,(0,.314,0),'0'+str(number),1.82,secondary,floor=True,slant=.16)
    bolts(g,x-.21,y+.01,z-.21,BLACK,.047)
    drum(b.rig,(0,-.836,0),1.685,1.123,secondary,28,.94)
    for h in [-.363,-1.24,-1.42]:
        drum(b.rig,(0,h,0),1.726,.13,BLACK,28)
    for i in range(16):
        a=i*pi/8
        x0,z0=cos(a)*1.658,sin(a)*1.658
        rod(b.rig,(x0,-1.32,z0),(x0,-.27,z0),.062,IVORY,7)
        rod(b.glow,(x0,-.812,z0),(x0,-.558,z0),.081,primary,8)


def cymbal(b):
    x,y,z,g=b.x,b.y,b.z,b.g
    box(g,(0,0,0),(2*x,.566,2*z),'8d4d32',.104)
    box(g,(0,.176,0),(2*x-.079,.189,2*z-.079),GOLD,.083)
    layered_disk(g,0,.276,0,[(1.061,'6c3740'),(1.018,'e88527'),(.742,'ffcb5c')],40)
    for i in range(6):
        ring(g,(0,.301,0),.399+.091*i,.022,IVORY,0,tau,32)
    drum(g,(0,.301,0),.336,.038,'ce6a30',16)
    drum(g,(0,.323,0),.118,.02,INK,8)
    for s in SIDES:
        box(b.glow,(x*s,-.013,0),(.02,.092,1.84),GOLD,.009)


def speaker(x,y,z,scale=1):
    group=SET
    box(group,(x,y,z),(3.9*scale,7.77*scale,2.35*scale),BLACK,.19)
    box(group,(x,y,z+1.18*scale),(3.7*scale,7.5*scale,.146*scale),STEEL,.07)
    box(group,(x,y,z+1.26*scale),(3.51*scale,7.29*scale,.123*scale),INK,.061)
    for j in [-1,1]:
        yy=y+j*1.754*scale
        for i,(r,color) in enumerate([(1.637,BLACK),(1.518,'8a83b8'),(1.395,BLACK),(1.251,'55365e'),
                                       (1.115,INK),(.668,BLACK),(.515,MAGENTA),(.43,BLACK)]):
            disc(group,x,yy,z+(1.337+i*.025)*scale,r*scale,.063*scale,color,32)
        hoop(LAMP,(x,yy,z+1.446*scale),1.371*scale,.052*scale,AQUA if j>0 else MAGENTA,32)
        for i in range(12):
            a=i*tau/12
            disc(SET,x+cos(a)*1.56*scale,yy+sin(a)*1.56*scale,z+1.398*scale,.046*scale,.063*scale,IVORY,6)
        oval(SET,(x,yy,z+1.56*scale),(.458*scale,.458*scale,.19*scale),'6d5a8d',n=16)


def mirror():
    # The little square glass facets stay grouped. Only their common pivot
    # spins, rather than hundreds of separate browser objects.
    for j in range(12):
        a=-pi/2+(j+.5)*pi/12
        n=max(6,round(24*cos(a)))
        for i in range(n):
            pts=[]
            for s,t in [(-1,-1),(-1,1),(1,1),(1,-1)]:
                b=a+s*.122
                u=i*tau/n+t*2.91/n
                pts.append((cos(u)*cos(b),sin(b),sin(u)*cos(b)))
            add('Disco',pts,[(0,1,2,3)],[IVORY,'a277c4',AQUA,'6576b3','9fc4ef'][(i+2*j)%5])
    oval('Disco',(0,0,0),(.95,.95,.95),INK,n=20)


def club(s):
    rng=s.rng
    # Light banks descend deep below the decks so the player sees the
    # drop even when the camera zooms out for a simultaneous launch.
    for j in range(32):
        a=j*tau/32
        r=rng.uniform(21.,34.)
        x,z=r*cos(a),r*sin(a)
        h=rng.uniform(-1,8)
        box(SET,(x,h*.5-10,z),(4.67,h+20,4.45),rng.choice(['231638','291e50','332451','291740']),.06)
        for i in range(10):
            box(SET,(x,h-1.3-i*1.54,z),(4.722,.38,4.51),BLACK,0)
            if i%3==0:
                box(LAMP,(x,h-1.05-i*1.54,z),(4.735,.064,4.54),rng.choice(['a878ff','bc4192','2a9cc9']),0)
    for j in range(3):
        for side in SIDES:
            speaker(-5.75+side*6.13,1-j*6.27,-13.48,.892)
            speaker(17.*side,-1-j*6.04,-8.502,.79)
    for x in [-8.8,-2.7]:
        rod(SET,(x,-16,-13.1),(x,6,-13.1),.164,STEEL)
        for i in range(5):
            box(SET,(x,5.7-i*3.27,-13.1),(.85,.228,.85),INK,.06)
    box(SET,(-5.75,.46,-13.51),(8.98,10.75,1.021),BLACK,.11)
    for i in range(8):
        box(SET,(-5.75,5.361-i*1.45,-12.98),(8.961,.087,.19),STEEL,.046)
    for i in range(7):
        a=i*pi/3.5
        box(SET,(-5.75+4*cos(a),3.15,-12.68),(.137,4.335,.249),INK,.035)
    box(SET,(-5.75,3.637,-12.29),(8.936,2.67,.31),MAGENTA,.147)
    box(SET,(-5.75,3.637,-12.09),(8.73,2.479,.26),INK,.111)
    text(LAMP,(-5.75,3.72,-11.89),'D R U M',7.48,AQUA,slant=.175)
    box(LAMP,(-5.75,2.717,-11.84),(7.57,.114,.077),MAGENTA,.021)
    text(LAMP,(-5.75,1.83,-11.943),'M  A  C  H  I  N  E',6.538,LIME)
    for g,c in [('Bass',MAGENTA),('Mid',AQUA),('Treble',LIME)]:
        for row in range(9):
            box(g,(0,-row*.349,0),(.309,.248,.058),c,.019)
    for i in range(20):
        s.actor(['Bass','Mid','Treble'][i%3],[-9.69+.415*i,.042,-12.312],
                drift=[0,.7+.28*sin(i),0],period=.69+(i%7)*.124,glow=True)
    for k in range(4):
        x=(-13.+k*8.46)
        for j in range(3):
            z=-17.-j*1.31
            rod(SET,(x-6,8+j*.88,z),(x+6,8+j*.88,z),.137,STEEL)
            for l in range(10):
                oval(LAMP,(x-4.93+l*1.11,7.73+j*.88,z),(.23,.14,.23),IVORY if j%2 else MAGENTA,n=6)
    mirror()
    for x,y,z in [(-16,3,-6),(1.5,4.7,-10.46),(15,3,-12),(-9.3,6.2,-9.414)]:
        rod(SET,(x,y,z),(x,18,z),.047,STEEL,6)
        s.actor('Disco',[x,y,z],spin=[0,.78,0])
    for j in range(6):
        a=j*.314
        for side in SIDES:
            p=Vector((side*(11.62+j*.82),-9.2,-4+j*2.24))
            drum(SET,p,1.034,2.13,INK,14)
            drum(LAMP,p+up*1.1,.901,.14,AQUA if j%2 else GOLD,14)
            for t in range(3):
                rod(LAMP,p+up*1.1,p+Vector((side*(.83+t*1.48),14,6.7*cos(a))),.021,
                    [MAGENTA,AQUA,LIME][t],5)
    for i in range(76):
        x,y,z=rng.uniform(-10,10),rng.uniform(-9,8),rng.uniform(-9,8)
        box('Confetti',(x,y,z),(.068,.143,.023),rng.choice([AQUA,GOLD,IVORY,MAGENTA,LIME]),0,rng.uniform(-1.5,1.5),'Z')
    s.actor('Confetti',[0,7,0],drift=[2.12,-18,-2.],period=11,loop=True,glow=True)


def build():
    stage=Stage('drum-machine','Watch the pads pulse. The record spins and the cymbals tip.',
                ['241641','71358d','ffb2dd','8185ff','5b395f'],[-2,10,7])
    record(stage.body[1])
    for i in range(2,6):
        pad(stage.body[i],i-1,*[(MAGENTA,'841e5a'),(LIME,'397753'),(AQUA,'1658a1'),(GOLD,'9f3a4a')][i-2])
    for i in [6,7]: cymbal(stage.body[i])
    club(stage)
    return stage
