#!/usr/bin/env python3
"""Turns a video of a card's art into the frame sheet of an animated card, pics/animated/<passcode>.jpg.

  animated_sheet.py <video> <passcode> [--start SECONDS] [--crossfade FRAMES]

The client reads the sheet like this, so nothing else describes it:
- frames of 256x256 pixels, left to right and then top to bottom, at most 8 per row and 8 rows;
- 12 frames per second, all of the sheet, then from the start again.
A frame covers the art window of the card. The video is cropped to a square at its centre.
Needs ffmpeg and Pillow. --crossfade blends the last frames into the first ones, for a video that doesn't loop.
"""
import argparse
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
SIZE = 256
FPS = 12
SIDE = 8  # frames in a row or a column: 2048 pixels, which every phone takes


def grid(frames):
    """Columns and rows of the largest full grid with at most that many frames."""
    return max(((c, r) for c in range(1, SIDE + 1) for r in range(1, c + 1) if c * r <= frames),
               key=lambda g: (g[0] * g[1], -g[0] + g[1]))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("video")
    parser.add_argument("passcode", type=int)
    parser.add_argument("--start", type=float, default=0)
    parser.add_argument("--crossfade", type=int, default=0)
    parser.add_argument("--output", type=Path, help="write the sheet there instead of pics/animated")
    args = parser.parse_args()

    with tempfile.TemporaryDirectory() as folder:
        wanted = SIDE * SIDE + args.crossfade
        subprocess.run(["ffmpeg", "-v", "error", "-ss", str(args.start), "-i", args.video, "-vf",
                        f"fps={FPS},crop='min(iw,ih)':'min(iw,ih)',scale={SIZE}:{SIZE}:flags=lanczos",
                        "-frames:v", str(wanted), f"{folder}/%03d.png"], check=True)
        frames = [Image.open(p).convert("RGB") for p in sorted(Path(folder).glob("*.png"))]

        fade = args.crossfade
        if fade < 0 or len(frames) < 2 * fade + 2:
            sys.exit(f"Only {len(frames)} frames: too short for this.")
        if fade:
            end = frames[-fade:]
            frames = frames[:-fade]
            for i in range(fade):
                frames[i] = Image.blend(end[i], frames[i], (i + 1) / (fade + 1))

    columns, rows = grid(len(frames))
    count = columns * rows
    sheet = Image.new("RGB", (columns * SIZE, rows * SIZE))
    for i, frame in enumerate(frames[:count]):
        sheet.paste(frame, (i % columns * SIZE, i // columns * SIZE))
    output = args.output or ROOT / f"pics/animated/{args.passcode}.jpg"
    output.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(output, quality=88)
    print(f"{output}: {count} frames ({count / FPS:.1f} s), {columns}x{rows}, {output.stat().st_size / 1000:.0f} KB")
    if count < len(frames):
        print(f"Left out the last {len(frames) - count} frames, which don't fill a row.")


if __name__ == "__main__":
    main()
