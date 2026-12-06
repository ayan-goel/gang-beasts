"""Broadcast beans: one-piece pudding bodies, sugar eyes and striped wristbands.

The head flows into a wide belly with no neck, and the arms and legs are
short thick tubes ending in mitts and stubby feet, so a fighter reads as one
solid lump in a fall. Proportions are this project's own.
"""
from mesh import SuitMesh

TEAM, INK, CREAM = 0, 1, 6
COLORS = ['ff533f','361c36','ffda94','bd7a76','703d56','432c49','fff8df','e49b51',
          'fff8df','361c36','361c36','361c36','ffda94','ff533f','ff533f','ff533f']


def blend(a, b, weight):
    return [(a, 1-weight), (b, weight)]


def build():
    mesh = SuitMesh()
    rows = []
    for y, rx, rz, w in [
        (.44,.09,.09,0),(.47,.18,.165,0),(.53,.255,.205,0),
        (.64,.30,.24,0),(.77,.315,.25,.04),(.90,.305,.245,.3),
        (1.02,.29,.235,.66),(1.13,.278,.228,.93),(1.22,.27,.225,1),
        (1.30,.266,.23,1),(1.37,.266,.236,1),(1.43,.262,.236,1)]:
        rows.append(((0,y,.006),(rx,rz),blend('pelvis','chest',w),TEAM))
    mesh.rings(rows,48)

    for sign, side in [(-1,'left'),(1,'right')]:
        hand, forearm, arm = [side+'_'+part for part in ('hand','forearm','upper_arm')]
        leg, shin, foot = [side+'_'+part for part in ('thigh','shin','foot')]
        def cuff(sector, count):
            return 12 + (sector * 4 // count)

        rows = []
        for y, x, r, weights, paint in [
            (.545,.348,0.030,[(hand,1)],TEAM),(.56,.346,0.084,[(hand,1)],TEAM),
            (.603,.344,0.121,[(hand,1)],TEAM),(.662,.34,0.129,[(hand,1)],TEAM),
            (.706,.336,0.104,blend(hand,forearm,.25),INK),(.722,.335,0.106,blend(hand,forearm,.4),cuff),
            (.747,.334,0.103,blend(hand,forearm,.7),INK),(.762,.334,0.094,[(forearm,1)],TEAM),
            (.855,.334,0.095,[(forearm,1)],TEAM),(.963,.316,0.107,blend(forearm,arm,.55),TEAM),
            (1.077,.287,0.125,[(arm,1)],TEAM),(1.152,.249,0.128,blend(arm,'chest',.18),TEAM),
            (1.20,.212,0.087,blend(arm,'chest',.5),TEAM),(1.217,.191,0.040,[('chest',1)],TEAM)]:
            rows.append(((sign*x,y,-.014),(r,r*.91),weights,paint))
        mesh.rings(rows,28)
        mesh.oval((sign*.28,.643,-.061),(.062,.074,.06),hand,TEAM,24)

        rows = []
        for y, x, z, rx, rz, weights in [
            (.012,.143,-.056,0.063,0.086,[(foot,1)]),(.041,.143,-.054,0.091,0.116,[(foot,1)]),
            (.108,.141,-.036,0.106,0.120,blend(foot,shin,.35)),(.20,.137,-.009,0.110,0.104,[(shin,1)]),
            (.33,.13,.006,0.116,0.114,[(shin,1)]),(.42,.127,.004,0.125,0.127,blend(shin,leg,.68)),
            (.54,.126,.006,0.140,0.148,[(leg,1)]),(.65,.119,.012,0.149,0.158,blend(leg,'pelvis',.36)),
            (.73,.112,.012,0.130,0.133,blend(leg,'pelvis',.7))]:
            rows.append(((sign*x,y,z),(rx,rz),weights,TEAM))
        mesh.rings(rows,32)

    mesh.oval((0,1.45,-.012),(.268,.27,.245),'head',TEAM,48)
    for sign in (-1,1):
        mesh.oval((sign*.108,1.473,-.243),(.065,.079,.035),'head',CREAM,24)
    return mesh
