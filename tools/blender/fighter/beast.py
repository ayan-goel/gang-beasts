"""Shape, skin weights and eyes of the Sprout fighter.

Everything here is plain numpy in rig space (metres, Y up, facing -Z, +X is the
beast's right); build.py turns it into Blender objects. The design is our own: a
soft gumdrop with oval eyes that have pupils and catchlights, and a pair of leaves.
"""
import numpy as np

import sdf
from rig_spec import PARTS

# Palette slots: u = (slot + .5) / 16 on a 16x1 texture the renderer repaints at runtime.
BODY, EYE_WHITE, PUPIL = 0, 6, 1

DEPTH = .94          # Front-to-back squash; a perfectly round section reads as a pillar from the side.
ARM_SPREAD = .59     # Radians the arms are raised while polygonising, so they never fuse with the hips.



class Beast:
    def __init__(self, centres, links):
        self.centres = {k: np.array(v) for k, v in centres.items()}
        self.anchor = {child: np.array(a) for child, (_, a) in links.items()}

    # ---------- implicit shape (bind pose unless posed=True) ----------
    def body(self, p):
        q = p * np.array([1, 1, 1 / DEPTH])
        # Broader crown, a small waist and a low rounded belly keep the
        # silhouette readable as the hips swing independently of the head.
        tummy = sdf.round_cone(q,(0,.635,0),(0,1.055,0),.267,.218)
        crown = sdf.ellipsoid(q,(0,1.225,-.006),(.282,.271,.283))
        return sdf.smin(tummy, crown,.105)*DEPTH

    def leg(self, p, side):
        # Stumps splay outward slightly toward the bottom and end at the rig's foot spheres (r .08 at y .12).
        return sdf.round_cone(p, (.117 * side, .5, 0), (.128 * side, .122, -.012), .107, .102)

    def arm(self, p, side, posed):
        if posed:
            p = sdf.rotate_z(p, self.anchor['right_upper_arm'] * [side, 1, 1], -ARM_SPREAD * side)
        tube = sdf.round_cone(p, (.268 * side, 1.01, 0), (.325 * side, .638, 0), .094, .080)
        # Mitten sits a little outboard of the hand collider so fists hang clear of the hips.
        mitt = sdf.ellipsoid(p, (.34 * side, .558, -.015), (.105, .115, .111))
        return sdf.smin(tube, mitt, .035)

    def arm_root(self, p, side):
        return sdf.round_cone(p, (.12 * side, 1.044, 0), (.266 * side, 1.01, 0), .094, .084)

    def field(self, p, posed=True):
        d = self.body(p)
        for side in (-1, 1):
            d = sdf.smin(d, self.leg(p, side), .045)
            # Two-stage join: a wide blend only at the shoulder root, a narrow one along the arm,
            # so the armpit is soft but the hanging arm never melts into the flank.
            d = sdf.smin(d, self.arm_root(p, side), .05)
            d = sdf.smin(d, self.arm(p, side, posed), .03)
        return d

    # ---------- skin weights ----------
    def weights(self, p):
        """Skin weights for modelling-pose points; returns (N, 15) rows summing to 1."""
        tau = .018
        chains = {'trunk': self.body(p)}
        for side, name in ((-1, 'left'), (1, 'right')):
            chains[f'{name}_leg'] = self.leg(p, side)
            chains[f'{name}_arm'] = self.arm(p, side, True)
        names = list(chains)
        d = np.stack([chains[n] for n in names], 1)
        # Soft-min membership: each vertex belongs to the part whose surface it lies on, blended
        # across fillets so shoulders and hips stretch instead of tearing.
        w = np.exp(-(d - d.min(1, keepdims=True)) / tau)
        w /= w.sum(1, keepdims=True)
        out = np.zeros((len(p), len(PARTS)))
        y = p[:, 1]
        a = self.anchor
        # Wide trunk blends let the gumdrop bend softly instead of creasing at the waist and crown.
        head = smooth(y, a['head'][1] - .07, a['head'][1] + .07)
        waist = smooth(y, a['chest'][1] - .09, a['chest'][1] + .09)
        trunk = w[:, names.index('trunk')]
        out[:, PARTS.index('head')] += trunk * head
        out[:, PARTS.index('chest')] += trunk * (1 - head) * waist
        out[:, PARTS.index('pelvis')] += trunk * (1 - waist)
        for side, name in ((-1, 'left'), (1, 'right')):
            arm = w[:, names.index(f'{name}_arm')]
            # Arm weights are measured in the bind frame so joint heights match the rig anchors.
            ay = sdf.rotate_z(p, self.anchor['right_upper_arm'] * [side, 1, 1], -ARM_SPREAD * side)[:, 1]
            elbow = smooth(ay, a[f'{name}_forearm'][1] - .045, a[f'{name}_forearm'][1] + .045)
            wrist = smooth(ay, a[f'{name}_hand'][1] - .03, a[f'{name}_hand'][1] + .03)
            out[:, PARTS.index(f'{name}_upper_arm')] += arm * elbow
            out[:, PARTS.index(f'{name}_forearm')] += arm * (1 - elbow) * wrist
            out[:, PARTS.index(f'{name}_hand')] += arm * (1 - wrist)
            leg = w[:, names.index(f'{name}_leg')]
            knee = smooth(y, a[f'{name}_shin'][1] - .04, a[f'{name}_shin'][1] + .04)
            ankle = smooth(y, a[f'{name}_foot'][1] - .03, a[f'{name}_foot'][1] + .03)
            out[:, PARTS.index(f'{name}_thigh')] += leg * knee
            out[:, PARTS.index(f'{name}_shin')] += leg * (1 - knee) * ankle
            out[:, PARTS.index(f'{name}_foot')] += leg * (1 - ankle)
        return limit_influences(out)

    def unpose(self, p, w):
        """Linear-blend-skin modelling-pose points back to the rig's standing (bind) pose."""
        out = p * w.sum(1, keepdims=True)
        for side, name in ((-1, 'left'), (1, 'right')):
            arm = sum(w[:, PARTS.index(f'{name}_{b}')] for b in ('upper_arm', 'forearm', 'hand'))
            moved = sdf.rotate_z(p, self.anchor['right_upper_arm'] * [side, 1, 1], -ARM_SPREAD * side)
            out += arm[:, None] * (moved - p)
        return out

    # ---------- eyes ----------
    def eyes(self, rings, segments):
        """Oval whites, pupils and catchlights, plus their ClosedEyes positions.

        Returns verts, closed verts, faces and per-vertex palette slots. Pupils and a
        catchlight keep the gaze readable at party-camera distance.
        """
        verts, closed, faces, slots = [], [], [], []
        U, V, H, sink = .063, .074, .016, .007
        def lid(u):
            # Closed eyes settle into a gentle downward arc just below the eye centre.
            return -.007 - .009 * (1 - np.clip(u / U, -1, 1) ** 2)
        for side in (-1, 1):
            S, eu, ev, n = self.eye_frame(side)
            def dome(u, v):
                r2 = np.clip((u / U) ** 2 + (v / V) ** 2, 0, 1)
                return (H + sink) * np.sqrt(1 - r2) - sink
            def place(u, v, h):
                return S + np.outer(u, eu) + np.outer(v, ev) + np.outer(h, n)
            def disc(cu, cv, ru, rv, nr, ns, lift, slot, shut):
                base = sum(len(x) for x in verts)
                t = np.sin(np.linspace(0, np.pi / 2, nr + 1)[1:])  # Denser rings at the rim where the dome turns.
                phi = np.linspace(0, 2 * np.pi, ns, endpoint=False)
                ru_, rv_ = np.concatenate([[0], np.repeat(t, ns)]), np.concatenate([[0], np.repeat(t, ns)])
                ph = np.concatenate([[0], np.tile(phi, nr)])
                u = cu + ru * ru_ * np.cos(ph)
                v = cv + rv * rv_ * np.sin(ph)
                verts.append(place(u, v, dome(u, v) + lift))
                cu2, cv2 = shut(u, v)
                closed.append(place(cu2, cv2, dome(cu2, cv2) + lift))
                slots.extend([slot] * len(u))
                for j in range(ns):
                    faces.append((base, base + 1 + j, base + 1 + (j + 1) % ns))
                for i in range(nr - 1):
                    for j in range(ns):
                        a0, a1 = base + 1 + i * ns + j, base + 1 + i * ns + (j + 1) % ns
                        faces.append((a0, a0 + ns, a1 + ns, a1))
            disc(0, 0, U, V, rings, segments, 0, EYE_WHITE, lambda u, v: (u, lid(u) + v * .04))
            pu, pv, pr = -.009 * side, -.003, .037
            disc(pu, pv, pr, pr, max(2, rings // 2), segments, .0022, PUPIL,
                 lambda u, v: ((u - pu) / pr * U * .93, lid((u - pu) / pr * U * .93) + (v - pv) / pr * .0062))
            # Catchlight shares the white's slot and shrinks to nothing behind the closed lid line.
            disc(pu - .010, pv + .013, .0098, .0098, 1, 8, .0036, EYE_WHITE,
                 lambda u, v: (np.zeros_like(u), np.full_like(v, lid(0.)) ))
        return np.concatenate(verts), np.concatenate(closed), faces, np.array(slots)

    def eye_frame(self, side):
        x, y = .100 * side, 1.249
        # March from the inside outward along -Z to find the face surface at this eye position.
        z = np.linspace(0, -.3, 3001)
        pts = np.stack([np.full_like(z, x), np.full_like(z, y), z], 1)
        d = self.field(pts, posed=False)
        i = np.argmax(d > 0)
        S = sdf.project(lambda q: self.field(q, posed=False), pts[i:i + 1])[0]
        n = sdf.gradient(lambda q: self.field(q, posed=False), S[None])[0]
        n /= np.linalg.norm(n)
        eu = np.array([1., 0, 0]) - n[0] * n
        eu /= np.linalg.norm(eu)
        ev = np.cross(n, eu)
        if ev[1] < 0:
            ev = -ev
        return S, eu, ev, n


def smooth(x, lo, hi):
    t = np.clip((x - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)


def limit_influences(w, n=4):
    # glTF and three.js skin with four influences; drop the weakest and renormalise.
    order = np.argsort(-w, 1)
    keep = np.zeros_like(w, bool)
    np.put_along_axis(keep, order[:, :n], True, 1)
    w = np.where(keep & (w > 1e-3), w, 0)
    return w / w.sum(1, keepdims=True)
