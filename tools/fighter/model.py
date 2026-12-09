"""Original gumdrop fighters, with a pear-shaped body and seed eyes."""
from math import cos, exp, pi, sin, sqrt
from mesh import SuitMesh
from surface import skin_surface

TEAM, INK, CREAM = 0, 1, 6
COLORS = ['ff533f','361c36','ffda94','bd7a76','703d56','432c49','fff8df','e49b51',
          'fff8df','361c36','361c36','361c36','ffda94','ff533f','ff533f','ff533f']


def ease(value, lo, hi):
    t = max(0., min(1., (value-lo)/(hi-lo)))
    return t*t*(3-2*t)


def ellipsoid(x,y,z, rx,ry,rz):
    return (sqrt((x/rx)**2+(y/ry)**2+(z/rz)**2)-1)*min(rx,ry,rz)


def join(a, b, radius):
    weight = max(0., min(1., .5 + .5*(a-b)/radius))
    return a + (b-a)*weight - radius*weight*(1-weight), weight


def arm_axis(y):
    sweep = 1-ease(y,.99,1.28)
    return .264+.338*sweep, -.018-.052*sweep


def arm_field(x,y,z):
    ax, az = arm_axis(y)
    sleeve = ellipsoid(abs(x)-ax,y-.98,z-az,.124,.317,.123)
    mitt = ellipsoid(abs(x)-.602,y-.713,z+.083,.133,.125,.131)
    return join(sleeve,mitt,.046)[0]


def parts(x,y,z):
    crown = exp(-((y-1.45)/.235)**2)
    waist = exp(-((y-1.17)/.19)**2)
    belly = exp(-((y-.77)/.28)**2)
    trunk = ellipsoid(x-.022*crown, y-1.0, z+.066*crown+.054*belly,
                      .346+.110*crown-.038*waist+.049*belly, .701,
                      .269+.065*crown-.022*waist+.045*belly)
    arm = arm_field(x,y,z)
    leg = ellipsoid(abs(x)-.151,y-.398,z-.015,.154,.363,.151)
    foot = ellipsoid(abs(x)-.159,y-.121,z+.055,.128,.116,.154)
    leg, _ = join(leg,foot,.056)
    upper, arm_weight = join(trunk,arm,.047)
    distance, leg_weight = join(upper,leg,.060)
    return distance, arm_weight*(1-leg_weight), leg_weight


def field(x,y,z):
    return parts(x,y,z)[0]


def weights(x,y,z):
    _, arm, leg = parts(x,y,z)
    # The ankles must follow the legs even where the implicit hip blend reaches into the crotch.
    leg = 1 - (1-leg)*ease(y,.435,.51)
    side = 'left_' if x < 0 else 'right_'
    trunk = 1-arm-leg
    chest, head = ease(y,.84,1.04), ease(y,1.20,1.35)
    forearm, upper = ease(y,.73,.82), ease(y,.91,1.025)
    shin, thigh = ease(y,.115,.21), ease(y,.35,.47)
    influences = [('pelvis',trunk*(1-chest)), ('chest',trunk*chest*(1-head)), ('head',trunk*head),
                  (side+'hand',arm*(1-forearm)), (side+'forearm',arm*forearm*(1-upper)), (side+'upper_arm',arm*upper),
                  (side+'foot',leg*(1-shin)), (side+'shin',leg*shin*(1-thigh)), (side+'thigh',leg*thigh)]
    strongest = sorted(((name,w) for name,w in influences if w > .001),key=lambda item:-item[1])[:4]
    total = sum(w for _,w in strongest)
    return [(name,w/total) for name,w in strongest]


def surface_radius(origin, direction, distance=field, limit=.6):
    lo, hi = 0., limit
    for _ in range(21):
        r = (lo+hi)/2
        if distance(*(a+r*b for a,b in zip(origin,direction))) < 0:
            lo = r
        else:
            hi = r
    return (lo+hi)/2


def cuff(mesh, side):
    # Trace the actual mitten sections so the four kit markings follow the hand when it bends.
    sectors = 32
    rows = []
    for y in (.763,.773,.793,.803):
        ax, az = arm_axis(y)
        row = []
        for i in range(sectors):
            angle = 2*pi*i/sectors
            direction = (cos(angle),0,sin(angle))
            origin = (side*ax,y,az)
            # Intersect only the arm here: a ray toward the belly would otherwise
            # cross the opposite surface after traversing the gap under the arm.
            r = surface_radius(origin,direction,arm_field,.18)+.002
            point = (origin[0]+r*direction[0],y,az+r*direction[2])
            row.append(len(mesh.points))
            mesh.points.append((point,weights(*point)))
        rows.append(row)
    for j,(lower,upper) in enumerate(zip(rows,rows[1:])):
        for i in range(sectors):
            n = (i+1)%sectors
            paint = 12+i*4//sectors if j==1 else INK
            mesh.faces.extend([((lower[i],upper[i],lower[n]),paint),((lower[n],upper[i],upper[n]),paint)])


def build(light=False):
    mesh = SuitMesh()
    skin_surface(mesh,field,weights,step=.060 if light else .04)
    for side in (-1,1):
        cuff(mesh,side)
        x, y = .020+side*.107, 1.46+side*.007
        front = -surface_radius((x,y,0),(0,0,-1))
        eye_start = len(mesh.points)
        mesh.oval((x,y,front+.003),(.043,.051,.018),'head',INK,16 if light else 24)
        glint_start = len(mesh.points)
        mesh.oval((x-.012,y+.016,front-.013),(.010,.012,.004),'head',CREAM,10 if light else 16)
        for i in range(eye_start, len(mesh.points)):
            (px,py,_), _ = mesh.points[i]
            # Flatten the original eye into a shallow arc and tuck its glint inside the head.
            lid_y = y-.006 + .12*(py-y) + .006*((px-x)/.043)**2
            mesh.eye_deltas[i] = (0., lid_y-py, .042 if i >= glint_start else 0.)
    # Sculpt with open armpits so the forearms stay free, then bring the mitts
    # toward the physical palms in bind space. The sewn shoulder stays in place.
    for i, ((x,y,z), influences) in enumerate(mesh.points):
        arm_weight = sum(w for name,w in influences if name.endswith(('upper_arm','forearm','hand')))
        sculpt_x, _ = arm_axis(y)
        bind_x = .264 + .163*(1-ease(y,.82,1.30))
        displacement = (sculpt_x-bind_x)*arm_weight
        mesh.points[i] = ((x-displacement if x>0 else x+displacement,y,z),influences)
    return mesh
