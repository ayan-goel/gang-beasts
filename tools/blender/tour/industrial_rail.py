"""Tamarack Run. A mountain express crossing a snowbound gorge at dawn."""
from industrial_shapes import *

snow='eff6f7'
ice='a5d8e9'
pine='205665'
fir='32787d'
hills='567596'
wine='922d42'
cherry='d63843'
butter='ffd26d'
copper='a36041'
cyan='3facac'
glass='284969'


def compass(g,y):
    # The rose is part of the cabin roof and stays centred on that cabin
    # when the two end cars pull away.
    drum(g,(0,y+.008,0),1.69,.013,glass,52)
    ring(g,(0,y+.018,0),1.572,.048,butter,segments=56)
    ring(g,(0,y+.019,0),1.335,.026,paper,segments=56)
    for i in range(16):
        a=i*tau/16
        box(g,(1.446*cos(a),y+.022,1.446*sin(a)),(.144,.009,.051 if i%4 else .094),butter,0,-a)
    for i in range(8):
        a=i*tau/8
        u=Vector((cos(a),0,sin(a)))
        v=up.cross(u)
        center=Vector((0,y+.022,0))
        h=1.26 if i%2==0 else .792
        for s in sides:
            add(g,[center,center+u*h,center+u*.37+v*.19*s],
                [(0,1,2) if s>0 else (0,2,1)],paper if s<0 else butter)
    drum(g,(0,y+.029,0),.25,.012,wine,20)
    drum(g,(0,y+.037,0),.11,.011,butter,16)


def coach(g,glow,rig,x,y,z,index,rng):
    base=[wine,'1a6173',wine][index-1]
    trim=[cherry,cyan,cherry][index-1]
    deck=['ca514e','349597','c74b40'][index-1]
    box(g,(0,-.033,0),(x*2,y*2-.066,z*2),base,.163)
    box(g,(0,.599,0),(x*2-.098,.264,z*2-.103),trim,.112)
    for j in range(12):
        panel(g,(0,.733,(j-5.5)*.492),(7.16,.03,.478),deck)
    for side in sides:
        box(g,(side*3.628,.472,0),(.212,.524,z*2-.22),trim,.044)
        for h in [.415,.218,-.608]:
            box(g,(side*3.746,h,0),(.039,.061,z*2-.407),butter,.011)
        for i in range(5):
            cz=(i-2)*1.074
            box(g,(side*3.747,-.192,cz),(.047,.664,.937),glass,.021)
            panel(glow,(side*3.773,-.204,cz),(.022,.564,.768),rng.choice([paper,'ffc075','ffe297']))
            panel(g,(side*3.791,-.192,cz),(.012,.649,.044),base)
        # The end sills mark each separating seam and mirror the incoming signal.
        striped_edge(g,0,.758,side*(z-.274),6.79,.288,butter,ink,.47,False)
        panel(g,(0,-.104,side*(z-.014)),(1.72,.91,.046),ink)
        panel(g,(0,.121,side*z),(1.44,.405,.045),glass)
        for i in (-1,1):
            disc(glow,i*2.41,-.229,side*z,.12,.071,lemon,14)
        for dx in [-.226,0,.226]:
            box(g,(side*(3.01+dx),.742,0),(.059,.043,z*2-.971),paper,.011)
        rivet_strip(g,side*2.583,.753,0,2.34,ink,.47)
        for i in (-1,1):
            # A trace of powder collected at raised seams, never a new step.
            for j in range(4):
                oval(g,(side*(3.03+j*.121),.749,i*(2.462-.127*j)),
                     (.20,.022,.31-j*.028),snow,n=8)
        box(rig,(side*2.827,-1.212,0),(.57,.682,5.377),ink,.072)
        for i in (-1,1):
            rod(rig,(side*2.61,-1.581,i*1.9),(side*3.157,-1.581,i*1.9),.633,ink,20)
            rod(rig,(side*3.149,-1.581,i*1.9),(side*3.197,-1.581,i*1.9),.406,copper,20)
            rod(rig,(side*3.192,-1.581,i*1.9),(side*3.228,-1.581,i*1.9),.261,steel,16)
        box(rig,(0,-1.017,side*(z-.093)),(1.,.307,.363),ink,.054)
    if index==2:
        compass(g,.75)
        for k in sides:
            floor_label(g,(0,.766,2.153*k),'T A M A R A C K',3.65,paper)
    else:
        for x0 in [-1.757,1.757]:
            box(g,(x0,.748,0),(1.925,.033,3.357),wine,.014)
            for j in range(12):
                panel(g,(x0,.768,(j-5.5)*.258),(1.636,.014,.136),cherry)
        for sign in sides:
            box(g,(sign*.636,.753,0),(.114,.025,4.116),butter,.009)
        for i in range(-6,7):
            panel(g,(0,.765,i*.322),(1.303,.029,.076),paper)
        for side in sides:
            panel(g,(side*1.72,.761,-2.117),(1.87,.027,.742),ink)
            floor_label(g,(side*1.72,.778,-2.117),'0'+str(index),.762)


def gate(g,glow,rig,x,y,z):
    box(g,(0,0,0),(x*2,y*2,z*2),cherry,.078)
    for side in sides:
        for k in range(-10,11):
            box(g,(k*.389,0,side*(z-.014)),(.184,.536,.053),paper,.014,-.412,'Z')
            panel(g,(k*.389,y,0),(.195,.019,.836),paper,-.27)
        for k in [-3.46,-1.723,0.,1.723,3.46]:
            disc(g,k,0,side*(z-.017),.222,.074,ink,18)
            disc(glow,k,0,side*(z+.022),.146,.043,lemon,14)
        # Outboard uprights clear the little walk board on the right car.
        box(rig,(side*5.228,-1.12,0),(.346,5.32,.412),ink,.046)
        box(rig,(side*4.886,0,0),(1.134,.347,.506),ink,.037)
        for h in [-.25,-1.5]:
            box(rig,(side*5.228,h,0),(.384,.63,.466),butter,.018)
        box(rig,(side*5.22,.93,0),(.967,1.179,.748),ink,.06)
        for h in [.696,1.214]:
            disc(rig,side*5.22,h,.431,.19,.153,lemon)
    for angle in [.514,-.514]:
        box(rig,(-5.223,2.04,0),(1.94,.24,.118),paper,.024,angle,'Z')


def evergreen(g,x,y,z,r,green,dusted=True):
    drum(g,(x,y+r*.6,z),.142*r,r*1.4,'5c3948',7)
    for j,(off,w) in enumerate([(1.33,1.),(2.21,.806),(3.,.635)]):
        drum(g,(x,y+r*off,z),r*w,r*1.99,green,8,.01)
        if dusted:
            drum(g,(x,y+r*(off+.24),z),r*w*.807,r*1.53,snow if j==2 else 'c4e0de',8,.01)


def lodge(x,y,z,size):
    for j in range(8):
        box(S,(x,y+size*(j*.238+.116),z),(size*3.62,size*.242,size*2.56),
            copper if j%2 else '95514a',.036)
    for s in sides:
        box(S,(x+s*size*.982,y+size*2.406,z),(size*2.507,.236,size*3.25),wine,.024,-s*.51,'Z')
        box(S,(x+s*size*.982,y+size*2.515,z),(size*2.531,.17,size*3.26),snow,.026,-s*.51,'Z')
        box(S,(x+s*size*1.023,y+size*1.002,z+size*1.311),(.78*size,.851*size,.146),ink,.034)
        for j in sides:
            box(L,(x+s*size*1.023+j*size*.16,y+size*1.002,z+size*1.394),(.255*size,.674*size,.054),butter,.021)
    face(S,[(x-1.823*size,y+size*1.85),(x+1.823*size,y+size*1.85),(x,y+3.032*size)],z+size*1.284,copper)
    disc(L,x,y+size*2.264,z+size*1.29,.217*size,.084,butter)
    box(S,(x,y+size*.791,z+size*1.318),(.637*size,1.58*size,.164),wine,.054)
    box(S,(x+1.37*size,y+2.775*size,z),(.454*size,1.64*size,.517*size),ink,.03)


def balloons(actors):
    # Layer alternating painted gores onto a tapered balloon profile.
    for j,coat in enumerate([cherry,cyan]):
        g='Balloon'+str(j)
        for k in range(18):
            pts=[]
            for h,r in [(0,.26),(.27,.59),(.86,1.126),(1.56,1.362),(2.23,1.248),(2.75,.782),(2.94,.287),(2.99,.01)]:
                for edge in [0,1]:
                    a=(k+edge)*tau/18
                    pts.append((cos(a)*r,h,r*sin(a)))
            add(g,pts,[(i,i+2,i+3,i+1) for i in range(0,14,2)],coat if k%2==0 else butter)
        box(g,(0,-.537,0),(.514,.346,.482),copper,.047)
        for side in sides:
            rod(g,(side*.20,-.49,0),(side*.33,.136,0),.036,ink,7)
        moving(actors,g,((-8 if j==0 else 14),4+j*.34,-23+j*3),period=26+j*3,
               drift=[3+j,.88,1.4])


def valley(actors,rng):
    box(S,(0,-13.6,0),(130,2,180),ice,0)
    for idx in range(24):
        a=tau*idx/24
        x,z=cos(a)*52,sin(a)*52
        r=rng.uniform(7.52,16)
        h=rng.uniform(14,31)
        if z>12: h-=9
        drum(S,(x,-10+h*.5,z),r,h,rng.choice([hills,'54799b','687492']),7,.016)
        drum(S,(x,-10+h*.86,z),r*.33,h*.335,snow,7,.026)
        oval(S,(x*.6,-9.5,z*.6),(r*.82,h*.41,r*.689),rng.choice(['9cbac9','7a9fae','538595']),n=10)
    for side in sides:
        for j in range(9):
            z=-30+j*6.7
            x=side*(15+rng.uniform(-2,2))
            y=rng.uniform(-6.,-2.25)
            oval(S,(x,y-3.34,z),(6.428,3.746,6.517),'838798',n=9)
            oval(S,(x,y-1.57,z),(6.2,2.446,6.256),snow,n=10)
            if j in (1,2,4):
                lodge(x,y+.48,z,1.25 if j==4 else 1.65)
            for q in range(4):
                evergreen(S,x+side*rng.uniform(-3.72,3.8),y+.144,z+rng.uniform(-2.64,2.41),
                          rng.uniform(.75,1.82),rng.choice([pine,fir,'245475']))
    for i in range(15):
        evergreen(S,rng.uniform(-14,14),rng.uniform(-3,-1),-30+rng.uniform(-4,3),rng.uniform(.66,1.77),pine)
    # The real decks uncouple. Keep the viaduct below them so opening gaps
    # show the canyon rather than what looks like a solid fourth roof.
    for s in sides:
        box(S,(s*2.912,-2.462,0),(.265,.29,84),steel,.06)
        truss((s*3.18,-4.,-42),(s*3.18,-4.,41),1.37,ink,3.2,.12)
        for i in range(11):
            z=(i-5)*7.8
            box(S,(s*2.72,-9.17,z),(.82,11.3,1.01),hills,.083)
            box(S,(s*2.72,-3.75,z),(1.84,.86,2.34),glass,.074)
        # Repeat a long strip by exactly one tree spacing. The wrap then
        # occurs beyond both ends of the camera view rather than beside a player.
        if s<0:
            for j in range(-6,7):
                evergreen('Pines',0,0,j*8.2,1.04,pine)
                evergreen('Pines',.91,-.091,j*8.2+2.12,.798,fir)
        moving(actors,'Pines',(s*9.68,-4.2,0),drift=[0,0,8.2],period=.985,loop=True)
        for j in range(-4,5):
            z=j*13.55
            box('Poles',(s*7.65,-.245,z),(.206,5.75,.235),copper,.025)
            box('Poles',(s*7.65,1.973,z),(1.54,.136,.195),steel,.018)
            for offset in [-.567,0,.567]:
                drum('Poles',(s*7.65+offset,2.179,z),.108,.386,cyan,8)
            box('Poles',(s*5.35,-3.08,z),(5.12,.254,.321),glass,.021)
            rod('Poles',(s*3.11,-3.99,z),(s*7.65,-3.13,z),.087,ink,8)
        box(S,(s*10.12,-4.98,0),(3.284,1.88,89),hills,.042)
        box(S,(s*10.12,-4.038,0),(3.64,.56,89),snow,.043)
    moving(actors,'Poles',(0,0,0),drift=[0,0,13.55],period=1.27,loop=True)
    for i in range(-28,29):
        panel(S,(0,-2.693,i*1.476),(6.42,.157,.432),copper)
    # Bright cable cars create lateral parallax against the faster passing trees.
    rod(S,(-27,6.28,-18),(27,6.28,-18),.075,ink)
    box('Cabin',(0,0,0),(2.38,1.84,1.8),cherry,.245)
    box('Cabin',(0,.234,0),(2.414,.708,1.854),glass,.091)
    box('Cabin',(0,.904,0),(2.18,.178,1.55),snow,.07)
    for x in [-.632,.632]:
        panel('Cabin',(x,.244,.94),(.075,.705,.041),butter)
    rod('Cabin',(0,.746,0),(0,2.112,0),.084,ink)
    box('Cabin',(0,2.061,0),(.713,.333,.293),steel,.035)
    moving(actors,'Cabin',(-23.,4.219,-18),drift=[46,0,0],period=21,loop=True)
    for j in range(25):
        p=(rng.uniform(-9,9),rng.uniform(-3,3),rng.uniform(-3,3))
        oval('Flurry',p,(.028,.041,.025),snow,n=6)
    for i in range(5):
        moving(actors,'Flurry',(0,3.0,-14+i*5),period=5.4+i*.35,drift=[2.6,-5,6],loop=True)
    balloons(actors)


def build(solids):
    rng=Random(8297)
    actors=[]
    for obj in solids:
        g='Body'+str(obj['id'])
        glow='Glow'+str(obj['id'])
        rig='Rig'+str(obj['id'])
        x,y,z=obj['half']
        if obj['art']=='railcar': coach(g,glow,rig,x,y,z,obj['id'],rng)
        elif obj['art']=='signal-bar': gate(g,glow,rig,x,y,z)
        elif obj['art']=='gangplank':
            box(g,(0,0,0),(2*x,2*y,2*z),glass,.045)
            for j in range(19):
                panel(g,(0,.304,(j-9)*.312),(.902,.021,.201),butter)
            for s in sides:
                box(g,(s*.491,.24,0),(.13,.152,6.015),cherry,.025)
    valley(actors,rng)
    return metadata('Tamarack Run','The end coaches uncouple. Jump over the striped signal beam.',
                    ['f0af95','fdd4ba','ffe1b9','98bdff','368c91'],[8,9,-2],actors)
