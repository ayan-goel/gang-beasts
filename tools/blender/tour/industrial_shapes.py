"""Shared forms for the four industrial districts, authored in metres, Y up."""
from math import pi, sin, cos, sqrt
from random import Random
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'relay'))
from geometry import (box, oval, drum, ring, curve, rod, text, add, Vector, up,
                      batches, finish, linear, bpy)

S = 'Set'
L = 'Lights'
sides = (-1, 1)
tau = 2 * pi
ink = '22233b'
shadow = '171b31'
paper = 'fff0c4'
lemon = 'ffbd36'
ember = 'ef513e'
patina = '267781'
steel = '53657a'


def panel(group, xyz, whd, paint, angle=0):
    # Shallow appliqué panels do not need the silhouette cost of bevelled edges.
    box(group, xyz, whd, paint, 0, angle)


def disc(group, x, y, z, radius, depth, color, segments=24):
    rod(group, (x, y, z-depth/2), (x, y, z+depth/2), radius, color, segments)


def arc(group, xyz, radius, width, color, start=0, span=tau, count=36):
    x,y,z = xyz
    verts, faces = [], []
    for i in range(count+1):
        a = start + i*span/count
        for r in (radius-width/2, radius+width/2):
            verts.append((x+r*cos(a), y+r*sin(a), z))
        if i:
            k=2*i
            faces.append((k-2,k-1,k+1,k))
    add(group, verts, faces, color)


def face(group, xy, z, color):
    # Emit both sides of thin folded sheet metal to support an orbiting camera.
    points = [(x,y,z) for x,y in xy]
    indices = tuple(range(len(xy)))
    add(group, points + points, [indices, tuple(len(xy)+j for j in reversed(indices))], color)


def badge(group, xyz, width, color, words, text_color=paper, height=None):
    x,y,z = xyz
    h = height or width*.22
    box(group, xyz, (width,h,.13), color,.042)
    text(L if group == S else group, (x,y,z+.074), words, width*.84, text_color,depth=.002)


def floor_label(group, xyz, words, width, color=paper):
    text(group, xyz, words, width, color, floor=True, depth=0)


def bolt(group, x, y, z, color=paper, radius=.036):
    drum(group, (x,y,z), radius,.012,color,6)


def striped_edge(group, x, y, z, length, width, color=lemon, center=shadow,
                 step=.4, along_z=True):
    # Paint stays within the slab, so the visual lip is where the palm will catch.
    panel(group,(x,y,z), (width,.009,length) if along_z else (length,.009,width), center)
    count=max(1,round(length/step))
    for i in range(count):
        d=length*((i+.5)/count-.5)
        w=min(length/count*.41,step*.42)
        if along_z:
            panel(group,(x,y+.007,z+d),(width*.95,.008,w),color,-.48)
        else:
            panel(group,(x+d,y+.007,z),(w,.008,width*.95),color,-.48)


def rivet_strip(g,x,y,z,half_z,color,step=.72):
    n=max(1,round(half_z*2/step))
    for i in range(n):
        bolt(g,x,y,z+half_z*(2*(i+.5)/n-1),color)


def truss(a,b,height,color,span=2.6,r=.07,group=S):
    a=Vector(a)
    b=Vector(b)
    n=max(1,round((b-a).length/span))
    for dy in (0,height):
        rod(group,a+up*dy,b+up*dy,r*1.26,color,8)
    for i in range(n):
        x=a.lerp(b,i/n)
        y=a.lerp(b,(i+1)/n)
        rod(group,x+up*(i%2*height),y+up*((i+1)%2*height),r,color,7)


def rail(a,b,h=.92,color=steel):
    a=Vector(a)
    b=Vector(b)
    n=max(1,round((b-a).length/1.6))
    for i in range(n+1):
        x=a.lerp(b,i/n)
        rod(S,x,x+up*h,.043,color,8)
    for f in (.48,1):
        rod(S,a+up*h*f,b+up*h*f,.04,color,8)


def cable(a,b,sag,r=.023,col=ink,bulbs=()):
    a=Vector(a)
    b=Vector(b)
    def at(t):
        return a.lerp(b,t) - up*(4*t*(1-t)*sag)
    curve(S,[at(i/12) for i in range(13)],r,col,6)
    if bulbs:
        for i in range(1,12):
            p=at(i/12)
            rod(S,p,p-up*.12,.036,col,7)
            oval(L,p-up*.16,(.066,.085,.066),bulbs[i%len(bulbs)],n=7)


def flare_lamp(x,y,z,color,base=ink,group=S,glow=L):
    drum(group,(x,y+.065,z),.168,.13,base,12)
    drum(glow,(x,y+.23,z),.11,.2,color,12)
    oval(glow,(x,y+.33,z),(.109,.062,.109),color,n=10)
    for side in sides:
        rod(group,(x+side*.126,y+.12,z),(x+side*.126,y+.34,z),.016,base,6)


def birds(group, color=paper):
    for side in sides:
        rod(group,(0,0,0),(side*.29,.119,0),.042,color,6,.78)
        rod(group,(side*.29,.119,0),(side*.54,.045,0),.032,color,6,.06)


def moving(actors,name,at,**motion):
    actors.append(dict(mesh=name,at=list(at),**motion))


def metadata(name,hint,colors,sun,actors):
    keys=('sky','haze','sun','fill','floor')
    return dict(name=name,hint=hint,**dict(zip(keys,['#'+c for c in colors])),
                sunPosition=sun,actors=actors)
