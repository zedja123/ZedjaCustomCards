#!/usr/bin/env python3
"""Writes lflists/Genesys.lflist.conf, the point list of the Genesys format.

  genesys_list.py <folder of BabelCDB>

Two sources, joined by Konami's card number:
- YGOPRODeck, which has a change on the day it starts to count, and the passcodes.
- Konami's own list, which can be some days late.
When they differ in a few cards, Konami is right. When they differ in many, Konami's list is still the one from before
the change, and YGOPRODeck is right. BabelCDB says which passcodes the game has.
"""
import datetime
import json
import re
import sqlite3
import sys
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "lflists/Genesys.lflist.conf"
YGOPRODECK = "https://db.ygoprodeck.com/api/v7/cardinfo.php?format=genesys&misc=yes"
KONAMI = "https://registration.yugioh-card.com/genesys/CardListSearch/PointsList"
CAP = 100
FEW = 20  # differences
LINE = re.compile(r"^(\d+) 3 (\d+) --(.*)$")


def download(url, form=None):
	data = urllib.parse.urlencode(form).encode() if form else None
	request = urllib.request.Request(url, data, {"User-Agent": "Mozilla/5.0 (genesys-list)"})
	with urllib.request.urlopen(request, timeout=120) as answer:
		return json.load(answer)


def check(points, source):
	if len(points) < 500 or not all(type(p) is int and 0 < p <= 1000 for p in points.values()):
		sys.exit(f"{source}: {len(points)} cards with points, this can't be the list")
	return points


def game_cards(folder):
	"""Passcode -> (alias, name) of the official cards."""
	cards = {}
	for path in sorted(Path(folder).glob("*.cdb")):
		if re.search("rush|skills|unofficial|goat", path.name):
			continue
		db = sqlite3.connect(path)
		for code, alias, name in db.execute("select d.id, d.alias, t.name from datas d join texts t on t.id = d.id"):
			cards[code] = (alias, name)
		db.close()
	if len(cards) < 10000:
		sys.exit(f"{folder}: {len(cards)} cards, this can't be BabelCDB")
	return cards


def game_artworks(game):
	"""Passcodes of the artworks of a card, by passcode and by name."""
	artworks = {}
	for code, (alias, name) in game.items():
		if not alias:
			artworks.setdefault(name, set()).add(code)
		if alias in game and game[alias][1] == name:
			artworks.setdefault(alias, set()).add(code)
	return artworks


def game_passcodes(name, codes, game, artworks):
	"""The passcodes that a card with this name and these passcodes has in the game."""
	# The name counts first: a passcode of another site can be the one of another card in the game.
	known = artworks.get(name) or {code for code in codes if code in game}
	known = known.union(*(artworks.get(code, ()) for code in known))
	# The client and the server find the artworks with the nearest numbers by themselves.
	return {c for c in known if not any(c != k and game[c][0] == k and abs(c - k) < 10 for k in known)}


def passcodes(card, game, artworks):
	"""The passcodes of a card in the game, and the first one if the game does not have the card yet."""
	codes = [card["id"], *(image["id"] for image in card["card_images"])]
	if beta := card["misc_info"][0].get("beta_id"):
		codes.append(beta)
	return game_passcodes(card["name"], codes, game, artworks) or {card["id"]}


def main():
	game = game_cards(sys.argv[1])
	artworks = game_artworks(game)  # also by name, because a few passcodes of YGOPRODeck are not the ones of the game

	cards = {}
	for card in download(YGOPRODECK)["data"]:
		if number := card["misc_info"][0].get("konami_id"):
			cards[number] = card
	points = {n: p for n, c in cards.items() if (p := c["misc_info"][0].get("genesys_points"))}
	check(points, "YGOPRODeck")
	result = download(KONAMI, {"currentPage": 1, "resultsPerPage": 5000, "searchTerm": ""})["Result"]
	if len(result["Results"]) != result["TotalResults"]:
		sys.exit(f"Konami: {len(result['Results'])} of {result['TotalResults']} cards")
	konami = check({c["KonamiId"]: c["Points"] for c in result["Results"] if c["Points"]}, "Konami")
	if unknown := [c["Name"] for c in result["Results"] if c["KonamiId"] not in cards]:
		print("Not in YGOPRODeck, left out:", ", ".join(unknown))

	different = sorted((n for n in points.keys() | konami.keys() if n in cards and points.get(n) != konami.get(n)),
	                   key=lambda n: cards[n]["name"])
	use_konami = len(different) <= FEW
	print(f"{len(different)} differences, {'Konami' if use_konami else 'YGOPRODeck'} counts")
	for n in different:
		print(f"  {cards[n]['name']}: YGOPRODeck {points.get(n, 0)}, Konami {konami.get(n, 0)}")
	if use_konami:
		points = {n: p for n, p in konami.items() if n in cards}

	lines = {}
	for number, value in points.items():
		for code in passcodes(cards[number], game, artworks):
			lines[code] = (value, cards[number]["name"])
	if missing := sorted(name for code, (_, name) in lines.items() if code not in game):
		print("Not in the game yet:", ", ".join(missing))
	old = OUT.read_text(encoding="utf-8") if OUT.exists() else ""
	old_values = {(m[3], int(m[2])) for line in old.splitlines() if (m := LINE.match(line))}
	new_values = {(name, value) for value, name in lines.values()}
	title = re.search(r"^!(.*)$", old, re.M)
	# The month of the last change of points, as in the titles of the other lists.
	title = title[1] if title and old_values == new_values else f"{datetime.date.today():%Y.%m} Genesys"
	text = [
		f"#[{title}]", f"!{title}", f"$genesys {CAP}",
		"#Yu-Gi-Oh! GENESYS point list (Konami). Point cap: the number after $genesys. Made by tools/genesys_list.py, never edit it by hand.",
		"#Card lines: <passcode> <copies> <points> --<name>. Unlisted cards cost 0 points.",
		"#Link and Pendulum Monsters are not allowed; duels use the field without Pendulum and Extra Monster Zones.",
		"#Points",
	]
	text += [f"{code} 3 {value} --{name}" for code, (value, name) in sorted(lines.items(), key=lambda x: (x[1][1], x[0]))]
	OUT.write_text("\n".join(text) + "\n", encoding="utf-8", newline="\n")
	print(f"{title}: {len(points)} cards, {len(lines)} passcodes")
	for name, value in sorted(new_values - old_values):
		print(f"  {name}: {value}")


if __name__ == "__main__":
	main()
