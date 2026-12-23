#!/usr/bin/env python3
"""Writes lflists/GenesysOCG.lflist.conf, the point list of the OCG version of Genesys.

  genesys_ocg_list.py <folder of BabelCDB>

Konami of Japan has everything on its web pages, but with Japanese names and card numbers:
- the points, and the day up to which a card must have been released to be allowed;
- in the card database, the cards that were first released after that day. They get 0 copies.
YAML Yugi joins names, card numbers and passcodes. BabelCDB says which passcodes the game has.
"""
import datetime
import gzip
import html
import json
import re
import sys
import time
import unicodedata
import urllib.parse
import urllib.request

from genesys_list import CAP, ROOT, game_artworks, game_cards, game_passcodes

OUT = ROOT / "lflists/GenesysOCG.lflist.conf"
RULES = "https://www.yugioh-card.com/japan/howto/genesys/"
SEARCH = "https://www.db.yugioh-card.com/yugiohdb/card_search.action?"
YAML_YUGI = "https://dawnbrandbots.github.io/yaml-yugi/cards.json"
UNKNOWN = 5  # cards of the list that may be missing in YAML Yugi
LINE = re.compile(r"^(\d+) (\d) (\d+) --(.*)$")
ROW = re.compile(r'<tr data-original-index="\d+" data-point="\d+"[^>]*>\s*<td>.*?</td>\s*<td>(.*?)</td>\s*<td><b>(\d+)</b></td>', re.S)


def download(url):
	request = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0 (genesys-list)", "Accept-Encoding": "gzip"})
	with urllib.request.urlopen(request, timeout=120) as answer:
		data = answer.read()
		return (gzip.decompress(data) if answer.headers.get("Content-Encoding") == "gzip" else data).decode("utf-8")


def plain(name):
	"""A Japanese name without readings, and without the differences in how the sources write signs and letters."""
	name = re.sub(r"<rt>.*?</rt>|<rp>.*?</rp>|<[^>]*>", "", html.unescape(name))
	return re.sub(r"[\s・･\-－―‐−–—~〜～]", "", unicodedata.normalize("NFKC", name)).lower()


def current_list():
	"""The month of the list that counts today in Japan, its points by name, and the first day of the cards not allowed."""
	today = datetime.datetime.now(datetime.timezone(datetime.timedelta(hours=9))).date()
	links = re.findall(r'href="\?list=(\d+)"[^>]*>[^<]*?(\d+)年(\d+)月(\d+)日適用', download(RULES))
	days = {datetime.date(int(y), int(m), int(d)): number for number, y, m, d in links}
	if not (counting := [day for day in days if day <= today]):
		sys.exit(f"{RULES}: no list counts today")
	day = max(counting)
	page = download(f"{RULES}?list={days[day]}")
	rows = [(name.strip(), int(value)) for name, value in ROW.findall(page)]
	count = re.search(r'data-count="(\d+)"', page)
	points = {name: value for name, value in rows if value}
	if not count or len(rows) != int(count[1]) or len(points) < 500:
		sys.exit(f"List {days[day]}: {len(rows)} rows, {len(points)} with points, but {count and count[1]} announced")
	if not (limit := re.search(r"(\d+)年(\d+)月(\d+)日以降に新規発売", page)):
		sys.exit(f"List {days[day]}: the last release day of the allowed cards is not there any more")
	return day, points, datetime.date(*map(int, limit.groups()))


def released_since(day):
	"""Card numbers of the cards that Japan got for the first time on this day or later. Reprints don't count."""
	numbers, total, page = set(), 1, 0
	while len(numbers) < total:
		page += 1
		text = download(SEARCH + urllib.parse.urlencode({
			"ope": 1, "sess": 1, "rp": 100, "page": page, "stype": 1, "othercon": 2, "sort": 21, "request_locale": "ja",
			"releaseYStart": day.year, "releaseMStart": day.month, "releaseDStart": day.day}))
		found = re.search(r"検索結果\s*([\d,]+)件中", text)
		new = {int(n) for n in re.findall(r"card_search\.action\?ope=2&(?:amp;)?cid=(\d+)", text)} - numbers
		if not found or not new:
			sys.exit(f"Cards since {day}: page {page} is empty after {len(numbers)} of {total} cards")
		total = int(found[1].replace(",", ""))
		numbers |= new
		time.sleep(1)
	# All cards together are about 14,000: then the search has ignored the day.
	if total > 5000:
		sys.exit(f"Cards since {day}: {total}, this can't be right")
	return numbers


def main():
	game = game_cards(sys.argv[1])
	artworks = game_artworks(game)
	by_name, by_number = {}, {}
	for card in json.loads(download(YAML_YUGI)):
		number = card["konami_id"]
		if number:  # Some cards have no passcode printed: these are found by their English name.
			by_number.setdefault(number, {"name": card["name"]["en"], "codes": set()})["codes"].add(card["password"])
			if japanese := card["name"].get("ja"):
				by_name.setdefault(plain(japanese), set()).add(number)

	def passcodes(number):
		return game_passcodes(by_number[number]["name"], by_number[number]["codes"], game, artworks)

	day, points, since = current_list()
	lines, unknown = {}, []
	for name, value in points.items():
		numbers = by_name.get(plain(name), set())
		codes = passcodes(next(iter(numbers))) if len(numbers) == 1 else None
		if not codes:
			unknown.append(name)
		for code in codes or ():
			lines[code] = (3, value, game[code][1])
	if unknown:
		print(f"::warning::OCG Genesys, cards with points left out: {', '.join(unknown)}")
	if len(unknown) > UNKNOWN:
		sys.exit(1)

	late = released_since(since)
	not_in_game = 0
	for number in late:
		codes = passcodes(number) if number in by_number else None
		not_in_game += not codes
		for code in codes or ():
			if code in lines:
				sys.exit(f"{game[code][1]}: has points, but was released after {since}")
			lines[code] = (0, 0, game[code][1])

	old = OUT.read_text(encoding="utf-8") if OUT.exists() else ""
	old_values = {(m[4], int(m[2]), int(m[3])) for line in old.splitlines() if (m := LINE.match(line))}
	new_values = {(name, copies, value) for copies, value, name in lines.values()}
	title = f"{day:%Y.%m} OCG Genesys"
	last = since - datetime.timedelta(days=1)
	text = [
		f"#[{title}]", f"!{title}", f"$genesys {CAP} ocg",
		"#Yu-Gi-Oh! OCG GENESYS point list (Konami of Japan). Point cap: the number after $genesys; ocg: cards of the OCG only.",
		"#Made by tools/genesys_ocg_list.py, never edit it by hand.",
		"#Card lines: <passcode> <copies> <points> --<name>. Unlisted cards cost 0 points.",
		"#Link and Pendulum Monsters are not allowed; duels use the field without Pendulum and Extra Monster Zones.",
		"#Points",
	]
	cards = sorted(lines.items(), key=lambda x: (x[1][2], x[0]))
	text += [f"{code} {copies} {value} --{name}" for code, (copies, value, name) in cards if copies]
	text.append(f"#Not allowed yet: first released in Japan after {last}")
	text += [f"{code} 0 0 --{name}" for code, (copies, _, name) in cards if not copies]
	OUT.write_text("\n".join(text) + "\n", encoding="utf-8", newline="\n")
	print(f"{title}: {len(points)} cards with points, {len(late)} released after {last} ({not_in_game} of them not in the game)")
	for name, copies, value in sorted(new_values - old_values):
		print(f"  {name}: {value if copies else 'not allowed yet'}")


if __name__ == "__main__":
	main()
