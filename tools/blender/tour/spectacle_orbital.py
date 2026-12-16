"""Orbital Dock. Freight capsules detach above the gas giant Mirabelle."""
from mathutils import Matrix
from spectacle_common import *

INK, IRON, INDIGO, WHITE = '1b1836','454563','61688f','ecf2ff'
ORANGE, GOLD, MINT, CYAN = 'fc643d','ffc53f','00c8c3','6effff'


def docking_ring(b):
    x,y,z,g=b.x,b.y,b.z,b.g
    box(g,(0,0,0),(x*2,y*2,z*2),INK,.17)
    box(g,(0,.184,0),(x*2-.04,.198,z*2-.04),'6c77a7',.09)
    for side in SIDES:
        for other in SIDES:
            box(g,(x*side*.809,.276,z*other*.809),(1.42,.045,1.42),'97a4c1',.02)
            box(g,((x-.38)*side,-.023,(z-.056)*other),(.45,.36,.064),IRON,.015)
            for k in range(6):
                box(g,((x-.3-.111*k)*side,.301,(z-.31)*other),(.066,.018,.414),INK,0,.4)
                box(b.glow,((x-.04)*side,-.068,other*(z-.32-k*.32)),(.071,.077,.196),CYAN,.016)
            drum(g,(3.26*side,.289,3.25*other),.29,.038,IRON)
            drum(g,(3.26*side,.307,3.25*other),.22,.023,INK,8)
            drum(b.glow,(3.26*side,.319,3.25*other),.095,.011,ORANGE,8)
    layered_disk(g,0,.286,0,[(3.984,INK),(3.82,INDIGO),(3.39,'212948'),(3.245,'424e75'),(2.97,'515e89')],64)
    for i in range(32):
        a=i*tau/32
        ring(g,(0,.305,0),3.635,.274,WHITE if i%4 else ORANGE,a+.022,.153,5)
        box(g,(2.77*cos(a),.31,2.77*sin(a)),(.236,.01,.045),'91a3c9',0,-a)
    for i in range(16):
        a=i*tau/16
        box(g,(2.09*cos(a),.311,2.09*sin(a)),(1.55,.005,.025),'313b60',0,-a)
        ring(b.glow,(0,.31,0),3.322,.052,CYAN,a+.038,tau/16-.08,6)
        if i%4==0:
            ring(g,(0,.313,0),2.453,.16,ORANGE,a-.41,.82,12)
    ring(g,(0,.317,0),1.37,.05,'899bc4')
    ring(g,(0,.318,0),1.19,.215,INK)
    ring(b.glow,(0,.319,0),1.18,.052,CYAN)
    drum(g,(0,.315,0),.965,.012,'32385a',12)
    # Marked alignment arrows turn with the collider, so rotation is visible
    # even to a player looking only at the centre of the ring.
    for i in range(3):
        a=i*tau/3+.3
        u=Vector((cos(a),0,sin(a)))
        v=Vector((-sin(a),0,cos(a)))
        p=up*.326+u*1.86
        line(g,p+v*.24,p-v*.16+u*.21,.122,WHITE)
        line(g,p+v*.24,p-v*.16-u*.21,.122,WHITE)
    text(g,(0,.331,0),'07',1.134,WHITE,floor=True,slant=.15)
    for r,h,c in [(3.795,-.29,IRON),(3.372,-.555,INK),(3.16,-.83,INDIGO),(2.974,-1.08,INK),(2.536,-1.36,IRON)]:
        drum(b.rig,(0,h,0),r,.3,c,48)
    for i in range(16):
        a=i*tau/16
        box(b.rig,(2.61*cos(a),-.94,2.61*sin(a)),(1.06,.75,.55),INDIGO,.07,-a)
        box(b.glow,(3.157*cos(a),-.91,3.157*sin(a)),(.056,.265,.401),MINT,.015,-a)
    drum(b.rig,(0,-2,0),1.31,1.24,INK,36)
    drum(b.glow,(0,-1.85,0),1.337,.15,CYAN,36)


def shuttle(b,side):
    x,y,z,g=b.x,b.y,b.z,b.g
    box(g,(0,-.047,0),(2*x,.506,2*z),INK,.161)
    box(g,(0,.2,0),(2*x-.034,.19,2*z-.048),WHITE,.082)
    perimeter(g,x,y+.006,z,.144,.067,'8893b4')
    for i in [-1,0,1]:
        line(g,(i*1.49,.301,-z+.19),(i*1.49,.301,z-.19),.019,'acbad2')
    for k in range(6):
        box(g,(0,.302,-3.35+k*1.33),(2*x-.39,.004,.015),'aab9d2',0)
    for s in SIDES:
        for j in range(10):
            box(g,(x*s,-.048,-z+.656+.827*j),(.042,.255,.587),INDIGO,.017)
            if j%3==2:
                box(b.glow,(x*s,-.048,-z+.656+.827*j),(.06,.075,.435),CYAN,.015)
            box(g,((x-.49)*s,.31,-z+.645+.835*j),(.38,.013,.214),ORANGE if side<0 else MINT,0,s*.45)
        box(g,(s*1.384,.298,1.7),(.94,.016,2.9),IRON,.008)
        for i in range(16):
            box(g,(s*1.384,.309,.439+i*.168),(.818,.013,.084),INDIGO,0)
        # The nozzle skirts sit below the handholds. Concentric bands mimic
        # hot ceramic liners without adding false platforms above the roof.
        for i,(r,d,c) in enumerate([(.962,3.2,INDIGO),(.91,3.5,ORANGE),(.94,3.68,IRON),
                                     (.87,3.82,INK),(.73,3.98,CYAN),(.572,4.11,WHITE)]):
            disc(b.glow if i>=4 else b.rig,s*1.24,-.83,d,r,.245,c,24)
        disc(b.rig,s*1.24,-.83,.868,.927,4.76,IRON,24)
        disc(b.rig,s*1.24,-.83,-2.475,.91,2.02,INDIGO,24)
    box(b.rig,(0,-.74,-3.26),(4.2,1.1,1.73),'d1d6ef',.32)
    box(b.rig,(0,-.64,-4.11),(3.62,.46,.27),INK,.09)
    for j in range(6):
        box(b.glow,(-1.39+j*.552,-.565,-4.25),(.405,.206,.039),CYAN,.012)
    box(g,(0,.308,-2.43),(3.22,.015,1.66),INK,.008)
    text(g,(0,.32,-2.41),'E A S T' if side>0 else 'W E S T',2.65,WHITE,floor=True)
    for j in range(4):
        box(g,(0,.312,-1.228+j*.232),(1.01,.011,.102),ORANGE if side<0 else MINT,0)


def giant():
    # Banded ellipsoid with a tilted family of emissive dust rings.
    at=Vector((-11.8,2.1,-32.))
    radius=8.56
    tilt=Matrix.Rotation(.235,3,'Z')
    palette=['7a3d7a','ad517d','f08c69','e66358','fa9863','ffc882','ffebaa','ed865b',
             'f6845b','ffd59d','ff9167','ea6c58','c95b6a','ff9367','ffcd92','bf5574']
    for i in range(32):
        points=[]
        for j in range(49):
            a=tau*j/48
            for k in [0,1]:
                y=pi*((i+k)/32-.5)
                y+=.026*sin(a*4+7*y)*cos(y)
                points.append(at+tilt@Vector((cos(a)*cos(y),sin(y),sin(a)*cos(y)))*radius)
        add(SET,points,[(j,j+1,j+3,j+2) for j in range(0,96,2)],palette[i//2])
    # A distant ring shines through its dark side as the camera orbits.
    slope=Matrix.Rotation(-.29,3,'Z')@Matrix.Rotation(.175,3,'X')
    for r,width,c in [(9.3,.13,'e590f6'),(9.88,.64,'d28ce6'),(10.62,.27,'ffd3af'),
                      (11.32,.66,'ffe8b1'),(11.82,.035,'ef93e9'),(12.43,.225,'c173d2')]:
        pts=[]
        for i in range(121):
            a=tau*i/120
            for t in (r,r+width):
                pts.append(at+slope@Vector((t*cos(a),0,t*sin(a))))
        faces=[(k,k+2,k+3,k+1) for k in range(0,240,2)]
        add(LAMP,pts,faces+[tuple(reversed(f)) for f in faces],c)


def satellite():
    g='Satellite'
    rod(g,(0,-.85,0),(0,.85,0),.68,'f3c45c',12)
    rod(g,(0,-.45,0),(0,.44,0),.73,WHITE,12)
    drum(g,(0,1.09,0),.23,.45,IRON)
    rod(g,(0,1.31,0),(0,1.71,.21),.19,WHITE,20,4.)
    for s in SIDES:
        box(g,(2.11*s,0,0),(3.85,.12,.12),GOLD)
        box(g,(2.721*s,0,0),(3.13,.13,1.65),ORANGE,.044)
        for i in range(4):
            for j in SIDES:
                box(g,((1.59+i*.75)*s,.057,.4*j),(.682,.08,.741),'4050bd')
                box(g,((1.59+i*.75)*s,-.057,.4*j),(.682,.08,.741),'4858aa')


def build():
    s=Stage('orbital-dock','Follow the arrows. The ring spins as the shuttle bays separate.',
            ['170f3a','514181','ffe2c7','949aff','563979'],[-9,11,11])
    docking_ring(s.body[1])
    for b in list(s.body.values())[1:]:
        if b.art=='shuttle':
            shuttle(b,1 if b.center[0]>0 else -1)
        else:
            box(b.g,(0,0,0),(2*b.x,2*b.y,2*b.z),IRON,.079)
            for i in range(8):
                box(b.g,(0,.3,-.72+.202*i),(1.67,.019,.138),'94a4ce',.007)
            for a in SIDES:
                box(b.glow,(a*.89,.301,0),(.066,.026,1.644),GOLD,.012)
    giant()
    satellite()
    for i,p in enumerate([(2,2.65,-17),(-25,4,-10),(17,7,9),(-13,-6,21)]):
        s.actor('Satellite',p,spin=[.082,.13,.044],drift=[3,.78,-.36],period=10+i*1.47)
    rng=s.rng
    for i in range(335):
        a=rng.random()*tau
        d=rng.uniform(29,51)
        pt=(cos(a)*d,rng.uniform(-16.,22.),sin(a)*d)
        r=rng.choice([.028,.045,.042,.085])
        if i%12==0:
            star(LAMP,pt,r*4,'d8f9ff',4,.217)
        else:
            oval(LAMP,pt,(r,r,r),rng.choice([WHITE,GOLD,CYAN,'ab97ff']),n=6)
    for i in range(45):
        a=rng.random()*tau
        d=rng.uniform(20,41)
        r=rng.uniform(.3,2.1)
        p=Vector((cos(a)*d,rng.uniform(-15,-6),sin(a)*d))
        oval(SET,p,(r,r*.77,r*.91),'61578a',a,n=8)
        for j in range(3):
            oval(SET,p+Vector((rng.uniform(-.6,.6),rng.uniform(-.5,.5),.62))*r,
                 (r*.32,r*.31,r*.24),'55496d',n=6)
    for j in range(5):
        rod('FreightTrail',(-1.6*j,.32*j,0),(-1.6*j-.84,.32*j,0),.029, ['8eeeff',WHITE][j%2],6,.07)
    for j in range(3):
        s.actor('FreightTrail',[-45,1+j*3.34,-26-9*j],drift=[100,5,0],loop=True,period=6.2+2.16*j,glow=True)
    for i in range(21):
        a=i*tau/21
        b=(i+1)*tau/21
        p=(39*cos(a),-11+14*cos(a),39*sin(a))
        q=(39*cos(b),-11+14*cos(b),39*sin(b))
        rod(SET,p,q,.64,INDIGO)
        for t in [.3,.69]:
            pp=Vector(p).lerp(Vector(q),t)
            box(SET,pp,(2.2,2.1,1.76),IRON,.19)
            box(LAMP,pp,(2.23,.19,1.79),MINT,.04)
    return s
