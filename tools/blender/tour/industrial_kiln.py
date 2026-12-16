"""Ember Works. A ceramic firing gallery above the river of hot glaze."""
from industrial_shapes import *

fire='ff941c'
hot='ffe172'
brick='a33d34'
cool='227678'
celadon='76d7bf'
carbon='392337'
oxide='75333c'
sand='daa267'


def beds(g,x,y,z,side,rng):
    box(g,(0,-.03,0),(x*2,.54,z*2),carbon,.043)
    for k in range(24):
        for j in range(6+k%2):
            step=(x*2-.15)/6
            left=max(-x+.075,-x+.075+step*(j-.5*(k%2)))
            right=min(x-.075,-x+.075+step*(j+1-.5*(k%2)))
            tile=rng.choice(['b35540','bd6546','c36d4b','a74d43','bf6046'])
            box(g,((left+right)/2,.263,(k-11.5)*.567),(right-left-.022,.074,.548),tile,.015)
    for s in sides:
        box(g,(s*(x-.062),.016,0),(.127,.56,z*2),ink,.026)
        box(g,(0,.076,s*(z-.06)),(x*2,.434,.12),sand,.019)
        for i in range(-6,7):
            panel(g,((x+.004)*s,.063,i),(.012,.143,.706),oxide)
        rivet_strip(g,s*(x-.059),.3,0,z-.08,sand,.83)
    striped_edge(g,-side*(x-.27),.309,0,z*2-.06,.32,lemon,carbon,.51)
    for s in sides:
        panel(g,(side*.37,y+.005,s*4.93),(2.36,.016,1.21),oxide)
        floor_label(g,(side*.37,y+.02,s*4.93),'F I R E',1.88)
    for i in range(11):
        a=(i-5)*1.1
        panel(g,(side*(x-.34),y+.006,a),(.236,.014,.552),sand)
    p=(side*.11,.313,0)
    drum(g,p,1.435,.013,oxide,42)
    ring(g,(p[0],.328,0),1.284,.071,sand,segments=46)
    for j in range(12):
        a=tau*j/12
        box(g,(p[0]+1.13*cos(a),.328,1.13*sin(a)),(.152,.009,.102),sand,0,-a)
    floor_label(g,(p[0],.327,0),'A' if side<0 else 'B',.98)


def trap(g,glow,x,y,z,index):
    box(g,(0,-.031,0),(x*2,.538,z*2),'20333f',.054)
    for s in sides:
        box(g,(s*(x-.207),.116,0),(.397,.368,z*2-.022),cool,.031)
        box(g,(0,.134,(z-.18)*s),(x*2-.69,.34,.338),cool,.033)
        rivet_strip(g,s*(x-.185),.31,0,z-.39,'b3dbd5',.646)
        striped_edge(g,0,.314,s*(z-.18),2*x-.855,.243,hot,carbon,.36,False)
        # The end bands mark the real roll axis even when the slab is vertical.
        rod(g,(-x-.009,0,s*.102),(x+.009,0,s*.102),.156,'b77541',16)
        rod(g,(s*x,0,0),(s*(x+.019),0,0),.251,lemon,18)
        for i in range(6):
            a=i*tau/6
            rod(g,(s*x,.149*sin(a),.149*cos(a)),(s*(x+.027),.149*sin(a),.149*cos(a)),.027,carbon,6)
    for i in range(15):
        z0=(i-7)*.406
        box(g,(0,.267,z0),(3.95,.083,.337),'537480' if i%2 else '496b76',.022)
        if i<14:
            panel(glow,(0,.241,z0+.2),(3.77,.013,.051),fire)
        for s in sides:
            bolt(g,s*1.7,.315,z0,'a8aba1')
    for s in sides:
        for k in range(2):
            box(g,(s*.665,.323,(-2.2+k*.65)*(-1 if index==4 else 1)),(1.2,.013,.133),
                sand,0,s*.35*(-1 if index==4 else 1))
    drum(g,(0,.323,0),.793,.017,carbon,32)
    ring(g,(0,.334,0),.706,.071,lemon,segments=40)
    for i in range(3):
        panel(g,((i-1)*.284,.336,0),(.13,.008,.65),lemon,-.27)
    for s in sides:
        box(g,(0,-.238,s*1.53),(3.82,.14,2.53),oxide,.047)
        for j in range(6):
            panel(glow,((j-2.5)*.56,-.314,s*1.53),(.128,.02,1.9),ember)


def trolley(g,glow,x,y,z):
    box(g,(0,-.196,0),(2*x,.696,2*z),'375563',.077)
    for s in sides:
        for k in sides:
            rod(g,(s*.945,-.384,k*.62),(s*.945,-.384,k*.764),.214,ink,16)
            rod(g,(s*.945,-.384,k*.75),(s*.945,-.384,k*.78),.091,lemon,12)
        box(g,(0,.09,z*s),(2.71,.147,.068),lemon,.02)
        for j in range(3):
            disc(glow,(j-1)*.183,-.119,s*(z+.012),.055,.059,fire,10)
        box(g,(s*1.311,.239,0),(.132,.697,1.44),sand,.022)
    for level in range(2):
        for j in range(4):
            for k in range(3):
                box(g,((j-1.5)*.605,.262+level*.226,(k-1)*.461),
                    (.573,.213,.418),brick if (j+k+level)%2 else ember,.021)


def wheel(g,r):
    arc(g,(0,0,.02),r*.88,r*.155,'bd693c',count=36)
    for i in range(15):
        a=i*tau/15
        box(g,(r*.98*cos(a),r*.98*sin(a),0),(r*.192,r*.17,r*.184),sand,.02,a,'Z')
        if not i%3:
            box(g,(r*.45*cos(a),r*.45*sin(a),.025),(r*.784,.16,.126),sand,.028,a,'Z')
    disc(g,0,0,0,r*.316,.28,carbon)
    disc(g,0,0,.157,r*.207,.083,lemon)
    disc(g,0,0,.211,r*.094,.042,carbon)


def kiln(actors):
    # Multiple recessed layers leave a bright inner edge and a charcoal
    # silhouette regardless of the tone mapping used by the game.
    for i in range(5):
        box(S,(0,i*1.7-3.06,-13.17),(11.9-.14*i,1.91,4.8),'7a3540',.13)
    for i in range(9):
        for j in range(8+i%2):
            box(S,((j-3.5-i%2*.5)*1.35,-1.85+i*.687,-10.78),
                (1.328,.655,.21),[brick,oxide,'b54b35'][(j+2*i)%3],.026)
    for layer,(radius,depth,col) in enumerate([(4.,.52,carbon),(3.73,.32,'b05b3e'),(3.418,.48,ink),
                                                (3.084,.32,ember),(2.91,.19,fire),(2.64,.29,hot)]):
        z=-10.8+layer*.258
        layer_group = L if layer>=4 else S
        disc(layer_group,0,.055,z,radius,depth,col,48)
        box(layer_group,(0,-1.026,z),(2*radius,2.16,depth),col,.04)
    for i in range(20):
        a=(i+.5)*pi/20
        box(S,(3.55*cos(a),.055+3.55*sin(a),-9.63),(.713,.491,.507),brick if i%2 else 'cd653c',.043,a,'Z')
        disc(S,3.55*cos(a),.055+3.55*sin(a),-9.358,.058,.043,lemon,10)
    for i in range(-5,6):
        x=i*.46
        h=sqrt(2.86**2-x*x)
        rod(S,(x,-.5,-9.19),(x,h,-9.19),.063,oxide,8)
    box(S,(0,-.14,-9.15),(6.1,.31,.56),oxide,.06)
    badge(S,(0,4.91,-10.31),7.6,carbon,'EMBER   WORKS',hot,1.385)
    for j in [-1,1]:
        box(S,(j*3.72,4.88,-10.22),(.28,1.76,.28),lemon,.035)
        flare_lamp(j*3.72,5.766,-10.22,fire)
        for i in range(4):
            rod(S,(j*(4.18+.51*i),-.9,-10.27),(j*(4.18+.51*i),6+i*.69,-10.27),
                .186,[cool,'be663b','bc663c',steel][i],12)
            for y in [1.08,1.5,3.1,6]:
                drum(S,(j*(4.18+.51*i),y,-10.27),.24,.156,ink,12)
        x=5.32*j
        disc(S,x,2.15,-9.897,1.45,.33,ink)
        arc(L,(x,2.15,-9.71),1.315,.132,fire,count=36)
        moving(actors,'Gear',(x,2.15,-9.576),spin=[0,0,.34*j])
    wheel('Gear',1.16)
    for i in range(5):
        x=(i-2)*1.8
        # A rotating band of glass droplets inside the furnace opening.
        oval('Flare'+str(i),(0,0,0),(.295,.77,.075),[hot,fire,'fffaa2'][i%3],.34*(i-2),n=9)
        moving(actors,'Flare'+str(i),(x*.48,.264,-9.057),drift=[0,.503,0],period=1.3+i*.25,glow=True)


def gallery(actors,rng):
    # A second factory floor far below the fighter deck adds depth to every gap.
    box(S,(0,-8.76,0),(66,.48,67),carbon,.079)
    for x in [-11.11,0,11.11]:
        box(L,(x,-6.61,0),(6.71,.54,48),ember,.142)
        for j in range(62):
            panel(L,(x+rng.uniform(-2.71,2.71),-6.315,rng.uniform(-19,19)),
                  (rng.uniform(.08,.78),.022,rng.uniform(.58,2.43)),rng.choice([hot,fire,ember]),rng.uniform(-.31,.31))
        for j in sides:
            box(S,(x+j*3.558,-6.42,0),(.42,.74,48),oxide,.052)
    for s in sides:
        for j in range(4):
            x=s*(10.72+j*.58)
            y=2.52+j*.77
            curve(S,[(x,-7,-9.9),(x,y-.58,-9.9),(x,y,-9.32),(x,y,2.18),(x,y-.58,2.76),(x,-7,2.76)],
               .226,[steel,'b35337',oxide,cool][j],12)
            for z in range(-8,3,2):
                rod(S,(x,y,z),(x,y,z+.16),.278,ink,12)
        for j in range(5):
            z=j*4.8-10
            x=14.5*s
            box(S,(x,-2.89,z),(3.,7.6,2.71),oxide,.14)
            drum(S,(x,3.4,z),1.03,5.5,steel,20,.865)
            for i in range(5):
                drum(S,(x,1.3+i*1.11,z),1.12-i*.038,.17,ink,20)
                drum(L,(x,1.13+i*1.11,z),1.062-i*.032,.074,fire,20)
        for zz in (-5.35,.12,5.95):
            box(S,(s*5.7,-4.71,zz),(1.6,8.61,1.17),ink,.063)
            box(S,(s*5.7,-.936,zz),(3.2,.423,2.245),brick,.074)
            for i in range(8):
                panel(S,(s*5.7,-2.07-i*.59,zz+.603),(.958,.136,.096),lemon)
        truss((s*6.98,-2.26,-6.77),(s*6.98,-2.26,6.77),1.58,oxide)
        rail((s*8.3,-.555,-7),(s*8.3,-.555,1.25),1.12,lemon)
        rail((s*8.3,-.555,4.4),(s*8.3,-.555,6.87),1.12,lemon)
        for z,w in [(-3,8),(5.5,2.4)]:
            box(S,(s*8.71,-.75,z),(1.94,.33,w),ink,.036)
        for j in range(7):
            x=(j+1.2)*s*3.53
            h=rng.uniform(7,18)
            box(S,(x,-4,-21.1),(3.64,24,4.15),oxide,.08)
            drum(S,(x,h*.42,-21),1.14,h*.87,brick,16,.64)
            for i in range(3):
                drum(S,(x,h*.83-i*.84,-21),.893,.29,ink,16)
            drum(L,(x,h*.85,-21),.768,.168,fire,16)
            for i in range(4):
                for q in (-.93,0,.93):
                    box(L,(x+q,1.64+i*1.42,-19),(.65,1.013,.11),rng.choice([fire,'fc6f3d','ffbf67']),.027)
        truss((s*3,7.7,-15),(s*20,7.7,-15),1.17,ink)
    # The two service rails sit below the play surface. Their gaps between
    # furnace doors stay clear as each half swings into the molten channel.
    for side in sides:
        for edge in sides:
            box(S,(side*19,-.147,3+edge*.57),(22.65,.193,.166),steel,.035)
        for k in range(10):
            box(S,(side*(8.13+k*2.2),-.346,3),(.192,.245,1.912),oxide,.024)
    # The crucible travels behind the playable zone, never across a fighter's silhouette.
    truss((-16,6.7,-15.5),(16,6.7,-15.5),.91,steel)
    for s in sides:
        rod('Bucket',(s*.78,0,0),(s*.44,3.42,0),.049,ink)
    drum('Bucket',(0,0,0),.644,1.31,steel,18,1.27)
    drum('Bucket',(0,.67,0),.85,.104,ink,18)
    drum('Bucket',(0,.72,0),.772,.061,fire,18)
    moving(actors,'Bucket',(-1,3.48,-15.24),drift=[11,0,0],period=21)
    for i in range(14):
        oval('Cinders',(rng.uniform(-2,2),rng.uniform(-1,1),rng.uniform(-.5,.5)),(.031,.089,.024),
             rng.choice([fire,hot,paper]),n=6)
    for j in range(7):
        moving(actors,'Cinders',(rng.uniform(-4,4),-5.7,-8.76-j*.61),drift=[-1.7,13,0],period=3.47+j*.73,loop=True,glow=True)


def build(solids):
    rng=Random(562)
    actors=[]
    for obj in solids:
        g='Body'+str(obj['id'])
        glow='Glow'+str(obj['id'])
        x,y,z=obj['half']
        side=-1 if obj['center'][0]<0 else 1
        if obj['art']=='brick-bed': beds(g,x,y,z,side,rng)
        elif obj['art']=='furnace-door': trap(g,glow,x,y,z,obj['id'])
        elif obj['art']=='brick-cart': trolley(g,glow,x,y,z)
        elif obj['art']=='catwalk':
            box(g,(0,0,0),(x*2,y*2,z*2),steel,.04)
            for i in range(22):
                panel(g,((i-10.5)*.364,y+.007,0),(.073,.015,1.19),ink)
    kiln(actors)
    gallery(actors,rng)
    return metadata('Ember Works','Look for the striped hinges. Doors tip in turn, then the brick cart crosses.',
                    ['602743','d4533c','ffdeb6','9acbe4','ba6745'],[-5,10,3],actors)
