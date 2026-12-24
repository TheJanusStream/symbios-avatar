"""The mean figure in its rest pose, and the way from a changed body or face to a change of that figure.

Everything after this file is linear: a person is the mean plus a weighted sum of directions. So the rest pose is
worked out once, on the mean, and its turns are the same for every body.
"""

import numpy as np

from body import Bodies
from face import CHOSEN, DRAWN, Faces
from geometry import MIRROR, fit_similarity, rotation, smoothstep, turn_toward
from rig import Rig

FINGERS = ("index", "middle", "ring", "pinky")

# How strongly the drawn style is laid over the scanned faces, and how much larger the head is for it. The looks at
# either end of the style slider are "real" and "drawn"; the one between was chosen from pictures.
STRENGTH, HEAD_SCALE = 0.72, 1.015
REAL_STRENGTH, REAL_HEAD_SCALE = 0.05, 1.0
DRAWN_STRENGTH, DRAWN_HEAD_SCALE = 1.0, 1.045

# The rest pose. The engine expects arms 0.70 radians below the horizontal and soles flat on the ground.
ARM_DOWN = 0.70
FOREARM_AHEAD = 0.10  # a trace of a bent elbow
THIGH_AHEAD = 0.030  # with the next, a trace of a bent knee, so a leg knows which way it folds
SHIN_BACK = 0.052
FOREARM_ROLL = 46.0  # degrees; turns the thumbs forward
FINGER_BENDS = (13, 21, 13)  # degrees at the three knuckles
FINGER_SHARE = {"index": 0.8, "middle": 1.0, "ring": 1.15, "pinky": 1.25}

# The teeth are set lower than the scan has them, so a smile shows them under the fuller upper lip.
UPPER_TEETH_MOVE = (0, -0.0050, 0.0012)
LOWER_TEETH_MOVE = (0, -0.0034, 0)
TONGUE_MOVE = (0, -0.0022, 0)

SIDES = (("left", 1), ("right", -1))


def pose(body, points, joints, turns, roll=0.0):
    """Turns joints (each in its parent's frame) and takes the skin along. `roll` turns the forearms, as degrees."""
    names = body.joint_names
    frames = []
    for i, name in enumerate(names):
        parent = body.parents[i]
        frame = np.eye(4)
        frame[:3, :3] = turns.get(name, np.eye(3))
        frame[:3, 3] = joints[i] - (joints[parent] if parent >= 0 else 0)
        if roll and name in ("left_hand", "right_hand"):
            side = name.split("_")[0]
            forearm = joints[i] - joints[body.joint(side + "_elbow")]
            sign = 1 if side == "left" else -1
            frame[:3, :3] = rotation(forearm, roll * sign) @ frame[:3, :3]
        frames.append(frame if parent < 0 else frames[parent] @ frame)

    moves = []
    for k, name in enumerate(body.rig_names):
        joint = int(body.rig_controls[k])
        frame = frames[joint]
        if roll and "elbow_twist" in name:
            # The roll is spread along the forearm's twist bones, or the wrist would wring like a cloth.
            side = name.split("_")[0]
            joint = body.joint(side + "_elbow")
            forearm = joints[body.joint(side + "_hand")] - joints[joint]
            sign = 1 if side == "left" else -1
            twist = np.eye(4)
            twist[:3, :3] = rotation(forearm, roll * body.twist_fractions[k] * sign)
            frame = frames[joint] @ twist
        to_joint = np.eye(4)
        to_joint[:3, 3] = -joints[joint]
        moves.append(frame @ to_joint)
    blended = np.einsum("jv,jab->vab", body.rig_weights, np.stack(moves))
    posed = np.einsum("vab,vb->va", blended, np.c_[points, np.ones(len(points))])[:, :3]
    return posed, np.stack([frame[:3, 3] for frame in frames])


def finger_bends(body, joints, degrees):
    """Turns that close the fingers; `degrees` gives the angle for a finger and one of its knuckles (0 to 2)."""
    turns = {}
    for side, sign in SIDES:
        across = joints[body.joint(side + "_hand_index_1")] - joints[body.joint(side + "_hand_pinky_1")]
        for finger in FINGERS:
            for knuckle in range(3):
                turns[f"{side}_hand_{finger}_{knuckle + 1}"] = rotation(across, -degrees(finger, knuckle) * sign)
    return turns


def relaxed_hands(body, joints):
    """Fingers closed to each other and softly bent, the thumb laid toward the index finger."""

    def bend(finger, knuckle):
        return FINGER_BENDS[knuckle] * FINGER_SHARE[finger]

    turns = finger_bends(body, joints, bend)
    for side, _ in SIDES:
        hand = side + "_hand"

        def at(name):
            return joints[body.joint(hand + name)]

        middle = at("_middle_4") - at("_middle_1")
        for finger, share in (("index", 0.75), ("ring", 0.6), ("pinky", 0.8)):
            first = f"_{finger}_1"
            closing = turn_toward(at(f"_{finger}_4") - at(first), middle, share, 60)
            turns[hand + first] = closing @ turns[hand + first]
        palm = np.cross(at("_index_1") - at(""), at("_pinky_1") - at(""))
        palm /= np.linalg.norm(palm)
        if palm[1] > 0:
            palm = -palm
        goal = at("_index_2") - at("_thumb_1")
        for knuckle, off_palm, share in ((1, 0.018, 0.62), (2, 0.01, 0.22), (3, 0.02, 0.25)):
            thumb = at("_thumb_4") - at(f"_thumb_{knuckle}")
            turns[f"{hand}_thumb_{knuckle}"] = turn_toward(thumb, goal + palm * off_palm, share, 60)
    return turns


def standing(body, joints):
    """The turns from the scan's pose to the engine's rest pose."""
    turns = {}
    for side, sign in SIDES:

        def bone(start, end):
            return joints[body.joint(f"{side}_{end}")] - joints[body.joint(f"{side}_{start}")]

        # Each turn is found in the world's axes and then brought into the frame of the joint it belongs to.
        down = np.array([sign * np.cos(ARM_DOWN), -np.sin(ARM_DOWN), 0])
        arm = turn_toward(bone("arm", "elbow"), down)
        elbow = turn_toward(arm @ bone("elbow", "hand"), down + np.array([0, 0, FOREARM_AHEAD]))
        turns[side + "_arm"] = arm
        turns[side + "_elbow"] = arm.T @ elbow @ arm
        whole = elbow @ arm
        fingers = whole @ bone("hand", "hand_middle_1")
        hand = turn_toward(fingers, fingers * [1, 1, 0.6])
        turns[side + "_hand"] = whole.T @ hand @ whole

        leg = turn_toward(bone("leg", "knee"), np.array([0, -1, THIGH_AHEAD]))
        knee = turn_toward(leg @ bone("knee", "foot"), np.array([0, -1, -SHIN_BACK]))
        turns[side + "_leg"] = leg
        turns[side + "_knee"] = leg.T @ knee @ leg
        # The foot undoes both, so the sole stays as flat as in the scan.
        turns[side + "_foot"] = (knee @ leg).T
    turns.update(relaxed_hands(body, joints))
    return turns


class Figure:
    """The mean of the woman and the man, and what a change of either does to it."""

    def __init__(self, gnm):
        self.gnm = gnm
        self.body = body = gnm.body
        self.faces = Faces(gnm)
        self.bodies = Bodies(body)
        names = body.joint_names
        swapped = {"left": "right", "right": "left"}
        other_side = []
        for name in names:
            side, _, rest = name.partition("_")
            other_side.append(names.index(f"{swapped[side]}_{rest}") if side in swapped else names.index(name))
        self.other_joint = other_side

        self.of_body = [self.bodies.woman, self.bodies.man]
        self.of_face = self.faces.average
        self.heads = [self.faces.styled(self.of_face[sex], STRENGTH, CHOSEN[sex]) for sex in (0, 1)]
        self.people = [self.person(sex, self.bodies.none, self.heads[sex]) for sex in (0, 1)]
        self.scan_pose = self.both_sexes(lambda sex: self.people[sex])

        self.turns = standing(body, self.scan_pose[1])
        stood, self.stood_joints = self.stand(*self.scan_pose)
        self.bust_height = stood[self.bodies.measures.ends["bust_d"][0]].mean(0)[1]
        self.rig = Rig(gnm, stood)
        self.points = stood
        self.joints = self.rig.joints(stood, self.stood_joints)
        self.lower_the_teeth()

    def lower_the_teeth(self):
        body = self.body
        teeth = self.gnm.head_group("teeth")
        height = body.points[:, 1]
        self.upper_teeth = teeth & (height >= np.median(height[teeth]))
        self.lower_teeth = teeth & ~self.upper_teeth
        self.tongue = self.gnm.head_group("tongue")
        # What every other figure of the scan is compared with: its own teeth are not lowered.
        self.as_scanned = self.points.copy()
        self.points[self.upper_teeth] += UPPER_TEETH_MOVE
        self.points[self.lower_teeth] += LOWER_TEETH_MOVE
        self.points[self.tongue] += TONGUE_MOVE

    @staticmethod
    def both_sexes(of):
        """The mean of something worked out for the woman and for the man."""
        woman, man = of(0), of(1)
        return tuple((a + b) / 2 for a, b in zip(woman, man))

    def head_on(self, points, head, scale):
        """Lays a styled head on a body: fitted at the skull, blended away down the neck."""
        on_body = self.gnm.on_body
        height = self.gnm.head.points[:, 1]
        skin = self.gnm.head.is_skin
        skull = (height > 0.20) & skin
        neck = skin & (height > 0.17) & (height < 0.19)
        fitted, turn, _ = fit_similarity(head[skull], points[on_body][skull])
        # It grows from the top of the neck, not from its middle, so a larger head keeps its neck's length.
        laid = fitted * scale * head @ turn.T
        laid += points[on_body][neck].mean(0) - laid[neck].mean(0)
        share = smoothstep(0.125, 0.185, height)[:, None]
        result = points.copy()
        result[on_body] = points[on_body] * (1 - share) + laid * share
        return result

    def person(self, sex, change, head, head_scale=HEAD_SCALE):
        """One sex's body, changed or not, with a head on it, in the scan's pose."""
        points, joints = self.bodies.shaped(self.of_body[sex] + change)
        return self.head_on(points, head, head_scale), joints

    def stand(self, points, joints):
        """Brings a figure into the rest pose and makes its two sides the same."""
        return self.symmetric(*pose(self.body, points, joints, self.turns, FOREARM_ROLL))

    def symmetric(self, points, joints):
        points = (points + points[self.body.mirror] * MIRROR) / 2
        joints = (joints + joints[self.other_joint] * MIRROR) / 2
        return points, joints

    def finished(self, points, joints):
        """From the scan's pose and joints to the rest pose and the engine's joints."""
        points, joints = self.stand(points, joints)
        return points, self.rig.joints(points, joints)

    # --- what a change does to the mean figure: moves of all points and of the engine's joints

    def change(self, of, step):
        """The change per step, taken half forward and half back around both sexes."""

        def slope(sex):
            (points, joints), (points_back, joints_back) = of(sex, step), of(sex, -step)
            return (points - points_back) / (2 * step), (joints - joints_back) / (2 * step)

        points, joints = self.both_sexes(slope)
        points, joints = self.finished(self.scan_pose[0] + points, self.scan_pose[1] + joints)
        return points - self.as_scanned, joints - self.joints

    def body_change(self, identity):
        return self.change(lambda sex, step: self.person(sex, identity * step, self.heads[sex]), 0.5)

    def face_change(self, identity):
        def of(sex, step):
            head = self.faces.styled(self.of_face[sex] + identity * step, STRENGTH, CHOSEN[sex])
            points, joints = self.people[sex]
            return self.head_on(points, head, HEAD_SCALE), joints

        return self.change(of, 0.7)

    def femininity(self):
        """Half the way from the man to the woman."""
        woman, man = (self.finished(*self.symmetric(*person)) for person in self.people)
        return (woman[0] - man[0]) / 2, (woman[1] - man[1]) / 2

    def look_change(self, strength, styles, head_scale):
        """What another style of the head does."""

        def of(sex):
            head = self.faces.styled(self.of_face[sex], strength, styles[sex])
            return self.person(sex, self.bodies.none, head, head_scale)

        points, joints = self.finished(*self.both_sexes(of))
        return points - self.as_scanned, joints - self.joints

    def real_look(self):
        return self.look_change(REAL_STRENGTH, CHOSEN, REAL_HEAD_SCALE)

    def drawn_look(self):
        return self.look_change(DRAWN_STRENGTH, DRAWN, DRAWN_HEAD_SCALE)

    def moulded(self, moves):
        """Plain moulding of the finished figure, for what no direction of the scan names."""
        moves = (moves + moves[self.body.mirror] * MIRROR) / 2
        joints = self.rig.joints(self.points + moves, self.stood_joints)
        return moves, joints - self.rig.joints(self.points, self.stood_joints)
