"""The engine's 85 joints on the figure, and how much each point of the skin hangs on each of them.

The order of the joints is the engine's (JOINTS, FIRST_DIGIT, FIRST_LID, PAIRS in src/human/template.rs). It must
not change here alone.
"""

import numpy as np

from geometry import ball, fit_similarity, rotation

JOINTS = 85
PELVIS, WAIST, CHEST, GIRDLE, NECK, HEAD, CROWN, JAW, CHIN = 0, 1, 4, 7, 10, 15, 22, 23, 32
# The paired joints: left, right.
HIP, KNEE, ANKLE = (3, 2), (6, 5), (9, 8)
HEEL, HEEL_CAP, BALL, TOE = (14, 13), (20, 18), (21, 19), (31, 30)
CLAVICLE, SHOULDER, ELBOW, WRIST, PALM = (12, 11), (17, 16), (29, 28), (34, 33), (36, 35)
BROW, MOUTH_CORNER = (24, 25), (26, 27)
FIRST_FINGER = (37, 57)
UPPER_LID, LOWER_LID, GLOBE = (77, 79), (78, 80), (81, 82)
JAW_CORNER = (83, 84)
PAIRS = (
    HIP, KNEE, ANKLE, HEEL, HEEL_CAP, BALL, TOE, CLAVICLE, SHOULDER, ELBOW, WRIST, PALM, BROW, MOUTH_CORNER,
    UPPER_LID, LOWER_LID, GLOBE, JAW_CORNER,
)  # fmt: skip
FINGERS = ("index", "middle", "ring", "pinky", "thumb")

# The scan's joints, as the engine's: first those on the midline, then the paired ones.
CENTRAL = {
    "hips": PELVIS, "spine_1": WAIST, "spine_2": CHEST, "spine_3": GIRDLE, "neck": NECK, "head": HEAD,
    "left_eye": HEAD, "right_eye": HEAD,
}  # fmt: skip
PAIRED = {
    "shoulder": CLAVICLE, "arm": SHOULDER, "elbow": ELBOW, "hand": WRIST, "leg": HIP, "knee": KNEE, "foot": ANKLE,
    "toe_base": BALL,
}  # fmt: skip

# A mouth corner's joint does not sit in the corner but this far behind it, so that turning it draws an arc.
SMILE_REACH = 0.030
# How strong an expression of the scan is read, and the turn (degrees) of the engine's joint that it stands for. The
# axis and the 22 degrees of a full smile are SMILE_AXIS in src/rig/skin.rs and CORNER_GAIN in
# src/face/expression.rs, the 10 of a raised brow is BROW_GAIN there.
JAW_PROBE = 0.55
SMILE_TURN = 22 * 0.85
SMILE_AXIS = (0.330, 0.430, 0.840)
BROW_TURN = -10


def mirrored_joints():
    """For every joint, the one on the other side."""
    other = np.arange(JOINTS)
    fingers = [(FIRST_FINGER[0] + i, FIRST_FINGER[1] + i) for i in range(20)]
    for a, b in [*PAIRS, *fingers]:
        other[a], other[b] = b, a
    return other


def on_midline(point):
    return point * [0, 1, 1]


class Rig:
    def __init__(self, gnm, standing):
        self.gnm = gnm
        self.body = body = gnm.body
        self.rest = rest = body.points
        self.landmark_points = gnm.on_body[gnm.landmark_points]
        self.on_head = gnm.spread(gnm.head.is_skin)
        # The balls of the eyes, by their whites; the cornea bulges.
        whites = gnm.head_group("scleras")
        self.eyes = [np.nonzero(gnm.head_group(f"{side}_eye") & whites)[0] for side in ("left", "right")]
        # The two rows of teeth are told apart on the standing figure. In the scan's own pose the line between them
        # falls elsewhere, and the jaw's angle with it.
        teeth = gnm.head_group("teeth")
        height = standing[:, 1]
        self.lower_teeth = np.nonzero(teeth & (height < np.median(height[teeth])))[0]
        self.left_ear = np.nonzero(gnm.head_group("ears") & (rest[:, 0] > 0))[0]

        # Sets of points a joint is the middle of. Those on the right are the mirror images of the left's.
        top = np.nonzero(self.on_head)[0][np.argmax(rest[self.on_head, 1])]
        self.crown = np.nonzero(self.on_head & (np.linalg.norm(rest - rest[top], axis=1) < 0.03))[0]
        ear = rest[self.left_ear].mean(0)
        self.hinge = np.array([0, ear[1] - 0.014, ear[2] + 0.014])  # the jaw turns just below and before the ear
        beside = [0.066, self.hinge[1], self.hinge[2]]
        self.hinge_skin = np.nonzero(self.on_head & (np.linalg.norm(rest - beside, axis=1) < 0.012))[0]
        left_foot = np.nonzero(body.is_skin & (body.held_by("left_foot", "left_toe_base") > 0.6))[0]
        self.feet = []
        for foot in (left_foot, np.sort(body.mirror[left_foot])):
            behind = foot[np.argsort(rest[foot, 2])[:12]]
            tip = foot[np.argsort(-rest[foot, 2])[:12]]
            self.feet.append((behind, tip))

    def landmark(self, points, index):
        """One of the 68 landmarks, on the body model's points."""
        return (points[self.landmark_points[index]] * self.gnm.landmark_shares[index][:, None]).sum(0)

    def smile_pivot(self, points, side):
        corner = self.landmark(points, (54, 48)[side])
        sign = (1, -1)[side]
        return corner + SMILE_REACH * np.array([-0.784 * sign, 0.592, 0])

    def joints(self, points, scan_joints):
        """The engine's joints of a figure in the rest pose: the scan's own, or the middles of sets of points."""
        o = np.zeros((JOINTS, 3))

        def scan(name):
            return scan_joints[self.body.joint(name)]

        def middle(places):
            return points[places].mean(0)

        for name, joint in CENTRAL.items():
            if not name.endswith("_eye"):
                o[joint] = on_midline(scan(name))
        o[CROWN] = on_midline(middle(self.crown)) - [0, 0.012, 0]
        o[JAW] = on_midline((middle(self.hinge_skin) + middle(self.body.mirror[self.hinge_skin])) / 2)
        o[CHIN] = on_midline(self.landmark(points, 8)) - [0, -0.006, 0.020]

        for side, name in enumerate(("left_", "right_")):
            brow = self.landmark(points, (24, 19)[side])
            o[BROW[side]] = [brow[0], o[HEAD][1] + (brow[1] - o[HEAD][1]) * 0.55, o[HEAD][2] - 0.010]
            o[MOUTH_CORNER[side]] = self.smile_pivot(points, side)
            o[JAW_CORNER[side]] = o[MOUTH_CORNER[side]]
            for scan_name, pair in PAIRED.items():
                o[pair[side]] = scan(name + scan_name)

            # The foot's joints lie on fixed heights over the ground, where the engine looks for the sole.
            behind, tip = (middle(places) for places in self.feet[side])
            ankle = scan(name + "foot")
            o[HEEL_CAP[side]] = behind * [1, 0, 1] + [0, 0.013, 0.020]
            o[HEEL[side]] = [ankle[0], 0.022, ankle[2] * 0.6 + behind[2] * 0.4 + 0.006]
            o[BALL[side]] = scan(name + "toe_base") * [1, 0, 1] + [0, 0.022, 0]
            o[TOE[side]] = tip * [1, 0, 1] + [0, 0.022, -0.018]

            o[PALM[side]] = scan(name + "hand") * 0.62 + scan(name + "hand_middle_1") * 0.38
            for finger, finger_name in enumerate(FINGERS):
                for knuckle in range(4):
                    joint = FIRST_FINGER[side] + finger * 4 + knuckle
                    o[joint] = scan(f"{name}hand_{finger_name}_{knuckle + 1}")

            eye = ball(points[self.eyes[side]])[0]
            o[UPPER_LID[side]] = o[LOWER_LID[side]] = o[GLOBE[side]] = eye
        return o

    # --- the skin's hold on the joints

    def weights(self):
        """The share of every joint in every point, and the angles that shut the upper and the lower lid."""
        weights = self.scan_weights()
        face, swing = self.face_shares()
        on_head = weights[:, HEAD].copy()
        weights[:, HEAD] = on_head * (1 - face.sum(1))
        weights += face * on_head[:, None]
        weights = (weights + weights[self.body.mirror][:, mirrored_joints()]) / 2
        return weights, swing

    def scan_weights(self):
        """The scan's own weights, each bone's given to the engine's joint at its place."""
        weights = np.zeros((len(self.rest), JOINTS))
        for name, held in zip(self.body.rig_names, self.body.rig_weights):
            if name in CENTRAL:
                joint = CENTRAL[name]
            else:
                side, bone = name.split("_", 1)
                side = 0 if side == "left" else 1
                bone = bone.split("_twist")[0]
                if bone in PAIRED:
                    joint = PAIRED[bone][side]
                else:
                    _, finger, knuckle = bone.split("_")
                    joint = FIRST_FINGER[side] + 4 * FINGERS.index(finger) + int(knuckle) - 1
            weights[:, joint] += held
        return weights

    def turned(self, axis, degrees, pivot):
        """How the resting points move when all of them turn about a pivot."""
        return (self.rest - pivot) @ rotation(axis, degrees).T + pivot - self.rest

    @staticmethod
    def share(move, whole, softness):
        """How much of a whole turn a point makes in an expression. `softness` (metres) quiets tiny moves."""
        return np.clip((move * whole).sum(1) / ((whole * whole).sum(1) + softness**2), 0, 1)

    def evened(self, values, rounds=5):
        """Evens a share out over the skin of the head, so no edge of it shows in a pose."""
        triangles = self.body.triangles
        edges = np.concatenate([triangles[:, [k, (k + 1) % 3]] for k in range(3)])
        a, b = edges[self.on_head[edges].all(1)].T
        count = np.bincount(np.r_[a, b], minlength=len(values))
        for _ in range(rounds):
            total = np.bincount(a, values[b], len(values)) + np.bincount(b, values[a], len(values))
            values = np.where(count > 0, 0.5 * values + 0.5 * total / np.maximum(count, 1), values)
        return values

    def jaw_angle(self):
        """How far the scan's jaw turns in a full jaw_drop, read off the lower teeth, which are rigid."""
        move = self.gnm.expressions(jaw_drop=1.0)
        length = np.linalg.norm(move[self.lower_teeth], axis=1)
        lower = self.lower_teeth[length > 0.6 * length.max()]
        _, turn, _ = fit_similarity(self.rest[lower], self.rest[lower] + move[lower])
        return float(np.arctan2(turn[2, 1], turn[2, 2]))

    def face_shares(self):
        """What the face's joints take from the head's.

        GNM's named expressions show how the skin moves with jaw, lids, brows and smile. Each point gets the share
        of the joint's turn that comes nearest to that.
        """
        rest = self.rest
        expression = self.gnm.expressions
        shares = np.zeros((len(rest), JOINTS))
        jaw_turn = self.turned([1, 0, 0], np.degrees(self.jaw_angle()) * JAW_PROBE, self.hinge)
        jaw = self.share(expression(jaw_drop=JAW_PROBE), jaw_turn, 0.0006) * (rest[:, 1] < self.hinge[1] + 0.03)

        smiles = []
        for side, letter in enumerate("lr"):
            sign = (1, -1)[side]
            axis = [SMILE_AXIS[0], SMILE_AXIS[1] * sign, SMILE_AXIS[2] * sign]
            smile = expression(**{f"lip_corner_puller_{letter}": 1.0, f"cheek_raiser_{letter}": 0.35})
            turn = self.turned(axis, SMILE_TURN, self.smile_pivot(rest, side))
            smiles.append(self.share(smile, turn, 0.0030) * (rest[:, 0] * sign > 0))
            mark = self.landmark(rest, (24, 19)[side])
            lift = expression(**{f"inner_brow_raiser_{letter}": 0.8, f"outer_brow_raiser_{letter}": 0.8})
            turn = self.turned([1, 0, 0], BROW_TURN, np.array([mark[0], mark[1] - 0.02, 0.02]))
            shares[:, BROW[side]] = self.share(lift, turn, 0.0012)

        swing = np.zeros(2)
        for side, letter in enumerate("lr"):
            closing = expression(**{f"eyes_closed_{letter}": 1.0})
            centre = ball(rest[self.eyes[side]])[0]
            upper, lower, angles = self.lid_shares(closing, centre)
            shares[:, UPPER_LID[side]] = upper
            shares[:, LOWER_LID[side]] = lower
            swing += angles / 2

        # The lower lip is the softest part that must follow the jaw whole.
        lip = np.nonzero(self.gnm.head_group("lower_lip") & self.on_head)[0]
        jaw = np.clip(jaw / np.percentile(jaw[lip], 80), 0, 1)
        lids = shares[:, UPPER_LID[0] : LOWER_LID[1] + 1].sum(1)
        for brow in BROW:
            shares[:, brow] *= 1 - lids

        # A mouth corner follows the jaw by one share and a smile by another. Two joints there carry their product:
        # one turns with the smile alone, one with the smile and the jaw.
        smiles = [self.evened(smile) for smile in smiles]
        jaw = self.evened(jaw)
        shares[:, JAW] = jaw
        for side in (0, 1):
            corner = smiles[side] * (1 - lids)
            shares[:, JAW_CORNER[side]] = corner * jaw
            shares[:, MOUTH_CORNER[side]] = corner * (1 - jaw)
            shares[:, JAW] -= corner * jaw
            shares[:, BROW[side]] *= 1 - corner
        shares /= np.maximum(shares.sum(1), 1)[:, None]
        return shares, swing

    def lid_shares(self, closing, centre):
        """The two lids' shares when an eye shuts, and the angles of their edges."""
        local = self.rest - centre
        near = (np.linalg.norm(local, axis=1) < 0.030) & self.on_head & (local[:, 2] > -0.004)

        def angle(points):
            return np.arctan2(points[:, 1], points[:, 2])

        sinks = (angle(local) - angle(local + closing)) * near
        moving = np.linalg.norm(closing, axis=1) > 0.002
        # Percentiles instead of extremes: single points at the corners of the eye turn too far.
        down = np.percentile(sinks[near & moving], 98)
        up = -np.percentile(sinks[near], 1)
        upper = self.share(closing, self.turned([1, 0, 0], np.degrees(down), centre), 0.0006) * near * (sinks > 0)
        lower = self.share(closing, self.turned([1, 0, 0], -np.degrees(up), centre), 0.0006) * near * (sinks < 0)
        return upper, lower, np.array([down, up])


def heaviest_four(weights):
    """The engine takes four joints a point, as bytes that add up to 255."""
    joints = np.argsort(-weights, 1)[:, :4]
    held = np.take_along_axis(weights, joints, 1)
    held /= held.sum(1, keepdims=True)
    whole = np.floor(held * 255 + 0.5).astype(int)
    whole[:, 0] += 255 - whole.sum(1)
    return joints, whole
