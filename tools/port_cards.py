#!/usr/bin/env python3
"""Looks after the Rust translations of the scripts (rust/), with which the search of the bots knows the cards.

  port_cards.py check [--github]                     lists the scripts without a translation, or changed after it
  port_cards.py test <decklight> <codes> [<partners>] [--games 25] [--seed 1] [--focus a,b] [--decks a.ydk,b.ydk]
                                                     plays random duels in both engines and compares each message
  port_cards.py mark <codes>                         notes that the translations fit the scripts as they are now

Codes and partners (official cards that the tested ones need): 270000101,270000201-270000210. See rust/README.md.
"""
import argparse
import contextlib
import hashlib
import json
import os
import re
import shutil
import sqlite3
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PORTS, LIST = ROOT / "rust", ROOT / "rust/ports.json"
# Bosses play without the search, and the bots don't play with Skill cards.
WITHOUT = {27999999, 279000001}


def script_hash(path):
	"""As in bots/play.py of Multirole."""
	return hashlib.sha256(path.read_bytes().replace(b"\r\n", b"\n")).hexdigest()[:16]


def codes(text):
	out = []
	for x in filter(None, text.split(",")):
		first, _, last = x.partition("-")
		out += range(int(first), int(last or first) + 1)
	return out


def script(code):
	return ROOT / "script" / f"c{code}.lua"


def check(a):
	ports, problems = json.loads(LIST.read_text()), []
	for f in sorted((ROOT / "script").glob("c*.lua")):
		code = int(f.stem[1:])
		if code in WITHOUT:
			continue
		if not (PORTS / f"c{code}.rs").exists():
			problems.append((code, "has no translation"))
		elif ports.get(str(code)) != script_hash(f):
			problems.append((code, "changed after its translation"))
	for code, why in problems:
		print(f"::warning file=script/c{code}.lua::" if a.github else "", f"c{code}.lua {why}: the bots play without the search in duels with it", sep="")
	print(f"{len(ports)} translations, {len(problems)} scripts to translate")


def mark(a):
	ports = json.loads(LIST.read_text()) if LIST.exists() else {}
	for code in codes(a.codes):
		assert (PORTS / f"c{code}.rs").exists(), code
		ports[str(code)] = script_hash(script(code))
	LIST.write_text(json.dumps(dict(sorted(ports.items())), indent=0) + "\n")


def test(a):
	core, data = a.decklight / "third_party/ygopro-core-rust", a.decklight / "data/cache/port/diffroot"
	oracle = core / "target/oracle/libocgcore.so"
	assert oracle.exists(), f"first, in {a.decklight}: python scripts/data/port_cards.py oracle"
	# Both engines read the cards here, and the usual one its scripts, first from lua_fixes.
	databases = data / "external/BabelCDB"
	if databases.is_symlink():
		databases.unlink()
	databases.mkdir(exist_ok=True)
	for f in databases.glob("*.cdb"):
		f.unlink()
	for f in (a.decklight / "third_party/BabelCDB").glob("*.cdb"):
		(databases / f.name).symlink_to(f)
	for f in ROOT.glob("*.cdb"):
		(databases / f"release-{f.name}").symlink_to(f)  # The engine reads only some names.
	(data / "lua_fixes").unlink(missing_ok=True)
	(data / "lua_fixes").symlink_to(ROOT / "script")
	for f in PORTS.glob("c*.rs"):
		shutil.copy(f, core / "ygo-cards/src/cards")
	cards, partners = codes(a.codes), codes(a.partners)
	for c in cards:
		assert (PORTS / f"c{c}.rs").exists(), f"{c} has no translation"
	decks = [int(x) for d in filter(None, a.decks.split(",")) for x in re.findall(r"^\d+$", Path(d).read_text(), re.M)]
	used = {*cards, *partners, *decks}
	for f in databases.glob("*.cdb"):  # Other artworks have the script of their main number.
		with contextlib.closing(sqlite3.connect(f.resolve().as_uri() + "?immutable=1", uri=True)) as db:
			used.update(alias for code, alias in db.execute("select id, alias from datas where alias") if code in used)
	built = sorted(c for c in used if (core / f"ygo-cards/src/cards/c{c}.rs").exists())
	target = core / "target/custom"
	subprocess.run(["cargo", "build", "-q", "--release", "-p", "ygo-diff"], cwd=core, check=True, timeout=a.build_timeout,
	               env=os.environ | {"YGO_CARDS_ONLY": " ".join(map(str, built)), "CARGO_TARGET_DIR": str(target)})
	deck = ["--decks", a.decks] if a.decks else ["--cards", ",".join(map(str, cards + partners)), "--scripted", "0.9"]
	focus = ["--focus", a.focus] if a.focus else []
	runs = [subprocess.Popen([target / "release/ygo-diff", *deck, *focus, "--games", str(a.games), "--seed", str(a.seed + i)], text=True,
	                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=os.environ | {"YGO_ROOT": str(data), "YGO_CORE_LIB": str(oracle)})
	        for i in range(a.workers)]
	seen, fine = {}, True
	for r in runs:
		try:
			out = r.communicate(timeout=a.timeout)[0]
		except subprocess.TimeoutExpired:
			r.kill()
			out = r.communicate()[0] + "\nTIMEOUT: diff-check exceeded the configured limit\n"
		if a.log_dir:
			a.log_dir.mkdir(parents=True, exist_ok=True)
			(a.log_dir / f"diff-seed-{a.seed + runs.index(r)}.log").write_text(out)
		if r.returncode or f"{a.games}/{a.games} games identical" not in out:
			fine = False
			print(out[-3000:])
		for c, used, summoned in re.findall(r"(\d+): (\d+) activations, (\d+) summons", out):
			n = seen.setdefault(int(c), [0, 0])
			n[0] += int(used)
			n[1] += int(summoned)
	for c in cards:
		used, summoned = seen.get(c, (0, 0))
		print(f"{c}: activated {used}, summoned {summoned}" + ("" if used or summoned else "  <- not tested: use partners or decks"))
	if a.require_coverage and any(not any(seen.get(c, (0, 0))) for c in cards):
		fine = False
	print(f"{len(runs) * a.games} duels, " + ("all identical" if fine else "NOT all identical"))
	return not fine


def main():
	p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
	s = p.add_subparsers(dest="command", required=True)
	s.add_parser("check").add_argument("--github", action="store_true", help="as notes on the pull request")
	s.add_parser("mark").add_argument("codes")
	t = s.add_parser("test")
	t.add_argument("decklight", type=lambda x: Path(x).resolve())
	t.add_argument("codes")
	t.add_argument("partners", nargs="?", default="")
	t.add_argument("--games", type=int, default=25, help="games per worker")
	t.add_argument("--seed", type=int, default=1)
	t.add_argument("--focus", default="", help="cards to use whenever a choice offers them")
	t.add_argument("--decks", default="", help="two decks instead of random ones")
	t.add_argument("--workers", type=int, default=2, help="bounded parallel workers (default: 2)")
	t.add_argument("--timeout", type=int, default=180, help="seconds allowed per diff worker")
	t.add_argument("--build-timeout", type=int, default=600)
	t.add_argument("--log-dir", type=Path)
	t.add_argument("--require-coverage", action="store_true")
	a = p.parse_args()
	if a.command == "test" and min(a.games, a.workers, a.timeout, a.build_timeout) < 1:
		p.error("games, workers and timeouts must be positive")
	return {"check": check, "mark": mark, "test": test}[a.command](a)


if __name__ == "__main__":
	sys.exit(main())
