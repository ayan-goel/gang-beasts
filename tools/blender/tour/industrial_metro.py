"""Orchid Central. Teal ceramic tile, orchid enamel and warm platform lamps."""
from industrial_shapes import *

orchid='f05c91'
aqua='43dec9'
tile='436379'
night='252445'
lamp='ffdf91'
lime='a8f6da'


def platform(g,x,y,z,side,rng):
    box(g,(0,0,0),(x*2,.6,z*2),'285163',.066)
    # Each slab ends inside the bevel so the edges remain readable from below.
    for j in range(20):
        for i in range(6):
            a=-x+.055+i*(2*x-.11)/6
            b=-x+.055+(i+1)*(2*x-.11)/6
            cz=(j-9.5)*.87
            panel(g,((a+b)/2,y,cz),(b-a-.018,.013,.85),rng.choice(['82a4aa','95b3b1','8aa9ac']))
    for s in sides:
        box(g,(s*(x-.037),.22,0),(.077,.17,z*2),'d0d3b5',.015)
        for i in range(-8,9):
            panel(g,(s*(x+.003),.045,i),(.014,.08,.74),aqua if i%2 else paper)
    edge=-side*(x-.37)
    panel(g,(edge,y+.011,0),(.62,.014,17.34),lemon)
    panel(g,(edge+side*.48,y+.012,0),(.18,.013,17.35),orchid)
    for j in range(-31,32):
        for u in (-.16,0,.16):
            drum(g,(edge+u,y+.022,j*.27),.053,.017,'ffdd72',7)
    for j in [-6.3,-2.1,2.1,6.3]:
        for k in sides:
            panel(g,(edge+side*1.06,y+.014,j+k*.125),(.088,.013,.334),paper,-k*side*.65)
    for j in [-7.5,7.5]:
        panel(g,(side*.56,y+.015,j),(3.54,.012,.96),night)
        floor_label(g,(side*.56,y+.025,j),'NORTH' if side<0 else 'SOUTH',2.2)
    # Paint an orchid mark with the platform number on the public route.
    p=Vector((side*1.06,y+.015,-side*3.7))
    drum(g,p,.888,.009,patina,40)
    ring(g,p+up*.008,.812,.04,paper,segments=42)
    floor_label(g,p+up*.011,'01' if side<0 else '02',.91,paper)
    for j in range(9):
        panel(g,(side*(x-.39),y+.013,j*1.84-7.36),(.068,.016,1.28),'284f62')


def track(g,x,y,z):
    box(g,(0,-.05,0),(2*x,.5,z*2),night,.034)
    for i in range(-17,18):
        panel(g,(0,.22,i*.53),(3.71,.11,.24),'675260' if i%2 else '4e435d')
    for s in sides:
        for r,w,c in [(.95,.185,steel),(.95,.077,'9dadb2'),(1.62,.091,'e79d4e')]:
            box(g,(s*r,.285 if w>.12 else .301,0),(w,.034,18.7),c,.01)
        for i in range(-8,9):
            panel(g,(s*.95,.288,i*1.06),(.38,.021,.15),'8991a2')
    for zz in (-4.7,0.,4.7):
        panel(g,(0,.279,zz),(1.25,.064,1.37),'25203f')
        for i in range(-3,4):
            panel(g,(i*.137,.314,zz),(.063,.012,1.17),tile)


def bench(g,x,y,z):
    box(g,(0,-.07,0),(.79,.33,3.21),ink,.07)
    for side in sides:
        box(g,(0,-.048,1.62*side),(.99,.374,.21),aqua,.06)
        for k in range(-5,6):
            panel(g,(.397*side,-.047,k*.26),(.02,.098,.14),steel)
    for i in range(5):
        box(g,((i-2)*.2,.16,0),(.184,.15,3.49),['f88065','ffa462'][i%2],.033)
    for side in sides:
        for i in range(-2,3):
            bolt(g,i*.2,.236,side*1.59,night,.028)


def express(g,glow,x,y,z,paint):
    box(g,(0,0,0),(x*2,y*2,z*2),paint,.24)
    box(g,(0,-.58,0),(3.38,.29,6.27),night,.127)
    for side in sides:
        box(g,(0,.225,side*(z-.02)),(2.98,.836,.1),ink,.095)
        for k in sides:
            box(g,(k*.7,.204,side*(z+.01)),(1.21,.554,.058),'256b83',.073)
            panel(g,(k*.7,.34,side*(z+.041)),(1.1,.035,.009),'62a9b2')
            disc(glow,k*1.147,-.316,side*(z+.015),.134,.058,lamp)
        disc(g,0,.12,side*(z+.012),.247,.048,paint)
        disc(glow,0,.12,side*(z+.039),.134,.021,lime)
        box(g,(0,.748,side*1.34),(2.45,.116,1.87),'d7d5cb',.044)
        for i in range(-4,5):
            panel(g,(0,.815,side*1.34+i*.16),(1.86,.021,.079),steel)
        for i in range(3):
            box(g,(side*(1.31+i*.104),.776,0),(.068,.055,5.58),'ded4b6',.012)
    for k in sides:
        box(g,(k*1.62,.158,0),(.145,.748,5.96),night,.095)
        for j in range(-2,3):
            box(g,(k*1.69,.178,j*1.07),(.031,.48,.919),'317f9b',.022)
            panel(glow,(k*1.709,.35,j*1.07),(.018,.064,.82),lime)
        box(g,(k*1.682,-.301,0),(.027,.089,5.96),paper,.007)
    panel(g,(0,.81,0),(2.0,.021,.586),night)
    floor_label(g,(0,.828,0),'R A P I D',1.55,lime)


def clock(actors,x,y,z):
    for dz,r,c in [(0,1.72,'1e334a'),(.13,1.63,'af704b'),(.25,1.52,night),(.36,1.345,paper)]:
        disc(S,x,y,z+dz,r,.208,c,56)
    for n in range(48):
        a=n*tau/48
        box(S,(x+1.2*cos(a),y+1.2*sin(a),z+.47),(.18 if n%4==0 else .068,.066 if n%4==0 else .033,.029),night,0,a,'Z')
    for name,c,length,speed in [('Minute',night,1.08,-.31),('Hour',orchid,.745,-.034)]:
        a=.84 if name=='Minute' else -.68
        box(name,(-sin(a)*length*.40,cos(a)*length*.40,0),(.119,length,.037),c,.02,a,'Z')
        moving(actors,name,(x,y,z+(.52 if name=='Minute' else .58)),spin=[0,0,speed])
    disc(S,x,y,z+.63,.145,.08,'9c4b45',20)
    arc(L,(x,y,z+.29),1.553,.055,lamp,count=68)


def archway(actors):
    # Paired support columns keep the central swept train path entirely open.
    for side in sides:
        for i in range(3):
            x=side*(2.38+i*2.45)
            box(S,(x,-1.85,-13.26),(.56,12,.58),patina,.06)
            for h in [-.17,3.89]:
                box(S,(x,h,-13.26),(.88,.43,.99),night,.06)
                box(L,(x,h+.185,-13.26),(.894,.058,.995),lamp,.012)
            for dx in [-.16,.16]:
                box(S,(x+dx,1.91,-12.932),(.039,3.51,.041),aqua,.011)
        truss((side*8,4.42,-13.26),(side*10.86,4.42,2.2),.56,steel,1.6,.055)
        for z in (-6,1):
            box(S,(side*10.25,-.17,z),(.68,9.55,.55),tile,.051)
            for dy in [3.52,3.83]:
                box(S,(side*10.25,dy,z),(1.18,.18,.768),lemon,.038)
        for row in range(4):
            box(S,(side*5,4.62+row*.27,-13.44),(6.15-row*.7,.21,1.24),[tile,patina,steel,aqua][row],.05)
        rail((side*8.16,-.25,-8),(side*8.16,-.25,8),.76,patina)
    for i in range(3):
        arc(S,(0,1.76,-13.26+i*.11),2.59-i*.12,.29,[night,patina,steel][i],0,pi)
    arc(L,(0,1.76,-12.98),2.361,.042,lamp,0,pi)
    box(S,(0,4.25,-13.59),(17.05,.48,1.55),night,.14)
    box(L,(0,4.25,-12.786),(16.51,.095,.043),aqua,.01)
    box(S,(-4.85,2.52,-13.05),(5.58,2.16,.48),night,.083)
    box(S,(-4.85,2.52,-12.78),(5.25,1.9,.14),'732f65',.083)
    text(L,(-4.84,2.854,-12.66),'ORCHID',4.64,'ff9dbf',slant=.08,depth=.005)
    text(L,(-4.84,1.994,-12.66),'C E N T R A L',3.48,paper,depth=.006)
    for side in sides:
        for j in range(12):
            disc(L,-7.26+j*.431,2.52+side*.85,-12.669,.042,.03,lemon,8)
    clock(actors,4.73,2.36,-12.82)
    for side in sides:
        box(S,(side*2.22,1.,-10.34),(.145,2.5,.145),night)
        box(S,(side*2.22,1.906,-10.34),(.42,1.016,.17),night,.065)
        for index,col in enumerate([ember,lemon,lime]):
            disc(L,side*2.22,2.195-index*.298,-10.245,.099,.05,col,12)
        for i in range(3):
            j=side*(4+2*i)
            box(S,(j,-5.12,-11.43),(1.966,10.2,3.36),steel,.068)
    # The second line is a distant moving monorail, separate from both hazards.
    for j in range(5):
        x=4.77*(j-2)
        box('Local',(x,0,0),(4.64,1.64,1.78),patina,.18)
        box('Local',(x,.8,0),(4.24,.18,1.54),paper,.08)
        for k in range(5):
            box('Local',(x+(k-2)*.79,.12,.898),(.642,.588,.066),lamp,.033)
        box('Local',(x,-.437,.903),(4.45,.102,.076),orchid,.014)
    moving(actors,'Local',(-30,3.92,-23.64),drift=[60,0,0],period=14,loop=True)
    truss((-45,1.88,-23.14),(45,1.88,-23.14),.99,ink)
    box(S,(0,2.92,-23.79),(90,.27,2.76),steel,.055)


def streets(rng,actors):
    for i in range(28):
        a=tau*i/28
        x,z=sin(a)*32,-cos(a)*32
        h=rng.uniform(2,17)
        if z>7: h=-3.2
        w=rng.uniform(4,7)
        paint=rng.choice(['4c4067','35476d','5b487b','41607e','774b75'])
        box(S,(x,h/2-9,z),(w,h+18,5.3),paint,.092)
        box(S,(x,h,z),(w+.24,.29,5.48),ink,.047)
        if i%3:
            box(S,(x,h+.63,z),(w*.63,1.23,3.12),paint,.13)
        if i%4==0:
            rod(S,(x,h,z),(x,h+4.6,z),.098,ink)
            flare_lamp(x,h+4.6,z,orchid)
        for k in range(7):
            for j in range(3):
                c=rng.choice([lamp,orchid,aqua,night,night,night])
                g=S if c==night else L
                if abs(z)>11:
                    panel(g,(x+(j-1)*w*.3,h-1.14-k*1.7,z-(1 if z>0 else -1)*2.668),(w*.164,.79,.039),c)
                if abs(x)>11:
                    panel(g,(x-(1 if x>0 else -1)*(w*.5+.015),h-1.14-k*1.7,z+(j-1)*1.4),(.04,.79,.94),c)
    for side in sides:
        for z in [-6.4,1.7,7.9]:
            x=side*11
            box(S,(x,-7.74,z),(5.9,14.85,5.45),'36415a',.23)
            for j in range(6):
                box(S,(x,-1-j*2.6,z),(6.16,.133,5.7),ink,.032)
                for k in range(3):
                    panel(L,(x-side*2.96,-1.99-j*2.6,z+(k-1)*1.73),(.046,1.1,1),[aqua,lamp,orchid][(j+k)%3])
            for j in range(2):
                drum(S,(x+j*1.31,.15,z),.6,.94,steel,16)
                drum(S,(x+j*1.31,.632,z),.57,.05,night,16)
            for i in range(3):
                x0=side*(8.82+.45*i)
                drum(S,(x0,-.042,z+.26*i),.334,.66,orchid,10,.91)
                for leaf in range(5):
                    a=leaf*2.4
                    oval(S,(x0+.23*cos(a),.45+.11*leaf,z+.27*sin(a)),(.136,.343,.108),
                         rng.choice([aqua,patina,'52a659']),-.71*cos(a),n=7)
    # Sink the offstage viaduct below the playing edge, leaving a narrow
    # visible expansion joint before the tunnel mouth on either side.
    for direction in sides:
        z=direction*23.28
        for side in sides:
            box(S,(side*.94,-.406,z),(.156,.136,27.1),steel,.016)
        box(S,(0,-.758,z),(3.84,.55,27.1),night,.035)
        for i in range(28):
            panel(S,(0,-.456,direction*(9.92+i*.53)),(3.6,.078,.22),'775468')
    for x in [-6.14,6.14]:
        truss((x,-1.98,-8.6),(x,-1.98,8.6),1.35,tile)
        for z in (-6,0,6):
            box(S,(x,-8,z),(1.19,13,1.08),tile,.098)
            box(S,(x,-2.05,z),(2.64,.57,2.72),ink,.082)
    for x in [-14.81,-12.23,12.23,14.81]:
        cable((x,3.47,-21),(x,3.12,7),1.36,.028,night,(aqua,orchid,lamp))
    box(S,(0,-12.2,0),(75,.3,76),night,.04)
    for j in range(4):
        panel(S,((j-1.5)*2.24,-12.0,0),(.084,.037,67),lemon)
    for k,color in enumerate([aqua,orchid,lemon]):
        name='Taxi'+str(k)
        box(name,(0,0,0),(1.41,.73,2.88),color,.15)
        box(name,(0,.52,0),(1.23,.58,1.68),night,.18)
        for s in sides:
            box(name,(s*.448,.13,1.416),(.31,.17,.084),paper,.04)
        moving(actors,name,((k-1)*2.24,-11.46,-31),period=7+k*.7,drift=[0,0,62],loop=True)


def build(solids):
    rng=Random(7231)
    actors=[]
    for obj in solids:
        g='Body'+str(obj['id'])
        x,y,z=obj['half']
        side=-1 if obj['center'][0]<0 else 1
        if obj['art']=='platform': platform(g,x,y,z,side,rng)
        elif obj['art']=='track': track(g,x,y,z)
        elif obj['art']=='bench': bench(g,x,y,z)
        elif obj['art']=='train':
            express(g,'Glow'+str(obj['id']),x,y,z,orchid if obj['id']==4 else patina)
            for s in sides:
                box('Rig'+str(obj['id']),(0,-.909,s*1.92),(2.22,.227,1.44),ink,.047)
    archway(actors)
    streets(rng,actors)
    return metadata('Orchid Central','Keep clear of the centre rails. A second express comes from behind.',
                    ['8470ac','9780bc','ffe6cf','a2d6ff','78aab2'],[-7,10,6],actors)
