"""Carnival Wheel. A moonlit seaside funfair built on a disappearing pier."""
from spectacle_common import *

INK, MAROON, PETROL = '372451','772d5c','18596e'
PINK, CREAM, GOLD, MINT, HOT = 'f54d91','fff2c6','ffac33','39d9cd','ff6542'


def pier(b):
    x,y,z,g=b.x,b.y,b.z,b.g
    box(g,(0,-.086,0),(2*x,.401,2*z),MAROON,.086)
    for i in range(25):
        t=(i-12)*.45
        box(g,(0,.212,t),(2*x-.015,.157,.435),['cc7950','f1975c','d67f55','de8651'][i%4],.021)
        for a in SIDES:
            drum(g,(a*2.28,.296,t),.041,.012,'754052',6)
            box(g,(a*2.558,.294,t),(.295,.017,.431),CREAM if i%2 else PINK,0)
        if i%4==1:
            box(g,(-1.35+i*.12,.295,t+.072),(1.05,.003,.028),'f8ac67',0)
        for a in SIDES:
            box(g,(a*x,-.04,t),(.043,.32,.393),PINK if i%2 else CREAM,.014)
            oval(b.glow,(a*(x+.022),.028,t),(.022,.071,.071),GOLD,n=6)
    for a in SIDES:
        for i in range(8):
            box(g,((i-3.5)*.677,-.017,z*a),(.66,.48,.05),CREAM if i%2 else HOT,.017)
            oval(b.glow,((i-3.5)*.677,.014,z*a),(.098,.097,.044),GOLD,n=6)
        for j in [-4,-1,1,4]:
            drum(b.rig,(a*2.11,-1.52,j),.21,2.78,'8f493f',10)
            drum(b.rig,(a*2.11,-.47,j),.236,.104,INK)
    # A painted midway token gives the centre a clear focal point.
    layered_disk(g,0,.304,0,[(2.11,INK),(2.04,CREAM),(1.79,'e33777'),(1.59,MAROON)],48)
    for i in range(24):
        a=tau*i/24
        drum(g,(1.92*cos(a),.317,1.92*sin(a)),.054,.012,HOT,9)
    star(g,up*.324,1.482,GOLD,5,.51,floor=True)
    star(g,up*.329,1.16,CREAM,5,.51,floor=True)
    for s in SIDES:
        for j in range(3):
            z0=s*(3.34+j*.45)
            for k in SIDES:
                line(g,(0,.306,z0),(k*1.415,.306,z0-s*.437),.11,CREAM)
            star(g,(s*1.87,.306,z0),.203,HOT,5,.48,floor=True)
    text(g,(0,.317,4.861),'M I D W A Y',3.25,INK,floor=True)


def car(b, tint, shadow):
    x,y,z,g=b.x,b.y,b.z,b.g
    box(g,(0,.017,0),(2*x,1.465,2*z),tint,.212)
    for h,c in [(-.512,shadow),(-.266,GOLD),(.447,CREAM),(.573,shadow)]:
        box(g,(0,h,0),(2*x+.02,.097,2*z+.018),c,.034)
    box(g,(0,.696,0),(2*x-.107,.108,2*z-.117),shadow,.043)
    box(g,(0,.739,0),(2*x-.363,.033,2*z-.38),tint,.015)
    perimeter(g,x,.761,z,.329,.05,CREAM)
    for a in SIDES:
        for j in range(7):
            z0=(j-3)*.945
            box(g,(x*a,.122,z0),(.026,.55,.82),shadow,.012)
            box(g,(x*a,.107,z0),(.043,.43,.717),INK,.012)
            box(b.glow,(x*a,.176,z0),(.06,.22,.64),GOLD,.01)
            drum(b.glow,(a*(x-.203),.757,z0),.062,.024,CREAM,8)
        for j in range(5):
            box(g,((j-2)*.55,.761,a*2.435),(.318,.008,.84),shadow,.002,.4)
            star(g,((j-2)*.73,.766,a*3.102),.227,CREAM,5,.53,floor=True)
        for col in range(7):
            xx=(col-3)*.53
            box(g,(xx,.15,a*z),(.46,.443,.056),shadow,.022)
            box(b.glow,(xx,.171,a*z),(.366,.25,.067),CREAM,.022)
    layered_disk(g,0,.76,0,[(1.325,CREAM),(1.241,shadow),(1.116,tint)],44)
    text(g,(0,.78,0),'01' if b.center[0]<0 else '02',1.35,CREAM,floor=True,slant=.07)
    for a in SIDES:
        for j in range(3):
            box(g,(a*1.606,.764,(j-1)*.52),(.249,.008,.248),GOLD,0,pi/4)


def ferris(s):
    pivot=(-10.75,4.04,-16)
    x,y,z=pivot
    for side in SIDES:
        for depth in SIDES:
            a=(x+side*4.2,-1.14,z+depth*1.55)
            b=(x,y,z+depth*.78)
            rod(SET,a,b,.174,INK,9)
            rod(SET,(a[0],a[1],a[2]+.13),(b[0],b[1],b[2]+.13),.095,GOLD,9)
    box(SET,(x,-.46,z),(10.7,.66,3.84),PETROL,.132)
    disc(SET,x,y,z-.45,.47,2.65,INK)
    # Round jewel cabins have no fixed upright face, so they stay legible
    # at every angular position on the animated wheel.
    for shift in [-.39,.39]:
        for r,c in [(4.6,PINK),(4.16,CREAM),(2.24,MINT)]:
            hoop('Wheel',(0,0,shift),r,.081,c,60)
    for i in range(14):
        a=tau*i/14
        v=Vector((cos(a),sin(a),0))
        w=Vector((cos(a+tau/14),sin(a+tau/14),0))
        rod('Wheel',(0,0,0),v*4.6,.086,GOLD,8)
        rod('Wheel',v*2.24,w*4.6,.035,MINT,6)
        rod('Wheel',v*4.16,w*2.24,.032,PINK,6)
        p=v*4.723
        tint=[HOT,MINT,'9976f2',GOLD,PINK][i%5]
        oval('Wheel',p,(.53,.53,.68),tint,n=14)
        disc('Wheel',p.x,p.y,.641,.382,.08,INK,16)
        disc('Bulbs',p.x,p.y,.694,.279,.04,CREAM,14)
        for j in range(4):
            oval('Bulbs',v*(1.35+.679*j)+Vector((0,0,.13)),(.084,.084,.084),GOLD,n=6)
    for r,c in [(4.462,CREAM),(2.22,PINK)]:
        for i in range(70):
            a=i*tau/70
            oval('Bulbs',(r*cos(a),r*sin(a),.493),(.062,.062,.057),c,n=6)
    for g,glow in [('Wheel',False),('Bulbs',True)]:
        s.actor(g,pivot,spin=[0,0,.152],glow=glow)
    for k,(r,c) in enumerate([(1.33,INK),(1.2,GOLD),(1.08,CREAM)]):
        disc(SET,x,y,z+.84+k*.13,r,.225,c,36)
    for sign in SIDES:
        oval(SET,(x+.36*sign,y+.15,z+1.24),(.088,.189,.045),INK)
        star(SET,(x+.59*sign,y-.15,z+1.27),.175,PINK)
    curve(SET,[(x+.42*cos(a*pi/12),y-.09-.332*sin(a*pi/12),z+1.24) for a in range(13)],.042,INK)
    box(SET,(x,.88,z+1.84),(6.343,1.36,.26),INK,.13)
    text(LAMP,(x,.89,z+2.),'MOON PIER',5.76,'ffe081',slant=.075)


def tent(x,z,r,high):
    drum(SET,(x,.81,z),r*.856,2.91,MAROON,24)
    for i in range(20):
        a=i*tau/20
        b=(i+1)*tau/20
        col=CREAM if i%2 else PINK
        p=(x+r*cos(a),2.25,z+r*sin(a))
        q=(x+r*cos(b),2.25,z+r*sin(b))
        top=(x,high,z)
        mid=Vector(p).lerp(Vector(top),.45)-up*.49
        end=Vector(q).lerp(Vector(top),.45)-up*.49
        add(SET,[p,q,mid,end,top],[(0,2,3,1),(2,4,3)],col)
        oval(SET,Vector(p).lerp(Vector(q),.5)-up*.11,(r*.163,.373,.24),col,pi/2-a-pi/20,'Y',10)
        if i%2==0: rod(SET,(p[0],-.53,p[2]),p,.079,GOLD)
    drum(SET,(x,high+.52,z),.043,1.12,INK)
    add(SET,[(x,high+.46,z),(x,high+1.13,z),(x+1.38,high+.86,z)],[(0,2,1),(0,1,2)],HOT)


def park(s):
    rng=s.rng
    for k in range(32):
        a=k*tau/32
        x,z=cos(a)*34,sin(a)*34
        h=rng.uniform(2,9)
        w=rng.uniform(4.7,7)
        box(SET,(x,h/2-1,z),(w,h+1,5.3),rng.choice(['513970','624584','64487c']),.083)
        for i in range(5):
            for j in range(int(h/1.3)):
                xx=x+(i-2)*.78
                if rng.random()<.51:
                    box(LAMP,(xx,h-j*1.31-1.14,z+2.66),(.44,.69,.051),rng.choice(['ffa268','ff6680','65eff9']),0)
    for j,(x,z,r,h) in enumerate([(3,-16,3.81,5.58),(-19,-8,2.57,4.7),(18,5,3.23,4.1),(14,-13,4.16,5.5)]):
        tent(x,z,r,h)
    for i in range(61):
        t=i/60
        x=-30+60*t
        h=3.46+sin(t*tau*3.4)*2.32+sin(t*14)*1.42
        z=-22+sin(t*14)*4.53
        if i%3==0:
            rod(SET,(x,-1,z),(x,h,z),.12,INK)
            rod(SET,(x-1.58,-1,z),(x,h,z),.073,PINK)
        if i:
            rod(SET,prev,(x,h,z),.125,HOT)
            rod(SET,prev+up*.39,(x,h+.39,z),.079,GOLD)
            rod(SET,(x,h,z),(x,h+.39,z),.055,INK)
        prev=Vector((x,h,z))
    for side in SIDES:
        for i in range(6):
            point=(side*11.6,3.16,-9.65+i*3.44)
            rod(SET,(point[0],-1,point[2]),point,.084,PETROL)
            oval(LAMP,point,(.153,.237,.153),CREAM)
            if i: cable(prev,point,.66,INK,[MINT,GOLD,PINK],6)
            prev=point
    cable((-11.6,3.16,-9.65),(11.6,3.16,-9.65),2.02,INK,[MINT,CREAM,PINK,GOLD],23,.035,.12)
    for side in SIDES:
        for i in range(5):
            x,z=side*14.15,-8+i*3.23
            box(SET,(x,.256,z),(2.77,1.817,2.96),rng.choice([PETROL,INK,MAROON]),.064)
            box(LAMP,(x-side*1.4,.574,z),(.04,.66,2.3),CREAM,0)
            for j in range(8):
                box(SET,(x,1.23,z+(j-3.5)*.4),(3.46,.22,.406),CREAM if j%2 else PINK,.04,side*.18,'Z')
    # Fairground balloons rise and fall in clusters by the pier railings.
    for i,c in enumerate([PINK,GOLD,MINT]):
        a=i*tau/3
        p=Vector((cos(a)*.493,2.27+.285*i,sin(a)*.493))
        oval('Balloons',p,(.536,.692,.551),c,n=14)
        rod('Balloons',(0,0,0),p-up*.6,.017,CREAM,6)
    for i,pt in enumerate([(8,1,-11),(-17,2,3),(12,.4,5),(-3,-.2,-11)]):
        s.actor('Balloons',pt,drift=[.4,.56,.21],period=4+i)
    for i in range(60):
        a=i*tau/60
        if i%4: continue
        for y,k,c in [(0,1,PINK),(.3,.82,CREAM),(.54,.66,HOT)]:
            x,z=cos(a)*25,sin(a)*25
            drum(SET,(x,y-.37,z),.38*k,.32,c)


def build():
    scene=Stage('carnival-wheel','Ride the gondolas when the midway starts to sink.',
                ['7763b3','dc7493','ffc69a','aea8ff','734477'],[7,12,7])
    pier(scene.body[1])
    car(scene.body[2],'26abbd',PETROL)
    car(scene.body[3],PINK,MAROON)
    ferris(scene)
    park(scene)
    return scene
