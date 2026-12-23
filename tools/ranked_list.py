#!/usr/bin/env python3
"""Writes lflists/Ranked.lflist.conf, the ban list of the MASQPro ranking with TCG, OCG and custom cards.

  ranked_list.py [folder with World.lflist.conf]

Without a folder it downloads the current list of the World Championship from Project Ignis, which combines the TCG and
the OCG. The lines of tools/ranked_limits.txt, for custom cards or to change a limit, win over it.
"""
import re
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = "https://raw.githubusercontent.com/ProjectIgnis/LFLists/master/World.lflist.conf"
LINE = re.compile(r"^(\d+)\s+(-?\d+)\s*(?:--\s*(.*?))?\s*$")
SECTIONS = {0: "Forbidden", 1: "Limited", 2: "Semi-limited", 3: "Unlimited"}


def read(text, name):
	cards, titles = {}, 0
	for line in text.splitlines():
		titles += line.startswith("!")
		if line.startswith("$"):
			sys.exit(f"{name}: {line} is not a normal ban list")
		if m := LINE.match(line):
			cards[int(m[1])] = (int(m[2]), m[3] or "")
	if titles != 1 or len(cards) < 50:
		sys.exit(f"{name}: expected one list, found {titles} with {len(cards)} cards")
	return cards


def main():
	if len(sys.argv) > 1:
		text = (Path(sys.argv[1]) / "World.lflist.conf").read_text(encoding="utf-8-sig")
	else:
		with urllib.request.urlopen(SOURCE, timeout=30) as answer:
			text = answer.read().decode("utf-8-sig")
	cards = read(text, "World.lflist.conf")
	result = {code: count for code, (count, _) in cards.items()}
	names = {code: name for code, (_, name) in cards.items()}
	for number, line in enumerate((ROOT / "tools/ranked_limits.txt").read_text(encoding="utf-8").splitlines(), 1):
		if not line.strip() or line.startswith("#"):
			continue
		m = LINE.match(line)
		if not m or not 0 <= int(m[2]) <= 3:
			sys.exit(f"tools/ranked_limits.txt, line {number}: write <passcode> <0 to 3> --<name>")
		result[int(m[1])] = int(m[2])
		names[int(m[1])] = m[3] or names.get(int(m[1]), "")
	# The title never changes: the server finds the list by it.
	out = ["#[Ranked]", "!Ranked"]
	for count, title in SECTIONS.items():
		out.append(f"#{title}")
		out += [f"{c} {count} --{names[c]}" for c in sorted((c for c, n in result.items() if n == count), key=lambda c: (names[c], c))]
	path = ROOT / "lflists/Ranked.lflist.conf"
	path.parent.mkdir(exist_ok=True)
	path.write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")
	print(f"{path.relative_to(ROOT)}: " + ", ".join(f"{sum(n == k for n in result.values())} {v.lower()}" for k, v in SECTIONS.items()))


if __name__ == "__main__":
	main()
