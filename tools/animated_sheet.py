#!/usr/bin/env python3
"""Turns a video of a card's art into the frame sheet of an animated card, pics/animated/<passcode>.jpg.

  animated_sheet.py <video> <passcode> [--start SECONDS] [--crossfade FRAMES]

The client reads the sheet like this, so nothing else describes it:
- frames of 128x128 pixels, left to right and then top to bottom, at most 16 per row and 16 rows;
- 24 frames per second, all of the sheet, then from the start again.
So the sheet must be full: the video is played a little slower or faster to fill the nearest full grid, and nothing
of its loop is left out. Only a video longer than 128 frames (5.3 s) is cut. A last frame that repeats the first one, as in a
video made to loop, is left out.
A frame covers the art window of the card. The video is cropped to a square at its centre.
Needs ffmpeg and Pillow. --crossfade blends the last frames into the first ones, for a video that doesn't loop.
"""
import argparse
import subprocess
import sys
import tempfile
from fractions import Fraction
from pathlib import Path

from PIL import Image, ImageChops, ImageStat

ROOT = Path(__file__).resolve().parent.parent
SIZE = 128
FPS = 24
SIDE = 16  # frames in a row or a column: 2048 pixels, which every phone takes
LONGEST = 128  # frames: a longer loop costs more memory than a card is worth


def grid(frames):
    """Columns and rows of the full grid closest to that many frames, the squarest of them."""
    return min(((c, r) for c in range(1, SIDE + 1) for r in range(1, c + 1)),
               key=lambda g: (abs(g[0] * g[1] - frames), -g[0] * g[1], g[0] - g[1]))


def difference(a, b):
    return sum(ImageStat.Stat(ImageChops.difference(a, b)).mean)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("video")
    parser.add_argument("passcode", type=int)
    parser.add_argument("--start", type=float, default=0)
    parser.add_argument("--crossfade", type=int, default=0)  # in frames of the sheet
    parser.add_argument("--output", type=Path, help="write the sheet there instead of pics/animated")
    args = parser.parse_args()

    with tempfile.TemporaryDirectory() as folder:
        subprocess.run(["ffmpeg", "-v", "error", "-ss", str(args.start), "-i", args.video, "-vf",
                        f"crop='min(iw,ih)':'min(iw,ih)',scale={SIZE}:{SIZE}:flags=lanczos", "-fps_mode", "passthrough",
                        f"{folder}/%05d.png"], check=True)
        source = [Image.open(p).convert("RGB") for p in sorted(Path(folder).glob("*.png"))]
    rate = subprocess.run(["ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries", "stream=avg_frame_rate",
                           "-of", "csv=p=0", args.video], check=True, capture_output=True, text=True).stdout
    rate = float(Fraction(rate.strip().strip(",")))
    source = source[:round(LONGEST * rate / FPS)]
    if len(source) > 2 and difference(source[-1], source[0]) <= 2 * difference(source[1], source[0]):
        source = source[:-1]
    fade = round(args.crossfade * rate / FPS)
    if args.crossfade < 0 or len(source) < 2 * fade + 2:
        sys.exit(f"Only {len(source)} frames: too short for this.")
    if fade:
        end = source[-fade:]
        source = source[:-fade]
        for i in range(fade):
            source[i] = Image.blend(end[i], source[i], (i + 1) / (fade + 1))

    columns, rows = grid(round(len(source) * FPS / rate))
    count = columns * rows
    frames = [source[i * len(source) // count] for i in range(count)]

    sheet = Image.new("RGB", (columns * SIZE, rows * SIZE))
    for i, frame in enumerate(frames):
        sheet.paste(frame, (i % columns * SIZE, i // columns * SIZE))
    output = args.output or ROOT / f"pics/animated/{args.passcode}.jpg"
    output.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(output, quality=80)
    print(f"{output}: {count} frames ({count / FPS:.1f} s), {columns}x{rows}, {output.stat().st_size / 1000:.0f} KB")


if __name__ == "__main__":
    main()
