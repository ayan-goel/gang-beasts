"""Accessories modelled from the supplied five-fighter photograph.

All units are metres in the head or chest frame, before glTF conversion.
The knitwear and short patterns deform with the skin in the renderer.
"""
from geometry import add, oval, rod, curve, drum, Vector, sin, cos, pi


def hoop(group, centre, radii, thickness, color, tilt=0):
    points=[]
    for i in range(41):
        a=2*pi*i/40
        x,z=radii[0]*cos(a),radii[1]*sin(a)
        points.append(Vector(centre)+Vector((x,tilt*x,z)))
    curve(group,points,thickness,color,10)


def glasses():
    g='ValentineHead'
    for side in [-1,1]:
        edge=[]
        for i in range(41):
            t=i*pi/20
            x=.102*side+.101*sin(t)**3
            y=.044+.0061*(13*cos(t)-5*cos(2*t)-2*cos(3*t)-cos(4*t))
            edge.append(Vector((x,y,-.255+.89*x*x)))
        # The rims are curved back toward the temples. Keep the lenses
        # slightly recessed so their reflections never cover the frame.
        pts=[Vector((.102*side,.033,-.243))]+edge
        add(g,pts,[(0,i+1,i+2) for i in range(40)],'a62a50')
        curve(g,edge,.013,'da112e',8)
        oval(g,(.102*side,.03,-.251),(.046,.047,.006),'e78ba4',-side*.22,'Y',16)
        curve(g,[(.194*side,.047,-.207),(.232*side,.046,-.077),(.219*side,.025,.026)],.011,'ad1023')
    rod(g,(-.019,.052,-.255),(.019,.052,-.255),.012,'e81c3b')
    # A small red collar seam sits on the throat. The waistband is
    # printed on the pelvis in bind space and can tilt independently.
    hoop('ValentineChest',(0,.153,0),(.121,.107),.009,'ba1220')


def knits():
    for name,base,trim in [('Knit','1b3556','adc9f2'),('Notes','667026','ffdd45')]:
        # A ribbed turtleneck sits below the skull and tracks the chest.
        hoop(name+'Chest',(0,.146,0),(.175,.147),.028,base)
        hoop(name+'Chest',(0,.123,0),(.198,.163),.007,trim)
        hoop(name+'Head',(0,-.172,0),(.13,.117),.017,base)


def cherub():
    g='CherubHead'
    gold='f5cd1c'
    hoop(g,(.011,.385,.018),(.183,.152),.017,gold,.15)
    rod(g,(0,.245,.067),(.01,.39,.139),.009,'eba618',9)
    oval(g,(0,.171,.014),(.227,.117,.223),'f6c31b',n=20)
    for i in range(22):
        a=i*pi/11
        y=.135+.048*cos(a)+.012*sin(7*a)
        oval(g,(.193*sin(a),y,-.185*cos(a)),(.057,.058,.057),
             ['ffe044','fbc630','f5b911'][i%3],n=12)
    for i in range(9):
        a=i*2*pi/9
        oval(g,(.109*sin(a),.246,-.106*cos(a)),(.074,.057,.073),'fcd22d',n=10)
    g='CherubChest'
    for side in [-1,1]:
        oval(g,(side*.228,.029,.168),(.124,.162,.062),'fff2cf',-.65*side,n=16)
        for row in range(2):
            for i in range(5):
                # Stagger the feather tips to keep the fan legible at distance.
                x=.263+.054*i-.026*row
                y=-.097+.033*i+.059*row
                oval(g,(side*x,y,.139+.054*row),(.047,.185-.037*row,.038),
                     ['fff8da','ece0af','fff0c2'][(row+i)%3],side*(.30+i*.17),n=12)


def violet():
    g='VioletHead'
    edge=[(.191*cos(i*pi/20),.017+.192*sin(i*pi/20),-.151) for i in range(41)]
    curve(g,edge,.019,'462990',8)
    for i in range(12):
        a=2*pi*i/12
        x,y=.264*sin(a),.022+.266*cos(a)
        oval(g,(x,y,-.091),(.089,.148,.048),
             ['ba22e6','9223c8','a815e4'][i%3],-a,n=16)
    g='VioletChest'
    for side in [-1,1]:
        oval(g,(side*.226,.103,.02),(.218,.054,.152),'227933',-side*.41,n=16)
        oval(g,(side*.21,.081,-.077),(.163,.037,.067),'399a35',-side*.57,n=14)


def pieces():
    glasses()
    knits()
    cherub()
    violet()
