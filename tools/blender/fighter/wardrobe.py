"""Six head and torso sets. All coordinates are relative to the driven bone."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'relay'))
from geometry import *

bpy.ops.wm.read_factory_settings(use_empty=True)
navy='251f42'
honey='ffb92c'
cream='fff4d2'
berry='df3247'
lake='008094'
aqua='4cdad1'


def badge(g, pos, radius, color):
    p=Vector(pos)
    d=Vector((0,0,.014))
    rod(g,p-d,p+d,radius,color,20)


def headphones(g,outer,inner):
    for s in [-1,1]:
        for x,r,c in [(.265,.113,navy),(.308,.106,outer),(.337,.065,inner)]:
            rod(g,(s*(x-.022),.014,0),(s*(x+.022),.014,0),r,c,24)
    curve(g,[(.292*cos(i*pi/16),.025+.32*sin(i*pi/16),0) for i in range(17)],.033,navy,10)


def bag(g,color,detail):
    box(g,(0,-.014,.303),(.26,.295,.096),color,.058)
    box(g,(0,-.057,.316),(.251,.133,.06),detail,.025)
    box(g,(0,.067,.317),(.284,.095,.045),detail,.023)
    for s in [-1,1]:
        box(g,(s*.102,.018,.341),(.032,.127,.021),navy,.007)
        box(g,(s*.102,.009,.354),(.038,.035,.014),honey,.004)
        oval(g,(s*.15,.007,-.261),(.032,.176,.035),detail,s*-14*pi/180,n=12)


def hat(g,color):
    oval(g,(0,.202,0),(.295,.151,.297),color,n=24)
    drum(g,(0,.166,0),.292,.079,color,32)
    oval(g,(0,.155,-.248),(.255,.026,.179),color,n=22)
    drum(g,(0,.352,0),.032,.023,cream)


def neck(g,color):
    oval(g,(0,.136,0),(.344,.061,.33),color=color,n=24)
    oval(g,(.155,.1,-.283),(.061,.055,.045),color,.4,n=12)
    oval(g,(.188,.031,-.266),(.044,.106,.039),color,.38,n=12)


def courier():
    g='CourierHead'
    hat(g,'124b70')
    badge(g,(0,.236,-.282),.064,honey)
    box(g,(0,.236,-.303),(.083,.022,.008),cream,.003,.3,'Z')
    for i in [-1,0,1]:
        box(g,(.035*i,.183,.295),(.017,.038,.009),cream,.002)
    bag('CourierChest',honey,'c66a24')
    neck('CourierChest',berry)


def pilot():
    g='PilotHead'
    oval(g,(0,.183,.016),(.288,.153,.293),'784132',n=22)
    for s in [-1,1]:
        oval(g,(s*.268,.04,.03),(.062,.19,.134),'693534',n=14)
        p=Vector((s*.127,.214,-.25))
        for i,(r,c) in enumerate([(.118,navy),(.105,honey),(.087,'246282')]):
            badge(g,p-Vector((0,0,.023*i)),r,c)
        oval(g,(s*.127-.016,.241,-.315),(.048,.013,.009),'92effa',.48,n=12)
        rod(g,(s*.244,.18,-.241),(s*.277,.14,.04),.025,honey)
    neck('PilotChest',honey)
    for s in [-1,1]:
        oval('PilotChest',(s*.12,.053,.365),(.038,.061,.197),berry,s*.25,'Y',14)


def cook():
    g='ChefHead'
    drum(g,(0,.244,0),.268,.166,cream,32)
    drum(g,(0,.168,0),.274,.034,berry,32)
    for i in range(8):
        a=pi*i/4
        oval(g,(.192*cos(a),.353+.019*sin(i*8),.183*sin(a)),(.155,.153,.143),cream,n=16)
    oval(g,(0,.407,0),(.24,.152,.232),cream,n=16)
    neck('ChefChest',berry)
    for s in [-1,1]:
        for i in range(3):
            badge('ChefChest',(s*.106,.029-i*.068,-.282-i*.009),.019,cream)


def frog():
    g='PondHead'
    oval(g,(0,.167,.042),(.317,.216,.3),'35ae67',n=22)
    oval(g,(0,.144,-.176),(.303,.043,.196),'98d94a',n=20)
    for s in [-1,1]:
        oval(g,(s*.151,.318,-.135),(.121,.123,.115),'75d245',n=18)
        oval(g,(s*.151,.33,-.205),(.083,.087,.058),cream,n=16)
        oval(g,(s*.147,.33,-.248),(.048,.054,.03),navy,n=12)
        oval(g,(s*.14-.014,.35,-.273),(.014,.015,.012),cream)
    neck('PondChest','a5e85a')
    bag('PondChest','419453','89cf41')


def dj():
    g='DJHead'
    oval(g,(0,.203,.025),(.284,.184,.277),'914ad3',n=22)
    drum(g,(0,.159,0),.295,.085,'673493',32)
    for i in range(40):
        a=pi*i/20
        oval(g,(.292*cos(a),.161,.292*sin(a)),(.011,.04,.011),'a36ee0',n=6)
    headphones(g,aqua,honey)
    neck('DJChest',aqua)
    box('DJChest',(0,-.021,.305),(.285,.238,.060),navy,.026)
    for i in range(7):
        h=.062+.084*abs(sin(i*3.7))
        box('DJChest',((i-3)*.032,-.08+h*.5,.34),(.02,h,.015),aqua if i%2 else honey,.006)


def shark():
    g='SharkHead'
    oval(g,(0,.162,.041),(.322,.226,.327),'345c86',n=22)
    oval(g,(0,.154,-.147),(.29,.045,.182),cream,n=20)
    for i in range(7):
        x=(i-3)*.061
        rod(g,(x,.153,-.306+x*x*1.7),(x,.103,-.306+x*x*1.7),.029,cream,8,.05)
    for s in [-1,1]:
        oval(g,(s*.174,.253,-.181),(.03,.033,.026),navy)
        oval(g,(s*.169,.265,-.205),(.008,.009,.008),cream)
    rod(g,(0,.335,.051),(0,.528,.164),.112,'395f89',12,.06)
    neck('SharkChest',cream)
    for s in [-1,1]:
        oval('SharkChest',(s*.055,.018,.308),(.059,.064,.173),'345c86',s*.48,'Y',14)


for design in [courier,pilot,cook,frog,dj,shark]:
    design()
finish()
for obj in bpy.context.scene.objects:
    for f in obj.data.polygons:
        f.use_smooth=True
folder = Path(sys.argv[sys.argv.index('--')+1]).resolve()
bpy.ops.export_scene.gltf(filepath=str(folder/'wardrobe.glb'),export_format='GLB',
                          export_animations=False,export_materials='NONE',export_vertex_color='ACTIVE')
