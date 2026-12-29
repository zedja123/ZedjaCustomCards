# Translations of the scripts to Rust

A bot in an online room ([Multirole](https://github.com/zedja123/Multirole), `bots/`) thinks ahead by repeating the duel in a second engine,
[ygopro-core-rust](https://github.com/tsoj/ygopro-core-rust), in which the scripts are compiled Rust code. `c<passcode>.rs` is the
translation of `script/c<passcode>.lua`. The game itself and players only use the Lua scripts.

`ports.json` keeps for which version of each script the translation was made. **When a script changes, or a card is new, nothing breaks**: the bots
play without the search in duels in which that card is seen, until its translation is there and the image of the bots is built with it.
Changes to a database need nothing.

Not translated: Skill cards, and `BossBattle.cdb`, because bosses play without the search.

## Translating a card

Needs a checkout of [decklight](https://github.com/zedja123/decklight) with its submodules, Rust, and once `python scripts/data/port_cards.py oracle`
there. `docs/reference/port-cards/` in it explains how the scripts are written in Rust.

1. `python3 tools/port_cards.py check` lists what to translate.
2. Draft it: `CORE=<decklight>/third_party/ygopro-core-rust python3 tools/port_translate.py <empty folder> script/c<passcode>.lua`. The program names each
   part that it can't translate; write those by hand (`compile_error!` in the draft), and copy the file to `rust/`.
   For a small change of a script, change the translation in the same way instead: 13 of them have parts written by hand.
3. `python3 tools/port_cards.py test <decklight> <passcodes> <passcodes of official partners>` plays random duels in both engines and compares each
   message. All must be identical, and each card has to be used. `--focus` and `--decks` help with effects that seldom happen.
4. `python3 tools/port_cards.py mark <passcodes>`.
5. Multirole builds the bots with the commit of this repository in `bots/Dockerfile` (`CUSTOM_CARDS`): put the new one there.
