"""The directions: what one step of every slider does to the mean figure, and the 32 ways faces simply differ.

There are three kinds. Most ask the scan model for changed measures, so the change looks like one real people show.
A few mould the finished figure by hand, where the scan has no such direction. The likenesses are the main ways in
which many sampled faces differ.
"""

from dataclasses import dataclass

import numpy as np

import rig
from face import USED_DIRECTIONS
from geometry import MIRROR, smoothstep

# Kept as they are: another seed or number of samples gives every person who exists already another face.
LIKENESSES = 32
SAMPLED_FACES = 1500
SAMPLE_SEED = 7
PROBE_POINTS = 900
PROBE_SEED = 1

# Percent a measure of the body changes by for one step (body.py names them); 0 holds a measure still.
MASS = {
    "neck_w": 8, "neck_d": 7, "bust_w": 7, "bust_d": 8, "waist_w": 6, "waist_d": 5, "hip_w": 4, "hip_d": 6,
    "thigh_w": 8, "thigh_d": 8, "knee_w": 4, "knee_d": 4, "calf_w": 9, "calf_d": 8, "ankle_w": 3, "ankle_d": 3,
    "uparm_w": 15, "uparm_d": 15, "forearm_w": 10, "forearm_d": 9, "wrist_w": 4, "wrist_d": 4,
}  # fmt: skip
FAT = {
    "neck_w": 6, "neck_d": 6, "bust_w": 6, "bust_d": 9, "waist_w": 15, "waist_d": 20, "hip_w": 8, "hip_d": 9,
    "thigh_w": 11, "thigh_d": 9, "knee_w": 6, "knee_d": 6, "calf_w": 6, "calf_d": 6, "ankle_w": 3, "ankle_d": 3,
    "uparm_w": 13, "uparm_d": 13, "forearm_w": 6, "forearm_d": 6, "wrist_w": 3, "wrist_d": 3,
}  # fmt: skip
SHOULDERS = {"bust_w": 2.5, "waist_w": 0, "hip_w": 0, "neck_w": 0, "uparm_w": 1}
HIPS = {
    "hip_w": 5.5, "hip_d": 2, "waist_w": 1, "waist_d": 0, "bust_w": 0, "bust_d": 0, "thigh_w": 5, "thigh_d": 1,
    "knee_w": 0,
}  # fmt: skip
OLD_BODY = {
    "waist_w": 6, "waist_d": 9, "hip_w": 1, "hip_d": -3, "bust_w": -1, "uparm_w": -7, "uparm_d": -7,
    "forearm_w": -4, "forearm_d": -4, "thigh_w": -6, "thigh_d": -7, "calf_w": -5, "calf_d": -5, "neck_w": -3,
    "neck_d": 1,
}  # fmt: skip
OLD_FACE = {
    "hollow_l": -0.0028, "hollow_r": -0.0028, "uplip": -0.20, "lolip": -0.16, "eye_h": -0.10, "nose_l": 0.045,
    "nose_w": 0.05, "gonion": 0.02, "throat": -0.004, "brow": -0.06,
}  # fmt: skip
FAT_FACE = {
    "cheek": 0.035, "jaw": 0.055, "gonion": 0.05, "hollow_l": 0.0030, "hollow_r": 0.0030, "throat": -0.004,
}  # fmt: skip


SIDE_NAMES = ("left", "right")


@dataclass
class Direction:
    name: str
    moves: np.ndarray  # of every point of the body model, in metres a step
    joints: np.ndarray  # of the engine's joints
    # Kept to the head's points in the file. True for whatever moves nothing below the neck.
    face_only: bool


class Sliders:
    def __init__(self, figure):
        self.figure = figure
        self.gnm = figure.gnm
        self.points = figure.points
        self.joints = figure.joints
        height = self.gnm.head.points[:, 1]
        # 1 on the head, 0 below the neck, with the same blend that laid the head on the body.
        self.of_head = self.gnm.spread(smoothstep(0.125, 0.185, height))
        self.ears = self.gnm.spread(self.gnm.head.groups["ears"].astype(float))
        self.eye_line = self.joints[rig.UPPER_LID[0]][1]

    def directions(self):
        """All directions in the file's order. The reader finds a slider by its name."""
        return [
            *self.figure_sliders(),
            *self.chest_sliders(),
            *self.age_slider(),
            *self.face_sliders(),
            *self.likenesses(),
        ]

    # --- the whole figure

    def figure_sliders(self):
        figure = self.figure
        bodies = figure.bodies
        yield Direction("femininity", *figure.femininity(), False)
        yield Direction("style_real", *figure.real_look(), True)
        yield Direction("style_drawn", *figure.drawn_look(), True)
        yield Direction("mass", *figure.body_change(bodies.changed(MASS)), False)
        fat = together(figure.body_change(bodies.changed(FAT)), self.face(**FAT_FACE))
        yield Direction("fat", *fat, False)
        yield Direction("shoulders", *figure.body_change(bodies.changed(SHOULDERS, {"arm": 0.06})), False)
        yield Direction("hips", *figure.body_change(bodies.changed(HIPS, {"leg": 0.05})), False)
        limbs = bodies.bones({"knee": 0.045, "foot": 0.045, "elbow": 0.035, "hand": 0.035})
        yield Direction("limbs", *figure.body_change(limbs), False)
        yield Direction("neck", *figure.body_change(bodies.bones({"head": 0.13})), False)

        base = self.joints[rig.HEAD]
        height = self.points[:, 1]
        yield Direction("head", *self.grown(base, self.of_head * 0.045), False)
        # Broader at the skull than at the jaw, which has sliders of its own.
        skull = 0.25 + 0.75 * smoothstep(self.eye_line - 0.06, self.eye_line + 0.03, height)
        yield Direction("head_breadth", *self.grown(base, self.of_head * skull * 0.030, (1, 0, 0)), True)
        chin = figure.rig.landmark(self.points, 8)[1]
        low = self.of_head * np.clip((self.eye_line - 0.012 - height) / (self.eye_line - chin), 0, 1)
        moves = np.zeros_like(self.points)
        moves[:, 1] = -0.0050 * low
        yield Direction("face_length", *figure.moulded(moves), True)
        yield Direction("ends", *self.larger_hands_and_feet(), False)

    def grown(self, pivot, amount, axes=(1, 1, 1)):
        return self.figure.moulded((self.points - pivot) * np.array(axes) * amount[:, None])

    def larger_hands_and_feet(self, amount=0.05):
        """Both grow from wrist and ankle; feet keep their sole on the ground and hardly get higher."""
        body = self.gnm.body
        hand_names = [[name for name in body.joint_names if name.startswith(side + "_hand")] for side in SIDE_NAMES]
        foot_axes = [1, 0.4, 1]
        moves = np.zeros_like(self.points)
        joints = np.zeros_like(self.joints)
        for side, name in enumerate(SIDE_NAMES):
            wrist = self.joints[rig.WRIST[side]]
            ankle = self.joints[rig.ANKLE[side]] * [1, 0, 1]
            hand = body.held_by(*hand_names[side])[:, None]
            foot = body.held_by(name + "_foot", name + "_toe_base")[:, None]
            moves += (self.points - wrist) * hand * amount + (self.points - ankle) * foot * amount * foot_axes
            first = rig.FIRST_FINGER[side]
            in_hand = [rig.PALM[side], *range(first, first + 20)]
            joints[in_hand] = (self.joints[in_hand] - wrist) * amount
            in_foot = [pair[side] for pair in (rig.HEEL, rig.HEEL_CAP, rig.BALL, rig.TOE)]
            joints[in_foot] = (self.joints[in_foot] - ankle) * amount * foot_axes
        moves = (moves + moves[body.mirror] * MIRROR) / 2
        return moves, joints

    # --- the chest, moulded: the scan has no direction that changes it alone

    def chest_sliders(self):
        x, y, z = self.points.T
        torso = self.gnm.body.is_skin & (self.figure.bodies.measures.arm_share < 0.5) & (self.of_head < 0.05)
        ahead = smoothstep(-0.02, 0.07, z)
        moves = {name: np.zeros_like(self.points) for name in ("volume", "projection", "lift", "spacing", "fullness")}
        for sign in (1, -1):
            middle_height = self.figure.bust_height - 0.004
            across = (x - sign * 0.082) / 0.074
            above = (y - middle_height) / 0.078
            distance = across**2 + above**2
            weight = np.exp(-distance * 1.35) * ahead * torso
            tip = np.exp(-distance * 2.6) * ahead * torso
            moves["volume"] += weight[:, None] * np.array([sign * 0.0022, -0.0018, 0.0135])
            moves["projection"] += tip[:, None] * np.array([0, 0, 0.0120])
            moves["lift"] += weight[:, None] * np.array([0, 0.0085, 0.0010])
            moves["spacing"] += weight[:, None] * np.array([sign * 0.0060, 0, -0.0006])
            moves["fullness"][:, 2] += weight * np.clip(above, -1.2, 1.2) * 0.0090
        for name, move in moves.items():
            yield Direction("chest_" + name, *self.figure.moulded(move), False)

    # --- old age

    def age_slider(self):
        """The chest sinks, the belly comes, the back bows, cheeks hollow, lips thin, nose and ears grow."""
        figure = self.figure
        body = figure.body_change(figure.bodies.changed(OLD_BODY))
        face = self.face(**OLD_FACE)
        ears = figure.moulded(self.ear_growth(np.array([0.5, 1.2, 1]) * 0.07, 0))
        bow = (bowed(self.points), bowed(self.joints))
        yield Direction("age", *together(together(together(body, face), ears), bow), False)

    def ear_growth(self, axes, inward):
        """Ears growing from a middle that lies `inward` metres toward the head."""
        x = self.points[:, 0]
        left = self.figure.rig.left_ear
        growth = np.zeros_like(self.points)
        for sign, ear in ((1, left), (-1, self.gnm.body.mirror[left])):
            middle = self.points[ear].mean(0) - [sign * inward, 0, 0]
            growth += (self.points - middle) * (self.ears * (x * sign > 0))[:, None] * axes
        return growth

    # --- the face

    def face(self, **wants):
        return self.figure.face_change(self.figure.faces.changed(**wants))

    def face_sliders(self):
        def slider(name, change):
            return Direction(name, *change, True)

        yield slider("nose_width", self.face(nose_w=0.075))
        yield slider("nose_length", self.face(nose_l=0.05))
        yield slider("brow_ridge", self.face(brow_out=0.0019))
        yield slider("brow_height", self.face(brow=0.10))
        yield slider("lips", self.face(uplip=0.20, lolip=0.17))
        yield slider("mouth_width", self.face(mouth=0.065))
        yield slider("jaw", self.face(jaw=0.055, gonion=0.055, chin=0.02))
        yield slider("chin", self.face(chin_out=0.0026, chin=0.05))
        yield slider("chin_length", self.face(lower=0.05))
        yield slider("cheekbones", self.face(cheek=0.030, hollow_l=-0.0016, hollow_r=-0.0016))
        yield slider("cheeks", self.face(hollow_l=0.0026, hollow_r=0.0026, jaw=0.012))
        # The scan's direction opens the lids; the globes and what lies round them are grown by hand on top.
        yield slider("eye_size", together(self.face(eye_h=0.035, eye_w=0.0), self.larger_eyes()))
        yield slider("nose", together(self.face(nose_out=0.0018), self.larger_nose()))
        yield slider("eye_spacing", self.face(gap=0.060))
        yield slider("ears", self.figure.moulded(self.ear_growth(0.09, 0.012)))
        yield slider("eye_depth", self.figure.moulded(self.deeper_eyes()))
        yield slider("eye_tilt", self.figure.moulded(self.tilted_eyes()))
        shut = self.gnm.expressions(eyes_closed_l=1.0, eyes_closed_r=1.0)
        yield slider("eye_open", self.figure.moulded(-0.11 * shut * (self.of_head > 0.5)[:, None]))

    def round_eye(self, side, axes, inner, outer):
        """The eye's middle, and a weight that is 1 near it and fades out between two distances."""
        centre = self.joints[rig.UPPER_LID[side]]
        distance = np.linalg.norm((self.points - centre) / axes, axis=1)
        weight = (1 - smoothstep(inner, outer, distance)) * (self.of_head > 0.5)
        return centre, weight

    def larger_eyes(self):
        moves = np.zeros_like(self.points)
        for side, name in enumerate(SIDE_NAMES):
            centre, weight = self.round_eye(side, [1.2, 1.0, 1.1], 0.013, 0.036)
            weight[self.gnm.head_group(name + "_eye")] = 1
            moves += (self.points - centre) * weight[:, None] * 0.045
        return self.figure.moulded(moves)

    def larger_nose(self):
        root = self.figure.rig.landmark(self.points, 27)
        weight = self.gnm.spread(np.clip(self.gnm.head.groups["nose_region"], 0, 1).astype(float))
        return self.figure.moulded((self.points - root) * [1, 0.55, 1] * weight[:, None] * 0.030)

    def deeper_eyes(self):
        moves = np.zeros_like(self.points)
        for side, name in enumerate(SIDE_NAMES):
            _, weight = self.round_eye(side, [1.25, 0.95, 1.0], 0.012, 0.034)
            weight[self.gnm.head_group(name + "_eye")] = 1
            moves[:, 2] -= weight * 0.0016
        return moves

    def tilted_eyes(self):
        """The outer corner up and the inner one down, the lids along; the globe itself stays."""
        globes = self.gnm.head_group("left_eye") | self.gnm.head_group("right_eye")
        moves = np.zeros_like(self.points)
        for side, sign in enumerate((1, -1)):
            centre, weight = self.round_eye(side, [1.25, 0.95, 1.0], 0.012, 0.034)
            outward = np.clip((self.points[:, 0] - centre[0]) * sign / 0.016, -1.1, 1.1)
            moves[:, 1] += weight * outward * 0.0013 * ~globes
        return moves

    # --- likeness

    def likenesses(self):
        for index, identity in enumerate(self.main_differences()):
            yield Direction(f"like{index}", *self.figure.face_change(identity), True)

    def main_differences(self):
        """The main axes in which sampled faces differ from the average of their sex, one standard deviation each."""
        decoder = self.gnm.decoder
        average = [decoder.average(sex) for sex in (0, 1)]
        random = np.random.default_rng(SAMPLE_SEED)
        faces = []
        for index in range(SAMPLED_FACES):
            sex = index % 2
            group = random.integers(decoder.GROUPS)
            face = decoder.identity(sex, group, random.normal(size=decoder.latent))
            faces.append((face - average[sex])[:USED_DIRECTIONS])
        faces = np.array(faces)

        # The axes are found on the shape of the skin, not on the numbers, so an axis is large when it shows. The
        # shape is made symmetric, as the figure will be.
        head = self.gnm.head
        on_body = self.gnm.on_body
        probe = np.random.default_rng(PROBE_SEED).choice(np.nonzero(head.is_skin)[0], PROBE_POINTS, replace=False)
        on_head = {int(point): index for index, point in enumerate(on_body)}
        opposite = np.array([on_head[int(point)] for point in self.gnm.body.mirror[on_body[probe]]])
        basis = head.identity[:USED_DIRECTIONS]
        symmetric = (basis[:, probe] + basis[:, opposite] * MIRROR) / 2
        shapes = faces @ symmetric.reshape(USED_DIRECTIONS, -1)
        axes, sizes, _ = np.linalg.svd(shapes - shapes.mean(0), full_matrices=False)

        for k in range(LIKENESSES):
            along = axes[:, k] * sizes[k]
            identity = np.zeros(len(head.identity))
            # Back to identity numbers: the mix that ordinarily goes with this axis.
            identity[:USED_DIRECTIONS] = ((faces - faces.mean(0)).T @ along) / (along @ along) * along.std()
            yield identity


def together(first, second):
    return first[0] + second[0], first[1] + second[1]


def bowed(points):
    """Shoulders down and forward, the head further."""
    height = points[:, 1]
    down = -0.010 * smoothstep(1.15, 1.45, height)
    return np.c_[np.zeros(len(points)), down, 0.020 * smoothstep(1.20, 1.60, height)]
