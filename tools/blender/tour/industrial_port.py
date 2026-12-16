"""Pelican Pier. Enamel cargo slings, citrus cranes, a turquoise working harbour."""
from industrial_shapes import *

orange='eb542c'
saffron='ffa51c'
sun='ffe368'
denim='26557b'
dock='266b82'
foam='b5f4e2'
sea='0cafbd'
sky='70cddd'
chalk='f4efd1'
red='ce3d39'


def gangway(g,x,y,z,index):
    box(g,(0,-.045,0),(x*2,.51,z*2),denim,.051)
    sections=round(2*x/.85)
    for i in range(sections):
        w=2*x/sections
        box(g,((i-(sections-1)*.5)*w,y-.04,0),(w-.017,.084,2*z-.048),
            ['5c98a3','659ca5','6399a5','6498a1'][i%4],.017)
    for s in sides:
        for i in range(sections):
            w=2*x/sections
            bolt(g,(i-(sections-1)*.5)*w,.309,s*(z-.456),denim)
        box(g,(0,.135,s*(z-.045)),(x*2,.33,.112),saffron,.027)
        stripe_z=.265 if z>1 else .16
        striped_edge(g,0,.313,s*(z-stripe_z),2*x-.18,.233 if z>1 else .156,ink,saffron,.492,False)
        for i in range(int(x*2)):
            panel(g,(i-(int(x*2)-1)/2,-.116,s*z),(.44,.108,.054),steel)
    if index==1:
        # Two continuous tracks line up with the real load paths. The deck
        # remains readable even while the moving boxes are offscreen.
        for side in sides:
            x0=side*2.5
            for s in sides:
                panel(g,(x0+s*1.18,.308,0),(.067,.009,2*z-.82),paper)
                for i in range(9):
                    panel(g,(x0+s*.973,.308,(i-4)*.59),(.125,.009,.085),paper)
                for v in [-1,1]:
                    box(g,(x0+.32*s,.311,v*2.05),(.697,.012,.125),sun,0,s*v*.603)
            ring(g,(x0,.325,0),.78,.065,foam,segments=44)
            ring(g,(x0,.324,0),.915,.042,foam,segments=44)
            floor_label(g,(x0,.319,0),'A' if side<0 else 'B',.734)
            floor_label(g,(side*4.94,.322,1.77),'LIFT',1.577,sun)
            for j in range(3):
                panel(g,(side*(4.38+j*.49),.309,-1.806),(.258,.008,.722),denim,.33)
        panel(g,(0,.313,0),(1.453,.014,2*z-.8),dock)
        for i in range(14):
            panel(g,(0,.322,(i-6.5)*.375),(1.088,.009,.161),denim)
    elif index in (2,3):
        ring(g,(0,.318,0),.932,.093,lemon)
        floor_label(g,(0,.318,0),'07' if index==2 else '08',1.19)
        for s in sides:
            panel(g,(s*1.294,.315,0),(.058,.009,2*z-.92),paper)
    else:
        for i in range(sections):
            panel(g,((i-(sections-1)*.5)*w,.311,0),(.323,.011,z*.59),ink)


def container(g,glow,rig,x,y,z,index):
    coat,trim=(orange,'ac382e') if index==4 else ('78ce92','096968')
    box(g,(0,0,0),(x*2-.056,y*2-.102,z*2-.055),coat,.051)
    for s in sides:
        for j in range(10):
            box(g,(x*s,-.018,(j-4.5)*.223),(.043,1.21,.092),trim,.018)
        for i in sides:
            box(g,(s*(x-.073),0,i*(z-.066)),(.137,1.38,.138),trim,.022)
            box(g,(s*(x-.073),y*.86,i*(z-.066)),(.154,.142,.147),lemon,.028)
        for k in range(6):
            box(g,((k-2.5)*.277,-.034,z*s),(.095,1.146,.044),trim,.014)
        box(g,(0,.051,s*(z+.022)),(1.12,.529,.047),paper,.013)
        box(g,(0,.612,s*z),(x*1.79,.096,.069),ink,.021)
        for q in sides:
            disc(glow,q*.743,.572,s*(z+.022),.059,.034,'fffcc1',9)
        box(g,(x*.914*s,0,0),(.136,1.4,z*2),lemon,.016)
        for k in range(7):
            panel(g,(x*.914*s,.703,(k-3)*.33),(.124,.017,.155),ink,.46)
    text(g,(0,.046,z+.048),'P • '+('07' if index==4 else '08'),.926,trim,depth=.001)
    # The sling and trolley move with their own container but do not enlarge
    # the grabbable volume. Four narrow wires preserve visibility on passes.
    for sx in sides:
        for sz in sides:
            a=(sx*(x-.13),y,sz*(z-.161))
            b=(sx*.12,y+1.37,sz*.129)
            rod(rig,a,b,.032,ink,7)
            rod(rig,b,(sx*.114,8.93,sz*.129),.023,denim,6)
    box(rig,(0,y+1.405,0),(.446,.357,.443),lemon,.062)
    disc(rig,0,y+1.39,.216,.119,.083,ink,14)
    box(rig,(0,8.88,0),(1.09,.532,1.348),red,.09)
    for s in sides:
        box(rig,(s*.456,9.212,0),(.136,.498,.809),ink,.056)


def pedestal(x,z,h):
    for side in sides:
        for s in sides:
            rod(S,(x+side*1.08,-8,z+s*1.19),(x+side*.66,h,z+s*.722),.20,orange,9)
            rod(S,(x+side*.88,-4,z+s*.96),(x-side*.66,h,z+s*.722),.115,red,9)
    box(S,(x,h,z),(2.3,.455,2.4),saffron,.086)
    rail((x-1.15,h+.221,z+1.06),(x+1.15,h+.221,z+1.06),.705,ink)
    drum(S,(x,h+.36,z),.854,.324,ink,18)
    box(S,(x-.41,h+1.12,z),(.943,1.193,1.16),orange,.124)
    box(S,(x-.41,h+1.262,z+.576),(.79,.626,.108),'316288',.057)
    box(S,(x-.41,h+1.763,z),(1.135,.096,1.227),paper,.031)
    for side in sides:
        rod(S,(x+.416,h+.428,z+side*.288),(x,h+3.92,z+side*.176),.133,red)
        rod(S,(x-1.07,h+.428,z+side*.288),(x,h+3.92,z+side*.176),.127,orange)
    flare_lamp(x,h+3.92,z,'ff6d38',red)


def sea_crane(actors):
    for s in sides:
        truss((-4.,.18,s*.436),(8.1,.18,s*.436),.862,saffron,1.19,.083,'Boom')
        rod('Boom',(0,2.76,s*.279),(7.92,1.04,s*.40),.033,ink)
        rod('Boom',(0,2.76,s*.279),(-3.92,1.04,s*.40),.033,ink)
    box('Boom',(-3.1,-.17,0),(1.696,.728,1.123),denim,.032)
    for s in sides:
        rod('Boom',(6.61,0,s*.281),(6.61,-3.01,s*.281),.033,ink)
    box('Boom',(6.61,-3.14,0),(.48,.428,.761),orange,.042)
    arc('Boom',(6.624,-3.53,.031),.266,.103,ink,pi*.63,pi*1.64,18)
    for x,z,h in [(-13.51,-12.71,2.521),(7.16,-22.21,3.76),(-22.08,.35,1.64)]:
        pedestal(x,z,h)
        moving(actors,'Boom',(x,h+1.29,z),spin=[0,.094*(1 if x<0 else -1),0])
    for s in sides:
        for z in [-15.,-8.2,6.3]:
            x=s*8.98
            box(S,(x,-5.99,z),(1.986,3.76,2.46),denim,.077)
            for sz in sides:
                box(S,(x,3.019,z+sz*.622),(.611,14.77,.355),orange,.058)
            truss((x,-3.66,z-.633),(x,-3.66,z+.633),13.473,red,2.5,.078)
            box(S,(x,5.46,z),(1.07,1.55,2.25),saffron,.07)
            box(S,(x,5.627,z+.868),(1.19,.48,.69),'3f7a94',.055)
            for j in range(12):
                box(S,(x+.184*s,-2.5+j*.638,z),(.222,.071,1.196),paper,.013)
            flare_lamp(x,10.41,z,'ff7f3a')
        truss((-9,10.16,s*6.3),(9,10.16,s*6.3),1.29,orange,1.7,.113)
        box(S,(s*2.5,10.37,-10),(.68,.26,33.238),saffron,.042)
        for q in sides:
            truss((s*2.5+q*.276,10.48,-26.57),(s*2.5+q*.276,10.48,6.58),.82,orange,1.48,.065)
        for z in [-1.89,1.92]:
            box(S,(5.46*s,-4.32,z),(1.18,7.48,.803),denim,.048)
            box(S,(5.46*s,-.98,z),(2.0,.79,1.34),orange,.058)
            rod(S,(s*4.78,-4.2,z),(s*5.04,-.829,-z),.14,saffron)
        truss((-6.037,-1.82,s*2.83),(6.037,-1.82,s*2.83),1.01,denim,1.85,.09)
    for z in [-15.,-8.2,6.3]:
        box(S,(0,10.02,z),(18.94,.482,1.25),red,.064)


def harbour(rng,actors):
    box(S,(0,-8.41,0),(156,.37,148),sea,0)
    for i in range(200):
        x,z=rng.uniform(-36,36),rng.uniform(-33,30)
        panel(S,(x,-8.2,z),(rng.uniform(.48,3.8),.017,rng.uniform(.059,.26)),
              rng.choice(['069aa8',sky,foam,'62d2ce']),rng.uniform(-.16,.16))
    for i in range(20):
        a=tau*i/20
        x,z=52*cos(a),51*sin(a)
        r=rng.uniform(7,14)
        y=rng.uniform(-4,8)
        oval(S,(x,-8,z),(r,y+11,r*.7),rng.choice(['5db7a6','519fb0','5baaa3']),n=13)
    for side in sides:
        x=side*16.
        box(S,(x,-5.87,0),(11.78,4.21,35.9),denim,.1)
        for j in range(9):
            z=(j-4)*3.862
            for k in range(3):
                layers=rng.randint(1,4) if z<.4 else rng.randint(1,2)
                for i in range(layers):
                    c=rng.choice([orange,red,'2f7f86','6eb6a2','e78a57',lemon,'296895'])
                    p=x+3.159*(k-1)
                    y=-2.785+i*1.899
                    box(S,(p,y,z),(3.07,1.82,3.722),c,.068)
                    for edge in sides:
                        box(S,(p+edge*1.392,y,z+1.854),(.098,1.737,.066),paper,.019)
                        box(S,(p-1.525*side,y+edge*.756,z),(.057,.103,3.688),ink,.015)
                    for rib in range(5):
                        panel(S,(p-side*1.54,y,z+(rib-2)*.616),(.041,1.434,.125),denim)
                    if i==layers-1 and j%2:
                        panel(S,(p-side*1.556,y+.168,z),(.051,.836,1.37),paper)
        for j in range(9):
            z=(j-4)*4.2
            drum(S,(side*9.84,-6.36,z),.448,4.05,ink,12)
            drum(S,(side*9.84,-4.3,z),.484,.36,lemon,12)
    box(S,(0,-4.98,-29.11),(29.1,6.24,4.85),dock,.26)
    for j in range(8):
        for i in range(rng.randint(1,3)):
            x=(j-3.5)*3.23
            y=i*1.885-1.05
            box(S,(x,y,-29.125),(3.16,1.85,4.55),
                rng.choice([saffron,denim,'a63946',red,'319879']),.092)
            for k in range(5):
                panel(S,(x+(k-2)*.561,y,-26.832),(.128,1.413,.04),ink)
    # This tug traces an outside channel. Its cabin, wake and glints stay
    # together as a single actor throughout the loop.
    box('Tug',(0,.06,0),(5.19,1.02,2.27),red,.32)
    box('Tug',(0,.527,0),(5.46,.25,2.48),ink,.11)
    box('Tug',(-.17,1.205,0),(2.004,1.412,1.686),paper,.13)
    box('Tug',(-.17,1.528,0),(2.052,.487,1.75),denim,.066)
    box('Tug',(-.17,1.885,0),(2.227,.175,1.98),saffron,.044)
    drum('Tug',(-1.73,1.42,0),.358,1.84,ink)
    drum('Tug',(-1.73,2.12,0),.368,.261,paper)
    for s in sides:
        for i in range(5):
            oval('Tug',(-2.6-i*.79,.023,s*(1.13+i*.161)),(.66,.074,.23),foam,n=7)
    moving(actors,'Tug',(-20,-8.21,-19.1),drift=[40,.05,0],period=25,loop=True)
    birds('Gull')
    for i in range(6):
        moving(actors,'Gull',(-4.62+i*1.65,4.13+(i%3)*.48,-15.34+(i%2)*2.15),
               drift=[6.3,.31+i*.11,.57],period=14+i*1.49)


def port_sign():
    # The service building is behind both platforms and outside both sling lanes.
    box(S,(-6.34,-4.78,-10.76),(4.7,5.61,4.02),denim,.113)
    for side in sides:
        x=-6.34+side*1.88
        box(S,(x,-.59,-9.65),(.164,6.18,.193),ink,.022)
    box(S,(-6.34,1.76,-9.605),(4.72,2.36,.21),denim,.088)
    box(S,(-6.34,1.76,-9.468),(4.48,2.14,.089),chalk,.049)
    text(S,(-6.34,2.09,-9.405),'PELICAN',4.05,denim,slant=.11,depth=.001)
    text(S,(-6.34,1.16,-9.405),'P I E R    0 8',3.19,orange,depth=.001)
    for k in sides:
        flare_lamp(-6.34+k*1.842,2.949,-9.578,lemon)
    x,y,z=-6.32,3.28,-9.48
    oval(S,(x,y,z),(.68,.41,.173),paper,n=15)
    oval(S,(x-.207,y-.018,z+.152),(.499,.244,.073),sky,.16,n=15)
    rod(S,(x+.452,y+.056,z),(x+.488,y+.678,z),.161,paper,12)
    disc(S,x+.45,y+.706,z,.274,.252,paper,20)
    disc(S,x+.465,y+.773,z+.132,.061,.022,ink,12)
    face(S,[(x+.56,y+.764),(x+1.54,y+.709),(x+.653,y+.362)],z+.156,saffron)
    # No non-colliding lip props overhang the moving platform.
    for s in sides:
        for z in [-4.24,-6.31]:
            drum(S,(s*4.96,-4.7,s*z),.275,7.37,denim,12)
            drum(S,(s*4.96,-1.07,s*z),.333,.374,saffron,12)


def build(solids):
    rng=Random(330)
    actors=[]
    for obj in solids:
        g='Body'+str(obj['id'])
        x,y,z=obj['half']
        if obj['art']=='hook-load':
            container(g,'Glow'+str(obj['id']),'Rig'+str(obj['id']),x,y,z,obj['id'])
        else:
            gangway(g,x,y,z,obj['id'])
    harbour(rng,actors)
    sea_crane(actors)
    port_sign()
    return metadata('Pelican Pier','Leave the two striped cargo lanes. The west platform tilts away.',
                    ['67cdeb','8acfe4','ffe7b5','9ce4f2','4e899b'],[-7,11,5],actors)
