"""Layered head and torso sets. All coordinates are relative to the driven bone."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'relay'))
from geometry import *
sys.path.insert(0,str(Path(__file__).resolve().parent))
from valentines import pieces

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


# Each hat and chest layer is batched separately to preserve the two angles
# when a fighter turns its head, bends or goes limp.
violet='703fa7'
pink='ff6796'
peach='ff9a64'
gold='eba025'
ink='312541'
white='fffae7'
silver='a4bfd7'
cobalt='245bc8'


def piping(g, y, radius, thickness, color, segments=28):
    # Round seams stay legible when a cap is viewed from the roof camera.
    verts, faces = [], []
    for i in range(segments):
        a = 2*pi*i/segments
        for j in range(6):
            b = 2*pi*j/6
            r = radius+thickness*cos(b)
            verts.append((r*cos(a),y+thickness*sin(b),r*sin(a)))
            u, v = i*6+j, ((i+1)%segments)*6+j
            faces.append((u, i*6+(j+1)%6, ((i+1)%segments)*6+(j+1)%6, v))
    add(g,verts,faces,color)


def collar(g, color, edge):
    oval(g,(0,.129,0),(.332,.055,.322),color,n=20)
    oval(g,(0,.096,0),(.329,.028,.316),edge,n=20)


def bow(g, color, center):
    for side in [-1,1]:
        oval(g,(side*.074,.102,-.312),(.089,.059,.033),color,side*.18,n=14)
    oval(g,(0,.099,-.338),(.042,.042,.021),center,n=12)


def orbit(y, r, n):
    for i in range(n):
        a = 2*pi*i/n
        yield a, Vector((r*sin(a),y,-r*cos(a)))


def miner():
    g='BeaconHead'
    oval(g,(0,.161,.008),(.291,.202,.302),honey,n=24)
    drum(g,(0,.134,0),.321,.042,gold,32)
    oval(g,(0,.129,-.265),(.26,.028,.134),honey,n=20)
    for x in [-.098,0,.098]:
        oval(g,(x,.218,0),(.032,.16-abs(x)*.28,.265),'ffcf43',n=14)
    for i,(r,c) in enumerate([(.086,ink),(.074,silver),(.056,'fffad2')]):
        badge(g,(0,.213,-.297-i*.019),r,c)
    g='BeaconChest'
    collar(g,'eb6b30','ffd848')
    for s in (-1,1):
        oval(g,(s*.141,.031,-.27),(.04,.14,.022),'ff871a',-s*.24,n=10)
        box(g,(s*.141,.027,-.291),(.081,.036,.012),cream,.004,-s*.24,'Z')


def cat():
    g='PurrHead'
    oval(g,(0,.153,.022),(.307,.191,.314),ink,n=22)
    for s in [-1,1]:
        # Ear tips point away from one another to keep a visible notch.
        rod(g,(.187*s,.241,-.014),(.287*s,.447,-.041),.118,ink,14,.07)
        rod(g,(.189*s,.238,-.105),(.272*s,.405,-.078),.07,pink,10,.15)
        oval(g,(.121*s,.189,-.261),(.045,.031,.014),'a2f081',s*.17,n=12)
        oval(g,(.121*s,.19,-.275),(.007,.024,.008),navy,n=8)
        for i in [-1,1]:
            rod(g,(s*.181,.14+i*.024,-.23),(s*.356,.14+i*.042,-.21),.007,cream,6,.3)
    oval(g,(0,.157,-.287),(.025,.016,.014),pink)
    g='PurrChest'
    collar(g,berry,navy)
    oval(g,(0,.076,-.331),(.061,.063,.052),honey,n=14)
    badge(g,(0,.059,-.382),.012,navy)


def cactus():
    g='CactusHead'
    green='2aa868'
    oval(g,(0,.159,0),(.297,.146,.295),green,n=22)
    for a,p in orbit(.17,.264,12):
        oval(g,p,(.043,.115,.043),'63c655',n=10)
    oval(g,(.004,.315,.013),(.084,.215,.087),green,n=14)
    for side in [-1,1]:
        y=.284+.034*side
        rod(g,(0,y,.002),(.17*side,y,.002),.05,green)
        oval(g,(side*.167,y+.051,.002),(.054,.113,.057),'61bd50',n=12)
    for i in range(6):
        a=pi*i/3
        oval(g,(.099+.043*sin(a),.46+.043*cos(a),-.085),(.033,.041,.022),pink,-a)
    badge(g,(.099,.46,-.099),.026,honey)
    g='CactusChest'
    neck(g,'ed6144')
    for i in range(5):
        badge(g,((i-2)*.061,.132,-.327+abs(i-2)*.011),.011,cream)


def astronaut():
    g='OrbitHead'
    oval(g,(0,.162,.033),(.303,.199,.309),white,n=24)
    oval(g,(0,.134,-.17),(.267,.034,.188),navy,n=18)
    for side in [-1,1]:
        for x,r,c in [(.276,.121,navy),(.309,.096,white),(.336,.062,'f47b2d')]:
            rod(g,(side*(x-.018),.042,.027),(side*(x+.018),.042,.027),r,c,18)
    rod(g,(.302,.114,0),(.323,.361,0),.013,silver)
    oval(g,(.323,.361,0),(.035,.035,.035),berry,n=12)
    box(g,(0,.253,-.242),(.178,.051,.034),cobalt,.016)
    g='OrbitChest'
    collar(g,white,'f07b39')
    box(g,(0,.038,-.307),(.241,.109,.055),white,.022)
    for i,c in enumerate([berry,honey,lake]):
        badge(g,(-.066+i*.066,.035,-.341),.019,c)
    box(g,(0,.004,.3),(.259,.31,.133),silver,.04)
    for side in [-1,1]:
        drum(g,(side*.125,.015,.319),.054,.255,white,16)


def artist():
    g='BeretHead'
    drum(g,(0,.158,0),.28,.058,'5f2844',30)
    oval(g,(-.043,.239,0),(.352,.111,.327),berry,-.21,n=24)
    rod(g,(-.005,.305,.02),(.034,.389,.03),.025,'952742',12)
    for i,c in enumerate([cream,honey,'3aceac']):
        oval(g,(-.249+i*.049,.228+.015*i,-.211-.024*i),(.027,.023,.017),c)
    g='BeretChest'
    collar(g,navy,white)
    bow(g,berry,cream)


def visitor():
    g='SaucerHead'
    oval(g,(0,.229,0),(.223,.206,.217),'43efbe',n=22)
    oval(g,(0,.187,.006),(.398,.087,.389),violet,n=28)
    piping(g,.182,.381,.02,'9e78ef')
    for i,(_,p) in enumerate(orbit(.202,.38,14)):
        oval(g,p,(.029,.027,.028),honey if i%2 else '9cfdea',n=8)
    for s in [-1,1]:
        oval(g,(s*.071,.318,-.165),(.033,.047,.017),navy,s*.4,n=12)
    rod(g,(0,.419,0),(0,.49,0),.014,violet)
    oval(g,(0,.494,0),(.035,.035,.035),pink)
    g='SaucerChest'
    collar(g,violet,aqua)
    for x in [-.075,0,.075]:
        badge(g,(x,.124,-.319),.022,honey)


def tennis():
    g='RallyHead'
    oval(g,(0,.154,0),(.29,.151,.281),'e1fc58',n=22)
    drum(g,(0,.143,0),.296,.078,white,28)
    piping(g,.148,.296,.011,lake)
    oval(g,(0,.119,-.224),(.254,.024,.212),'12bb97',n=24)
    badge(g,(0,.153,-.306),.042,white)
    box(g,(0,.152,-.326),(.054,.016,.009),lake,.004,.44,'Z')
    g='RallyChest'
    collar(g,white,lake)
    for s in [-1,1]:
        box(g,(s*.053,.108,-.312),(.073,.108,.032),white,.013,-s*.43,'Z')
    for y in [.047,.004]:
        badge(g,(0,y,-.3),.012,lake)


def witch():
    g='SpellHead'
    oval(g,(0,.141,0),(.393,.03,.395),navy,n=28)
    rod(g,(0,.147,0),(.031,.393,.016),.291,'562d8a',24,.51)
    rod(g,(.031,.39,.016),(-.094,.55,.011),.148,'562d8a',20,.47)
    rod(g,(-.094,.55,.011),(-.23,.48,-.005),.07,'562d8a',14,.04)
    drum(g,(0,.198,.001),.271,.061,'eb6536',28,.88)
    box(g,(0,.19,-.263),(.107,.087,.038),honey,.009)
    box(g,(0,.19,-.283),(.061,.042,.016),navy,.003)
    oval(g,(-.234,.479,-.005),(.031,.031,.031),honey)
    g='SpellChest'
    collar(g,navy,violet)
    badge(g,(0,.096,-.328),.055,honey)
    badge(g,(-.018,.112,-.348),.043,navy)


def snow():
    g='SkiHead'
    oval(g,(0,.189,0),(.289,.185,.286),lake,n=24)
    drum(g,(0,.15,0),.295,.096,cream,28)
    piping(g,.15,.294,.018,berry)
    for i in range(9):
        a=i*2.399
        oval(g,(.068*cos(a),.406+.043*sin(i*7),.065*sin(a)),(.054,.055,.053),cream)
    oval(g,(0,.412,0),(.081,.086,.08),cream,n=14)
    g='SkiChest'
    neck(g,berry)
    for i in range(3):
        oval(g,(.167,.054-.061*i,-.28),(.049,.05,.041),cream if i%2 else berry,.17)


def donut():
    g='DonutHead'
    piping(g,.234,.19,.111,'d97835',32)
    piping(g,.279,.19,.095,'ff80ac',32)
    for i,(a,p) in enumerate(orbit(.369,.195,17)):
        box(g,p,(.054,.016,.019),[cream,honey,aqua,violet][i%4],.007,a*3.6)
    for i,(_,p) in enumerate(orbit(.252,.274,11)):
        oval(g,p,(.026,.045+.019*sin(i),.026),'ff80ac')
    oval(g,(0,.35,0),(.078,.079,.08),berry,n=14)
    curve(g,[(0,.39,0),(.015,.476,.025),(.056,.493,.024)],.011,green_leaf)
    g='DonutChest'
    collar(g,cream,pink)
    bow(g,pink,berry)


green_leaf='219e5c'


def captain():
    g='CaptainHead'
    oval(g,(0,.143,-.218),(.275,.026,.194),navy,n=24)
    drum(g,(0,.176,.005),.287,.103,navy,32)
    oval(g,(0,.263,0),(.331,.12,.335),white,n=24)
    piping(g,.173,.285,.012,honey)
    badge(g,(0,.222,-.304),.069,navy)
    box(g,(0,.226,-.321),(.019,.085,.006),honey,.002)
    box(g,(0,.245,-.322),(.067,.015,.006),honey,.002)
    curve(g,[(-.044,.209,-.321),(0,.181,-.321),(.044,.209,-.321)],.009,honey)
    g='CaptainChest'
    collar(g,white,navy)
    for s in [-1,1]:
        oval(g,(s*.061,.077,-.311),(.023,.082,.02),navy,s*-.66)
    oval(g,(0,.026,-.316),(.032,.036,.026),berry)


def reindeer():
    g='AntlerHead'
    oval(g,(0,.163,.007),(.307,.158,.294),'ae6441',n=22)
    for s in [-1,1]:
        oval(g,(s*.297,.212,.005),(.102,.053,.068),'ae6441',s*.48,n=14)
        oval(g,(s*.304,.217,-.038),(.059,.029,.036),peach,s*.48,n=10)
        path=[(s*.14,.248,.012),(s*.187,.388,.022),(s*.257,.443,.021),(s*.3,.569,.012)]
        curve(g,path,.029,'ffcd83',12)
        for x,y,z in path[1:]:
            oval(g,(x,y,z),(.029,.029,.029),'ffcd83')
        for x,y in [(.19,.391),(.26,.45)]:
            rod(g,(s*x,y,.02),(s*(x-.036),y+.092,.02),.023,'ffcd83',10,.81)
            oval(g,(s*(x-.036),y+.092,.02),(.02,.024,.02),'ffcd83')
    oval(g,(0,.17,-.294),(.053,.048,.042),berry,n=14)
    g='AntlerChest'
    collar(g,green_leaf,berry)
    for i in [-1,0,1]:
        oval(g,(i*.11,.096,-.327+abs(i)*.016),(.033,.036,.032),honey)


def soda():
    g='FizzHead'
    oval(g,(0,.195,0),(.289,.1,.286),berry,n=22)
    drum(g,(0,.292,0),.211,.186,'ff5b45',28)
    for y in [.209,.389]:
        drum(g,(0,y,0),.226,.03,cream,32)
    for i in range(11):
        a=i*2*pi/11
        box(g,(.207*sin(a),.3,.207*cos(a)),(.043,.167,.018),cream,.006,a)
    a,b,c=(.088,.37,-.04),(.098,.538,-.033),(.207,.557,-.029)
    for u,v in [(a,b),(b,c)]:
        rod(g,u,v,.024,berry,14)
    for t in [0,.4,.8]:
        drum(g,(.09,.407+t*.13,-.037),.026,.026,cream,16)
    badge(g,(0,.292,-.217),.075,lake)
    badge(g,(0,.292,-.233),.04,cream)
    g='FizzChest'
    collar(g,lake,'ff5b45')
    for i in range(3):
        badge(g,(-.067+i*.064,.13,-.326),.012+.006*i,white)


def octopus():
    g='OctoHead'
    oval(g,(0,.251,.041),(.259,.221,.258),'ab48c2',n=22)
    for i,(_,p) in enumerate(orbit(.159,.273,9)):
        oval(g,p,(.079,.092 if i%2 else .077,.097),'c05adb',n=12)
        oval(g,p+Vector((0,-.063,0)),(.048,.026,.054),'ff97a2',n=8)
    for s in [-1,1]:
        oval(g,(s*.068,.292,-.212),(.042,.056,.021),cream,n=12)
        oval(g,(s*.071,.285,-.232),(.022,.034,.012),navy,n=12)
    oval(g,(0,.243,-.222),(.037,.03,.034),pink)
    g='OctoChest'
    neck(g,'ac5fe3')
    badge(g,(.156,.099,-.331),.022,pink)


def monarch():
    g='RoyalHead'
    drum(g,(0,.211,0),.285,.149,honey,32,.95)
    piping(g,.152,.285,.022,gold)
    for i,(a,p) in enumerate(orbit(.276,.231,9)):
        tip=p+Vector((.035*sin(a),.124+.034*cos(3*a),-.035*cos(a)))
        rod(g,p,tip,.083,honey,10,.07)
        oval(g,tip,(.035,.035,.035),cream)
        jewel=Vector((.28*sin(a),.217,-.28*cos(a)))
        oval(g,jewel,(.034,.044,.031),[berry,lake,violet][i%3],n=10)
    g='RoyalChest'
    collar(g,berry,honey)
    for i in range(13):
        a=i*2*pi/13
        oval(g,(.305*sin(a),.136,.301*cos(a)),(.043,.038,.041),cream)
    badge(g,(0,.093,-.333),.053,honey)
    badge(g,(0,.093,-.358),.032,berry)


def garden():
    g='BloomHead'
    oval(g,(0,.183,0),(.296,.133,.29),green_leaf,n=18)
    for i,(a,p) in enumerate(orbit(.222,.249,12)):
        oval(g,p,(.071,.059,.143),honey if i%2 else 'ffdb39',-a,'Y',12)
    oval(g,(0,.306,0),(.205,.127,.201),'9b482a',n=20)
    for _,p in orbit(.379,.147,10):
        oval(g,p,(.019,.024,.019),gold,n=8)
    g='BloomChest'
    collar(g,green_leaf,'75d93f')
    for s in [-1,1]:
        oval(g,(s*.062,.077,-.316),(.078,.032,.028),'86d239',s*.57,n=12)


def robot():
    g='ClockworkHead'
    oval(g,(0,.175,0),(.295,.143,.295),'467390',n=20)
    drum(g,(0,.153,0),.302,.08,'2a425f',24)
    for s in [-1,1]:
        for offset,radius,c in [(.284,.088,'34405a'),(.318,.06,'ff9437')]:
            rod(g,(s*(offset-.024),.035,0),(s*(offset+.024),.035,0),radius,c,18)
    rod(g,(0,.275,0),(0,.437,0),.029,honey,12)
    for s in [-1,1]:
        pts=[(s*.083+.083*cos(a*pi/10),.455+.082*sin(a*pi/10),0) for a in range(21)]
        curve(g,pts,.021,honey,8)
    for i in range(6):
        a=(i-2.5)*.27
        badge(g,(.301*sin(a),.15,-.301*cos(a)),.014,aqua)
    g='ClockworkChest'
    collar(g,'3b5979',aqua)
    box(g,(0,.065,-.318),(.179,.081,.028),navy,.011)
    for i,c in enumerate([berry,honey,aqua]):
        box(g,((i-1)*.047,.067,-.335),(.032,.043,.011),c,.004)



for design in [courier,pilot,cook,frog,dj,shark,miner,cat,cactus,astronaut,artist,
               visitor,tennis,witch,snow,donut,captain,reindeer,soda,octopus,monarch,garden,robot]:
    design()
pieces()
finish()
for obj in bpy.context.scene.objects:
    # Fit the existing gear around the new skull and collar. Scaling in
    # bone space leaves the physics origins intact through rotations.
    if obj.name.startswith(('Valentine','Knit','Notes','Cherub','Violet')):
        pass
    elif obj.name.endswith('Head'):
        obj.data.transform(Matrix.Translation((0,.015,.021)) @ Matrix.Diagonal((.79,.8,.79,1.)))
    else:
        obj.data.transform(Matrix.Diagonal((.84,.92,.78,1.)))
    for f in obj.data.polygons:
        f.use_smooth=True
folder = Path(sys.argv[sys.argv.index('--')+1]).resolve()
bpy.ops.export_scene.gltf(filepath=str(folder/'wardrobe.glb'),export_format='GLB',
                          export_animations=False,export_materials='NONE',export_vertex_color='ACTIVE')
