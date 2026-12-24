"""Bodies from measurements: which mix of the model's body directions gives the widths and depths we ask for."""

import numpy as np

# The two bodies the mean figure lies between, in centimetres: widths (w) and depths (d) at the heights and bones
# that `Measures` reads. Chosen by eye, starting from ordinary fit adults.
WOMAN = {
    "neck_w": 10.4, "neck_d": 11.0, "bust_w": 30.0, "bust_d": 23.8, "waist_w": 24.2, "waist_d": 17.6,
    "hip_w": 35.2, "hip_d": 23.8, "thigh_w": 16.4, "thigh_d": 17.0, "knee_w": 10.4, "knee_d": 11.2,
    "calf_w": 10.3, "calf_d": 10.6, "ankle_w": 5.2, "ankle_d": 7.2, "uparm_w": 7.2, "uparm_d": 7.6,
    "forearm_w": 7.3, "forearm_d": 6.0, "wrist_w": 4.4, "wrist_d": 5.1,
}  # fmt: skip
MAN = {
    "neck_w": 12.6, "neck_d": 13.2, "bust_w": 37.0, "bust_d": 25.2, "waist_w": 29.4, "waist_d": 20.6,
    "hip_w": 34.4, "hip_d": 23.8, "thigh_w": 17.0, "thigh_d": 17.6, "knee_w": 11.6, "knee_d": 12.2,
    "calf_w": 11.8, "calf_d": 11.9, "ankle_w": 5.8, "ankle_d": 8.1, "uparm_w": 9.9, "uparm_d": 10.0,
    "forearm_w": 9.3, "forearm_d": 7.4, "wrist_w": 5.2, "wrist_d": 6.0,
}  # fmt: skip

# Changes of bone length, which no width can ask for. Named after the joint at the bone's far end, in steps of the
# model's own "skel_" numbers. Longer legs than the scan's mean, chosen by eye.
WOMAN_BONES = {"knee": 0.055, "foot": 0.055, "arm": -0.05, "head": 0.06, "elbow": 0.01, "spine_2": -0.02}
MAN_BONES = {"knee": 0.045, "foot": 0.045, "arm": 0.10, "elbow": 0.02, "hand": 0.01}

# Only the first directions are used: the later ones are small and noisy, and make lumps.
USED_DIRECTIONS = 60
# How strongly a solution is pulled toward the mean body. Larger gives plainer bodies that miss the measures by more.
CAUTION = 0.012


class Measures:
    """Widths and depths of a body, read as distances between fixed small sets of points."""

    def __init__(self, body):
        self.body = body
        self.ends = {}
        points = body.points
        x, _, z = points.T
        arm_joints = [name for name in body.joint_names if "arm" in name or "elbow" in name or "hand" in name]
        self.arm_share = body.held_by(*arm_joints)
        skin = body.is_skin & (body.groups["mouth_sock"] < 0.5)
        torso = skin & (self.arm_share < 0.5)
        left_leg = skin & (x > 0) & (self.arm_share < 0.5)
        left_arm = skin & (x > 0)

        # The heights are the resting scan's own, in metres. Behind z 0.075 there is only neck, no chin.
        self.level("neck", 1.478, torso & (z < 0.075))
        self.level("bust", 1.255, torso)
        self.level("waist", 1.07, torso)
        self.level("hip", 0.885, torso)
        self.level("thigh", 0.72, left_leg)
        self.level("knee", 0.49, left_leg)
        self.level("calf", 0.36, left_leg)
        self.level("ankle", 0.115, left_leg, 0.01)
        self.across("uparm", "left_arm", "left_elbow", 0.55, left_arm)
        self.across("forearm", "left_elbow", "left_hand", 0.25, left_arm)
        self.across("wrist", "left_elbow", "left_hand", 0.93, left_arm)

        self.names = list(self.ends)
        self.of_mean = self.read(points)

    def level(self, name, height, where, half_thickness=0.012):
        """Width and depth of a level slice, each end the mean of the four outermost points."""
        points = self.body.points
        slab = np.nonzero(where & (np.abs(points[:, 1] - height) < half_thickness))[0]

        def outermost(axis, sign):
            return slab[np.argsort(-(points[slab, axis] * sign))[:4]]

        self.ends[name + "_w"] = (outermost(0, 1), outermost(0, -1), 0)
        self.ends[name + "_d"] = (outermost(2, 1), outermost(2, -1), 2)

    def across(self, name, start, end, share, where):
        """Thickness of an arm at a share of a bone: up to down (w) and front to back (d)."""
        points = self.body.points
        a = self.body.joints[self.body.joint(start)]
        b = self.body.joints[self.body.joint(end)]
        along = (b - a) / np.linalg.norm(b - a)
        up = np.cross([0, 0, 1], along)
        up /= np.linalg.norm(up)
        middle = a + (b - a) * share
        in_slice = np.abs((points - middle) @ along) < 0.010
        nearby = np.linalg.norm(points - middle, axis=1) < 0.12
        ring = np.nonzero(where & in_slice & nearby)[0]
        for axis, suffix in ((up, "_w"), (np.array([0.0, 0.0, 1.0]), "_d")):
            value = (points[ring] - middle) @ axis
            self.ends[name + suffix] = (ring[np.argsort(-value)[:3]], ring[np.argsort(value)[:3]], axis)

    def read(self, points):
        """All measures of a body, in metres. Also takes a stack of directions and gives their changes."""
        values = []
        for first, second, axis in self.ends.values():
            apart = points[..., first, :].mean(-2) - points[..., second, :].mean(-2)
            values.append(apart[..., axis] if isinstance(axis, int) else apart @ axis)
        return np.stack(values, -1)


class Bodies:
    """Solves for body identities and builds the points and joints of one."""

    def __init__(self, body):
        self.body = body
        self.measures = Measures(body)
        shape_directions = [i for i, name in enumerate(body.identity_names) if name.startswith("body_")]
        self.shape = shape_directions[:USED_DIRECTIONS]
        self.shape_measures = self.measures.read(body.identity[self.shape])
        self.none = np.zeros(len(body.identity_names))
        self.woman = self.measured(WOMAN, WOMAN_BONES)
        self.man = self.measured(MAN, MAN_BONES)

    def solve(self, names, change):
        """The most ordinary mix of directions that changes the named measures by so many metres."""
        chosen = [self.measures.names.index(name) for name in names]
        effect = self.shape_measures[:, chosen].T * 100
        pull = CAUTION * np.eye(len(self.shape))
        return np.linalg.solve(effect.T @ effect + pull, effect.T @ (change * 100))

    def bones(self, lengths):
        """An identity that changes only bone lengths, on both sides alike."""
        identity = self.none.copy()
        for bone, amount in lengths.items():
            for side in ("left_", "right_", ""):
                name = f"skel_{side}{bone}"
                if name in self.body.identity_names:
                    identity[self.body.identity_names.index(name)] = amount
        return identity

    def measured(self, centimetres, bones):
        """The identity with the given measures and bone lengths."""
        wanted = np.array([value / 100 for value in centimetres.values()])
        chosen = [self.measures.names.index(name) for name in centimetres]
        identity = self.bones(bones)
        identity[self.shape] += self.solve(centimetres, wanted - self.measures.of_mean[chosen])
        return identity

    def changed(self, percent, bones=None):
        """The change of identity that alters measures by a percentage of their size halfway between the sexes.

        A measure given as 0 is held still; one that is left out may drift along.
        """
        chosen = [self.measures.names.index(name) for name in percent]
        woman = self.measures.read(self.shaped(self.woman)[0])
        man = self.measures.read(self.shaped(self.man)[0])
        middle = (woman + man) / 2
        change = self.bones(bones or {})
        change[self.shape] = self.solve(percent, middle[chosen] * np.array(list(percent.values())) / 100)
        return change

    def shaped(self, identity):
        """Points and joints of a body, in the pose the scan is stored in: arms out, legs straight."""
        points = self.body.points + np.tensordot(identity, self.body.identity, 1)
        joints = self.body.joints + np.tensordot(identity, self.body.joint_identity, 1)
        return points, joints
