#!/usr/bin/env python3
"""Makes human.bin, the figure all people of symbios-avatar are built from, out of Google's GNM v4.0 scan model.

    python3 -I forge.py GNM_FOLDER OUTPUT
"""

import os

# How numpy's linear algebra splits a sum over threads decides the last bit of the result, and in two places of the
# file such a last bit is all there is. The shipped file was made with eight, so eight are asked for on any machine,
# before numpy is loaded. Waiting threads sleep, so that fewer processors than threads do no harm.
os.environ["OMP_NUM_THREADS"] = "8"
os.environ["OPENBLAS_NUM_THREADS"] = "8"
os.environ["OMP_WAIT_POLICY"] = "PASSIVE"

import argparse
import sys
import time
from pathlib import Path

# With -I Python does not look in the script's own folder.
sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

from atlas import Surface
from figure import Figure
from gnm import Gnm
from reduce import reduced_half
from sliders import Sliders
from write import human_file


def main():
    parser = argparse.ArgumentParser(description="Makes human.bin out of the GNM v4.0 files.")
    parser.add_argument("gnm", type=Path, help="folder with the downloaded GNM files, see the readme")
    parser.add_argument("output", type=Path, help="the file to write")
    arguments = parser.parse_args()
    start = time.monotonic()

    def stage(text):
        print(f"{time.monotonic() - start:5.0f} s  {text}", flush=True)

    stage("reading the scan model")
    gnm = Gnm(arguments.gnm)
    stage("the mean figure and its joints")
    figure = Figure(gnm)
    stage("the lighter mesh")
    triangles, uvs = reduced_half(gnm, figure.bodies)
    surface = Surface(figure, triangles, uvs)
    stage("the sliders")
    directions = Sliders(figure).directions()
    stage("writing")
    data = human_file(figure, surface, triangles, directions)
    arguments.output.write_bytes(data)
    triangle_count = 2 * len(surface.triangles)
    stage(f"{arguments.output}: {len(data)} bytes, {len(directions)} directions, {triangle_count} triangles")


if __name__ == "__main__":
    main()
