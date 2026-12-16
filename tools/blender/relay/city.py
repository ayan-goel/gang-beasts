"""The neighbourhood. Static blocks share a mesh, moving groups have local origins."""
from random import Random
from geometry import *

rng = Random(778)
pick = rng.choice
iron,shade,brass,coral,cream = '393552','292444','ff9f45','ee5444','fff0bc'


def cables(a,b,sag=1.4,lamps=False):
    def point(t):
        return Vector(a).lerp(Vector(b),t) - up*(4*t*(1-t)*sag)
    curve('Wires',[point(i/20) for i in range(21)],.026,shade)
    if lamps:
        for i in range(1,15):
            p = point(i/15)
            rod('Wires',p,p-up*.17,.024,iron)
            oval('Lights',p-up*.23,(.084,.115,.084),pick(['ffd887','fff8b3','ff7654']),n=8)


def tank(x,z,y,r=1.5):
    for sx in [-1,1]:
        for sz in [-1,1]:
            rod('Tanks',(x+sx*r*.81,y,z+sz*r*.81),(x+sx*r*.57,y+2,z+sz*r*.57),.085,iron)
            rod('Tanks',(x+sx*r*.71,y,z+sz*r*.71),(x-sx*r*.6,y+1.7,z+sz*r*.6),.04,iron)
    drum('Tanks',(x,y+1.9,z),r*1.16,.18,shade,24)
    drum('Tanks',(x,y+3.15,z),r,2.5,'b95b46',24)
    for n in range(24):
        a=2*pi*n/24
        box('Tanks',(x+r*.996*cos(a),y+3.13,z+r*.996*sin(a)),(.035,2.4,r*.235),pick(['cc6644','df8250','c46a43']),0,-a)
    for h in [2,2.5,3.7,4.33]:
        drum('Tanks',(x,y+h,z),r*1.035,.09,iron,24)
    drum('Tanks',(x,y+4.8,z),r*1.18,.86,'47516a',24,.09)
    for s in [-1,1]:
        rod('Tanks',(x+s*.25,y,z+r+.18),(x+s*.25,y+4.7,z+r+.18),.035,brass)
    for i in range(14):
        rod('Tanks',(x-.25,y+.16+i*.34,z+r+.18),(x+.25,y+.16+i*.34,z+r+.18),.03,cream)


def tower(x,y,z,width=1.5,height=8):
    for i in range(4):
        for j in [-1,1]:
            a=width*(1-i*.18)
            b=width*(1-(i+1)*.18)
            y0=y+i*height/4
            y1=y0+height/4
            for k in [-1,1]:
                rod('Mast',(x+j*a,y0,z+k*a),(x+j*b,y1,z+k*b),.065,coral if i%2==0 else cream)
                rod('Mast',(x+j*a,y0,z+k*a),(x-j*b,y1,z+k*b),.038,iron)
                rod('Mast',(x+j*a,y0,z+k*a),(x+j*b,y1,z-k*b),.038,iron)
        box('Mast',(x,y1,z),(b*2.3,.14,b*2.3),coral)
    rod('Mast',(x,y+height,z),(x,y+height+2,z),.08,iron)
    oval('Lights',(x,y+height+2,z),(.16,.2,.16),'ff4939')
    for i in range(3):
        rod('Mast',(x-.95,y+height+i*.45,z),(x+.95,y+height+i*.45,z),.05,cream)


def district():
    # Stagger depth and height so a camera orbit reveals different silhouettes.
    for layer,(radius,count) in enumerate([(27,17),(48,30),(76,42)]):
        for i in range(count):
            a=2*pi*i/count
            r=radius+rng.uniform(-2,2)
            x,z=round(r*sin(a),2),round(-r*cos(a),2)
            w,d=rng.uniform(5,8.7),rng.uniform(5,8.7)
            h=rng.uniform(-6,3)+layer*rng.uniform(1,7)
            if abs(x)<15 and z<0: h=min(h,-4 if layer==0 else 2.2)
            if 0<x<26 and z<-16: h=min(h,.8)
            group = 'City' if layer==0 else 'Distant'
            col = pick(['945572','985d75','b17070','735979','525472','5a7289','c27d68'])
            box(group,(x,h/2-13,z),(w,26+h,d),col,.05 if layer==0 else 0)
            box(group,(x,h,z),(w+.3,.32,d+.3),iron,.025 if layer==0 else 0)
            if i%3:
                box(group,(x-.6,h+.6,z),(w*.46,1.2,d*.58),pick([iron,col]),.04 if layer==0 else 0)
            for row in range(6 if layer==0 else 5):
                for col_i in range(4):
                    lit = rng.random() < .32
                    color=pick(['ffe497','ffc473','ff9875']) if lit else pick(['383859','4b4162','665476'])
                    face = 'WindowLight' if lit else group
                    if abs(z)>abs(x)*.42:
                        box(face,(x+(col_i-1.5)*w*.217,h-1.25-row*2.3,z-(d/2+.01)*(1 if z>0 else -1)),(w*.13,1.1,.036),color,0)
                    if abs(x)>abs(z)*.42:
                        box(face,(x-(w/2+.01)*(1 if x>0 else -1),h-1.25-row*2.3,z+(col_i-1.5)*d*.217),(.036,1.1,d*.13),color,0)
            if layer==0 and i in [2,5,7,11,15]: tank(x,z,h+.2)
            if layer==1 and i in [1,4,10,18,26]: tower(x,h,z,1,6)
    # A curved elevated line in the middle distance gives the skyline a moving horizon.
    for z in (-18.,18.):
        for x in range(-40,41,8):
            box('Viaduct',(x,-14.25,z),(1.05,23,1.08),'4a425f',.09)
            box('Viaduct',(x,-3.35,z),(1.5,1.,3.),'604560',.06)
        for y,w,c in [(-2.92,2.6,iron),(-2.49,2.9,'8b606b'),(-2.28,2.55,shade)]:
            box('Viaduct',(0,y,z),(92,.38,w),c,.04)
        for x in range(-42,43,3):
            box('Viaduct',(x,-1.6,z+1.38),(.065,1.4,.065),iron,0)
        for y in [-1.75,-1.1]:
            box('Viaduct',(0,y,z+1.38),(92,.052,.06),iron,0)
    for i in range(4):
        x=(i-1.5)*5.8
        box('Train',(x,0,0),(5.67,1.74,1.86),'f06b48',.23)
        box('Train',(x,.78,0),(5.25,.27,1.76),'f6dca2',.09)
        for side in [-1,1]:
            box('Train',(x,-.33,.93*side),(5.58,.12,.018),cream,0)
            for j in range(6):
                box('Train',(x+(j-2.5)*.84,.22,.934*side),(.67,.65,.035),pick(['ffdf8a',cream,'3d3b58']),.02)
    for i in range(3):
        x=-4+i*4
        box('Traffic',(x,0,0),(2.1,.6,1.),[coral,brass,'43c5ca'][i],.12)
        box('Traffic',(x,.35,0),(1.1,.48,.94),shade,.1)
        for z in [-.31,.31]: box('Traffic',(x+1,.06,z),(.15,.16,.21),cream,.03)
    for x in (-15,15):
        box('Viaduct',(x,-8,0),(4,.43,56),iron,.05)
        for z in range(-25,26,3):
            box('Viaduct',(x,-7.78,z),(.12,.012,1.2),cream,0)
    # Crane jib rotates around its own bearing, independently of the tower.
    for i in range(12):
        x=i*1.43-4
        for side in [-1,1]:
            rod('Jib',(x,0,.4*side),(x+1.43,.8,.4*side),.048,brass)
            rod('Jib',(x,.8,.4*side),(x+1.43,0,.4*side),.048,brass)
    for y in [0,.8]: box('Jib',(4.5,y,0),(17.5,.11,1.),brass,.025)
    box('Jib',(-3.4,-.45,0),(1.6,1.,1.4),iron,.1)
    rod('Jib',(10,0,0),(10,-4.4,0),.04,shade)
    box('Jib',(10,-4.6,0),(.44,.55,.45),brass,.07)
    tower(14,-5,-25,1.2,10)
    for side in [-1,1]:
        rod('Gull',(0,0,0),(.26*side,.12,0),.047,cream,6,.6)
        rod('Gull',(.26*side,.12,0),(.58*side,.05,0),.028,cream,6,.05)
