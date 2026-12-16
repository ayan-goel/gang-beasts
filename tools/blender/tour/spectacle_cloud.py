"""A high-desert mail run among drifting balloon races and wind farms."""
from spectacle_common import *

INK, SEA, TEAL, GOLD, RED, MILK, PALE = '283c5b','13667b','28b6b0','ffac31','e64b37','fff1ce','b7d4d3'


def hull(b):
    x,y,z,g=b.x,b.y,b.z,b.g
    box(g,(0,-.03,0),(2*x,2*y-.06,2*z),SEA,.29)
    box(g,(0,.15,0),(2*x+.01,.42,2*z+.01),RED,.095)
    box(g,(0,.49,0),(2*x,.50,2*z),MILK,.16)
    for s in SIDES:
        for i in range(16):
            t=(i-7.5)*1.09
            box(g,(s*x,-.238,t),(.025,.44,.70),PALE,.012)
            box(g,(s*(x+.015),-.24,t),(.023,.339,.58),INK,.01)
            box(b.glow,(s*(x+.029),-.11,t),(.016,.034,.43),'77f5ff',0)
        box(g,(s*(x-.25),y,0),(.22,.015,2*z-.54),RED,0)
        box(g,(s*(x-.51),y,0),(.034,.017,2*z-.72),SEA,0)
        for i in range(-7,8):
            box(g,(s*2.167,y+.006,i*1.04),(.15,.012,.58),GOLD,0)
            drum(g,(s*1.94,y+.014,i*1.04),.031,.008,INK,6)
        for i in range(-4,5):
            box(g,(0,y-.002,i*1.70),(4.56,.008,.016),'be9c85',0)
        for j in range(3):
            offset=1.24+j*.25
            line(g,(s*offset,y+.013,-.38),(s*(offset-.21),y+.013,.34),.1,RED)
    # Winged-envelope livery echoes the freight on the roof.
    ring(g,(0,y+.009,0),1.24,.055,RED)
    ring(g,(0,y+.009,0),1.1,.028,GOLD)
    box(g,(0,y+.01,0),(1.62,.011,1.04),TEAL,.005)
    for s in SIDES:
        line(g,(s*.793,y+.018,-.5),(0,y+.018,.084),.067,MILK)
        line(g,(s*.793,y+.018,.5),(s*.268,y+.018,-.092),.042,MILK)
    text(g,(0,y+.012,2.38),'A I R   M A I L',3.28,SEA,floor=True,slant=.17)
    for i in range(8):
        z0=3.5+i*.326
        for s in SIDES:
            line(g,(s*.566,y+.009,z0),(0,y+.009,z0-.19),.103,RED if i%2==0 else GOLD)


def wing(b,s):
    x,y,z,g=b.x,b.y,b.z,b.g
    box(g,(0,0,0),(2*x,2*y,2*z),MILK,.115)
    box(g,(0,-.04,.002),(2*x+.012,.256,2*z+.022),TEAL,.04)
    for a in SIDES:
        box(g,(0,y-.023,a*(z-.164)),(2*x-.08,.071,.25),RED,.034)
        for j in range(6):
            box(g,(-x+.54+1.08*j,y+.009,a*(z-.36)),(.88,.016,.024),INK,0)
    for f,c,w in [(.26,GOLD,.38),(.73,RED,.33),(1.09,SEA,.12)]:
        box(g,(s*(x-f),y+.014,0),(w,.014,2*z-.63),c,0)
    for j in range(6):
        box(g,(-2.5+j,y+.003,0),(.019,.006,2*z-.48),PALE,0)
    for j in [-1,1]:
        xx=s*j*1.28
        for side in SIDES:
            for k in range(5):
                drum(g,(xx+side*.43, y+.012, .72+k*.209),.022,.014,'597182',6)
        box(g,(xx,y+.008,1.2),(.67,.021,1.04),SEA,.01)
        for i in range(6):
            box(g,(xx,y+.025,.8+i*.154),(.55,.01,.055),PALE,0)
        # Turbines remain below the visible support, moving with the banking wing.
        for t,r,l,c in [(-.22,.735,4.21,RED),(-.02,.75,3.14,MILK),(.34,.758,.76,SEA),
                        (1.96,.62,.41,INK),(2.16,.55,.23,TEAL)]:
            disc(b.rig,xx,-.796,t,r,l,c,24)
        for a in SIDES:
            disc(b.rig,xx,-.796,2.33*a,.585,.16,INK,24)
            disc(b.rig,xx,-.796,2.41*a,.19,.16,GOLD)
            for i in range(9):
                angle=i*tau/9
                box(b.rig,(xx+.36*cos(angle),-.796+.36*sin(angle),2.43*a),(.398,.106,.05),PALE,.018,angle+.32,'Z')
    layered_disk(g,0,y+.012,-.46,[(.866,SEA),(.714,MILK),(.59,RED)])
    star(g,(0,y+.031,-.46),.51,MILK,floor=True)
    text(g,(0,y+.033,1.39),'07' if s<0 else '21',.83,INK,floor=True)


def fixtures(b):
    x,y,z,g=b.x,b.y,b.z,b.g
    if b.art=='cockpit':
        box(g,(0,0,0),(2*x,2*y,2*z),MILK,.31)
        box(g,(0,.026,-.027),(2*x+.01,.47,2*z-.013),INK,.13)
        for j in range(5):
            box(b.glow,((j-2)*.553,.102,z-.018),(.49,.195,.025),'50ced8',.01)
        for s in SIDES:
            for j in range(4):
                box(b.glow,(s*(x-.009),.056,-.86+j*.56),(.026,.228,.43),'65e5e6',.01)
        box(g,(0,y-.006,.0),(1.38,.06,1.736),PALE,.04)
        for j in range(5):
            box(g,(0,y+.024,-.53+j*.255),(.95,.014,.081),SEA,0)
    elif b.art=='tailplane':
        box(g,(0,0,0),(2*x,2*y,2*z),TEAL,.074)
        for s in SIDES:
            for i in range(4):
                box(g,(s*(x-.44-i*.74),y+.01,0),(.35,.015,1.73),MILK if i%2 else RED,.005,.19*s)
    elif b.art=='tail-fin':
        box(g,(0,0,0),(2*x,2*y,2*z),RED,.136)
        for s in SIDES:
            rod(g,(s*(x-.025),0,0),(s*(x+.013),0,0),.58,MILK,24)
            rod(g,(s*x,0,0),(s*(x+.021),0,0),.425,TEAL,24)
            box(g,(s*(x+.027),0,-.018),(.012,.177,.71),MILK,.004,.42,'X')
        box(g,(0,y-.08,0),(2*x,.175,2*z),GOLD,.068)
    elif b.art=='rail':
        box(g,(0,0,0),(2*x,2*y,2*z),RED,.066)
        box(b.glow,(0,y-.06,0),(2*x+.022,.104,2*z),GOLD,.023)
        for s in SIDES:
            for j in range(8):
                box(g,(s*x,0,j*.28-.98),(.03,.247,.108),MILK,.008,.39,'X')
    else:
        base=GOLD if b.center[0]<0 else TEAL
        box(g,(0,0,0),(2*x,2*y,2*z),base,.107)
        box(g,(0,.045,0),(2*x+.02,.047,2*z+.02),INK,.019)
        for s in SIDES:
            box(g,(s*.32,0,0),(.084,2*y+.018,2*z+.014),INK,.024)
            box(g,(s*.32,.04,z+.012),(.16,.18,.04),MILK,.015)
        box(g,(0,-.063,z+.016),(.32,.08,.06),INK,.018)
        box(g,(0,y+.01,0),(.376,.01,.274),MILK,0,.22)
        text(g,(0,y+.02,0),'JET',.308,SEA,floor=True)


def balloon(g,c1,c2):
    # Alternating silk gores taper to a basket below the central pivot.
    for i in range(16):
        a=i*tau/16
        strip=[]
        for y,r in [(-2.1,.37),(-1.3,1.04),(-.4,1.55),(.39,1.64),(1.05,1.42),(1.62,.78),(1.79,.08)]:
            for aa in [a,a+tau/16]:
                strip.append((r*cos(aa),y,r*sin(aa)))
        add(g,strip,[(j,j+2,j+3,j+1) for j in range(0,12,2)],c1 if i%2 else c2)
    box(g,(0,-2.863,0),(.817,.57,.816),'a65327',.08)
    drum(g,(0,-2.14,0),.389,.19,INK)
    for i in range(4):
        a=i*pi/2+.7854
        rod(g,(.36*cos(a),-2.12,.36*sin(a)),(.52*cos(a),-2.75,.52*sin(a)),.027,'764642',6)


def build():
    scene=Stage('cloud-courier','The plane banks, then its wings bob in opposite directions.',
                ['81d7fe','f8c4b3','ffdfaa','d0edff','c6ab9c'],[-8,13,5])
    hull(scene.body[1])
    wing(scene.body[2],-1)
    wing(scene.body[3],1)
    for i in range(4,11):
        fixtures(scene.body[i])

    rng=scene.rng
    towns=Random('mesa-villages')
    for j in range(30):
        a=(j+.4)*tau/30
        x,z=sin(a)*rng.uniform(26,49),-cos(a)*rng.uniform(26,49)
        h=rng.uniform(-14,1.8)
        r=rng.uniform(2.6,5.6)
        for base,top,r1,r2,c in [(-27,h-5,r*1.8,r,'9d6689'),(h-5,h-2,r,r*.96,'c47468'),
                                  (h-2,h-.43,r*.96,r*1.01,'e19372'),(h-.43,h,r*1.03,r*1.01,'ffd38e')]:
            rod(SET,(x,base,z),(x,top,z),r1,c,9,r2/r1)
        for n in range(3):
            ox,oz=rng.uniform(-1.8,1.8),rng.uniform(-1.8,1.8)
            drum(SET,(x+ox,h+.43,z+oz),.13,.9,'519787',8)
            box(SET,(x+ox,h+.52,z+oz),(.63,.14,.19),'40807b')
        # Bands of ochre and lavender stone keep the bright mesas from
        # reading as single-colour cylinders on the approach to the canyon.
        for f,tint in [(.78,'cf785b'),(.99,'ffc58f'),(3.93,'b35756'),(4.21,'ecaa82')]:
            rr=r*(1.014 if f<2 else 1.01)
            drum(SET,(x,h-f,z),rr,.114,tint,9)
        if j%3==1 or j==0:
            for k in range(4):
                tx=x+(k%2-.5)*2.14
                tz=z+(k//2-.5)*2.06
                height=towns.uniform(.71,1.42)
                box(SET,(tx,h+height/2,tz),(1.52,height,1.4),towns.choice([MILK,'fdd5a7','d69878']),.035)
                box(SET,(tx,h+height,tz),(1.66,.12,1.56),towns.choice([SEA,RED,GOLD]),.031)
                box(SET,(tx-.27,h+.37,tz+.71),(.377,.69,.05),INK,0)
                box(LAMP,(tx+.334,h+.41,tz+.71),(.324,.43,.052),'ffe387',0)
                box(SET,(tx+.766,h+.43,tz),(.04,.485,.56),SEA,0)
        if j%5==0:
            rod(SET,(x,h,z),(x,h+4,z),.21,MILK,8,.43)
            scene.actor('Windmill',[x,h+4,z+.22],spin=[0,0,.7])
    disc('Windmill',0,0,0,.16,.45,RED)
    for i in range(3):
        a=i*tau/3
        box('Windmill',(1.29*cos(a),1.29*sin(a),0),(2.6,.21,.08),MILK,.025,a,'Z')
        box('Windmill',(2.45*cos(a),2.45*sin(a),.05),(.31,.21,.04),RED,0,a,'Z')

    for g,c in [('MailBalloon',RED),('BeachBalloon',TEAL)]:
        balloon(g,c,GOLD if g=='MailBalloon' else MILK)
    for i,(x,y,z) in enumerate([(-11,2,-17),(3,2.33,-22),(-20,5,-8),(22,-1,4),(-23,-3,18),(6,4,26)]):
        scene.actor('MailBalloon' if i%2==0 else 'BeachBalloon',[x,y,z],drift=[.63,1.65,1.48],period=9+i)
    for i in range(11):
        oval('Vapor',(rng.uniform(-2.75,2.75),rng.uniform(-.54,.54),rng.uniform(-1.5,1.5)),
             (rng.uniform(1.84,3.73),rng.uniform(.92,1.96),2.49),rng.choice([MILK,'ffe4d7','f5edf6']),n=10)
    for i in range(10):
        x=(-1 if i%2 else 1)*rng.uniform(10,26)
        scene.actor('Vapor',[x,rng.uniform(-10,-3.4),-32],drift=[0,.18,69],period=6+i*.73,loop=True)
    for i in range(15):
        point=Vector((rng.choice(SIDES)*rng.uniform(10,30),rng.uniform(-12,-4),rng.uniform(-24,24)))
        for k in range(6):
            oval(SET,point+Vector((rng.uniform(-3.47,3.47),rng.uniform(-1.,1.),rng.uniform(-2.5,2.5))),
                 (rng.uniform(1.53,3.13),1.44,rng.uniform(1.55,3.65)),rng.choice([MILK,'ffe4d7','f5edf6']),n=8)
    for i in range(3):
        box('Airflow',(i*.32,i*.17,1.7*i),(.038,.028,1.6-i*.24),'fff5e6',0)
    for i in range(10):
        scene.actor('Airflow',[rng.choice(SIDES)*rng.uniform(11,17),rng.uniform(-4,2),rng.uniform(-23,3)],
                    drift=[0,0,51],loop=True,period=2.6+i*.15,glow=True)
    return scene
