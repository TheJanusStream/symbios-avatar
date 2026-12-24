"""The drawn surface: which triangles the figure has, and where each corner lies in the one texture.

Only the left half is laid out. Its two kinds of islands: head, torso and mouth are mirrored in themselves, so the
file holds one half of the island and the line it is mirrored at; the limbs' left and right share one island.
"""

from collections import Counter

import numpy as np

ISLANDS = ("head", "torso", "mouth", "leg", "arm", "hand", "foot", "teeth_up", "teeth_low", "tongue")
MIRRORED_IN_ITSELF = ("head", "torso", "mouth")

# Lower left corner and scale of each of the scan's islands in our texture, from 0 to 1. Packed by hand; the face
# gets the most room for its size because it is looked at from the nearest.
PLACES = {
    "head": (0.004, 0.376, 1.34),
    "torso": (0.668, 0.697, 0.67),
    "hand": (0.668, 0.462, 1.25),
    "mouth": (0.668, 0.405, 1.2),
    "leg": (0.004, 0.008, 0.985),
    "arm": (0.246, 0.008, 1.08),
    "foot": (0.504, 0.008, 1.30),
}
# Corner, width and height for the sheets that replace teeth and tongue: they are painted plain and need little.
SHEET_PLACES = {
    "teeth_up": (0.800, 0.440, 0.050, 0.012),
    "teeth_low": (0.800, 0.424, 0.050, 0.012),
    "tongue": (0.920, 0.420, 0.030, 0.030),
}
TEETH_ANGLES = np.radians(np.linspace(0, 78, 8))  # from the front teeth to the last molar that shows
TEETH_HEIGHTS = (0.0, 0.5, 1.0)
TONGUE_LENGTHS = (0.05, 0.3, 0.55, 0.8, 0.98)
TONGUE_WIDTHS = (0, 0.5, 0.95)


class Surface:
    """Triangles of the left half (as points of the body model), their texture places and islands."""

    def __init__(self, figure, triangles, uvs):
        self.rest = figure.body.points
        self.middles = np.zeros(len(ISLANDS))
        self.jaw_centre = self.behind_the_teeth(figure)
        parts = [self.skin(triangles, uvs)]
        upper = self.teeth_rows(figure.upper_teeth)
        lower = self.teeth_rows(figure.lower_teeth)
        # The two front teeth meet on the midline; write.py puts these points exactly there.
        self.front_teeth = np.unique(np.r_[upper[0], lower[0]])
        parts.append(self.sheet("teeth_up", *self.facing_out(*grid(upper))))
        parts.append(self.sheet("teeth_low", *self.facing_out(*grid(lower))))
        parts.append(self.sheet("tongue", *self.facing_up(*grid(self.tongue_rows(figure.tongue)))))
        self.triangles, self.uvs, self.islands = (np.concatenate(part) for part in zip(*parts))

    # --- the skin

    def skin(self, triangles, uvs):
        placed = np.zeros_like(uvs)
        islands = np.zeros(len(triangles), int)
        for own in connected(triangles, uvs):
            name = self.island_name(triangles[own], uvs[own])
            left, bottom, scale = PLACES[name]
            old = uvs[own]
            low = old.min((0, 1))
            if name in MIRRORED_IN_ITSELF:
                on_midline = np.abs(self.rest[triangles[own]][..., 0]) < 1e-6
                # The mouth's midline lies a hair off x = 0 in the scan. There it is the island's lower edge.
                middle = float(np.median(old[on_midline][:, 0])) if on_midline.any() else low[0]
                width = max(middle - low[0], old[..., 0].max() - middle)
                line = left + width * scale
                self.middles[ISLANDS.index(name)] = line
                placed[own, :, 0] = line + (old[..., 0] - middle) * scale
            else:
                placed[own, :, 0] = left + (old[..., 0] - low[0]) * scale
            placed[own, :, 1] = bottom + (old[..., 1] - low[1]) * scale
            islands[own] = ISLANDS.index(name)
        return triangles, placed, islands

    def island_name(self, triangles, uvs):
        """Tells the scan's islands apart by where they lie on the resting body, in metres."""
        across, height, _ = self.rest[triangles].mean((0, 1))
        if len(triangles) < 200 and height > 1.4 and uvs[..., 1].min() > 0.9:
            return "mouth"
        if height > 1.45:
            return "head"
        if across < 0.16 and height > 0.8:
            return "torso"
        if height > 1.08:
            return "arm"
        if height > 0.7:
            return "hand"
        if height < 0.1:
            return "foot"
        return "leg"

    # --- teeth and tongue: the scan has 2,800 points there, small sheets over 62 of them do

    @staticmethod
    def behind_the_teeth(figure):
        return figure.body.points[figure.upper_teeth | figure.lower_teeth][:, 2].min() - 0.002

    def teeth_rows(self, teeth):
        """A grid of points: by angle from the midline to the left, and by height, each the outermost there."""
        own = np.nonzero(teeth & (self.rest[:, 0] >= -1e-4))[0]
        x, height, z = self.rest[own].T
        z = z - self.jaw_centre
        angle = np.arctan2(x, z)
        outward = np.hypot(x, z)
        rows = []
        for wanted in TEETH_ANGLES:
            near = np.abs(angle - wanted) < 0.12
            low, high = np.percentile(height[near], [4, 96])
            row = []
            for share in TEETH_HEIGHTS:
                level = low + (high - low) * share
                miss = np.abs(height - level) + np.abs(angle - wanted) * 0.030 - outward * 0.25
                miss[~near] = 9
                row.append(own[np.argmin(miss)])
            rows.append(row)
        return np.array(rows)

    def tongue_rows(self, tongue):
        """The tongue's upper side, seen from above."""
        own = np.nonzero(tongue & (self.rest[:, 0] >= -1e-4))[0]
        x, height, z = self.rest[own].T
        rows = []
        for width in TONGUE_WIDTHS:
            row = []
            for length in TONGUE_LENGTHS:
                level = z.min() + (z.max() - z.min()) * length
                widest = x[np.abs(z - level) < 0.004].max()
                miss = np.abs(x - widest * width) + np.abs(z - level) - height * 1.2
                row.append(own[np.argmin(miss)])
            rows.append(row)
        return np.array(rows)

    def facing_out(self, triangles, uvs):
        corners = self.rest[triangles]
        outward = corners.mean(1) - [0, corners[..., 1].mean(), self.jaw_centre]
        return turned_over(triangles, uvs) if (doubled_normals(corners) * outward).sum() < 0 else (triangles, uvs)

    def facing_up(self, triangles, uvs):
        up = doubled_normals(self.rest[triangles])[:, 1].sum()
        return turned_over(triangles, uvs) if up < 0 else (triangles, uvs)

    def sheet(self, name, triangles, uvs):
        left, bottom, width, height = SHEET_PLACES[name]
        index = ISLANDS.index(name)
        # Teeth and tongue are mirrored at the left edge of their place.
        self.middles[index] = left
        placed = np.stack([left + uvs[..., 0] * width, bottom + uvs[..., 1] * height], -1)
        whole = np.array([len(set(triangle)) == 3 for triangle in triangles.tolist()])
        return triangles[whole], placed[whole], np.full(whole.sum(), index)


def doubled_normals(corners):
    return np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])


def turned_over(triangles, uvs):
    return triangles[:, ::-1], uvs[:, ::-1]


def grid(rows):
    """Triangles over a grid of points, with texture places from 0 to 1."""
    across, up = rows.shape
    triangles = []
    uvs = []
    for i in range(across - 1):
        for k in range(up - 1):
            square = [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)]
            for cut in ((0, 1, 2), (0, 2, 3)):
                corners = [square[corner] for corner in cut]
                triangles.append([rows[corner] for corner in corners])
                uvs.append([(a / (across - 1), b / (up - 1)) for a, b in corners])
    return np.array(triangles), np.array(uvs, float)


def connected(triangles, uvs):
    """The islands of a texture, as masks over the triangles: triangles that share corners there belong together."""
    parent = {}

    def root(key):
        parent.setdefault(key, key)
        while parent[key] != key:
            parent[key] = parent[parent[key]]
            key = parent[key]
        return key

    def corner(index, k):
        u, v = uvs[index, k]
        return int(triangles[index, k]), round(u * 8192), round(v * 8192)

    for index in range(len(triangles)):
        first = root(corner(index, 0))
        for k in (1, 2):
            parent[root(corner(index, k))] = first
    roots = [root(corner(index, 0)) for index in range(len(triangles))]
    return [np.array([own == island for own in roots]) for island, _ in Counter(roots).most_common()]
