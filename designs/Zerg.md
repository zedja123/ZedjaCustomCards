# Zerg-style archetype (working title)

Stage: 9, play and revise · Next choice: Miguel plays the test deck; then one change at a time

## In the user's words

2026-12-29:

> An archetype that plays like the Zerg faction from StarCraft. The Drone (Worker/Builder) mutates into structures
> that unlocks new Zerg units (I was thinking on extra deck monsters with contact fusion)

> I enjoy Fur Hire, Runick, Melffy, Beetrooper, Ritual Beast, Paleozoic

> I was thinking on that continuous thing already, maybe a field spell (Hatchery) with the ability to spawn Larva and
> use these to contact into extra deck Fusion Monsters. So it goes with A.

> 1\. Token
> 2\. I think a mix of the two, a fast replenishing toolbox. I was thinking on the ED monsters going to ED if they leave
> the field (and can't be negated).

> Runick Hugin returns when destroyed by battle or effect, so it's supported but it should be when it leaves by anything.
> I think too that ultralisk should have its own structure too, and there would be 5 structures.
> I was thinking too on upgrading structures with counters, what do you think?

> I would like B. (counters on every structure)

> Hatchery: Replacement
> Ultralisk: Breaker

> I think the hatchery should find Queen, the ED monsters should be the deck toolbox, removal, etc, like the Paleozoic
> cards

> Do you think the queen should quick effect tribute larva to summon drone from deck?
> Also, what do you think about the hatchery returning drones (or structures) to bot deck?

> Zerglings should also get bonus by spawning pool evolution counters?
> Others structure approved.
> O think nydus should be a quick play spell or trap.

> I think "using it's own procedure" is not standard PSCT. I think it should fusion summon, and since it's own procedure
> already states that must be special summoned from ED by tributing while you control, it doesn't have to state it again.

> Fix 1 and 2 approved.
> We can lock the larva out of everything and only let fusion? Would tributing to summon drone be locked too? I think we
> should proof shield this larva to becoming fodder to link decks for example.

> Agreed on the pure Zerg deck.

What these six share (Claude's reading, not confirmed): many small monsters, Extra Deck monsters without a card like
"Polymerization" (Runick, Ritual Beast), and plays in the opponent's turn (Melffy, Ritual Beast, Runick, Paleozoic).

## The rule (A, chosen)

The Field Spell "Hatchery" spawns Larvae. A Drone is used up and becomes a structure, a face-up Continuous Trap. Larvae
are used up for the Contact Fusion of a unit from the Extra Deck, if you control the structure that the unit needs.
The price: the Drone, the Spell & Trap Zones, and dependence on Hatchery.

The Larva is a Token. Tokens never reach the GY, so units are summoned "by Tributing" Larvae.

Every unit: "If this face-up card would leave the field, return it to the Extra Deck instead." Like the same clause of
"Dark Magician of Chaos" (banish instead), it starts no Chain and applies while the effects are negated (Q&A #23305,
"Skill Drain"). Nearest official card: "Hugin the Runick Wings", which returns
itself only when destroyed. Here it is whenever it leaves the field, for any reason (Miguel). Claude's reading: only the return cannot
be negated; the other effects of the units can.

## Good at / Cannot do / Strength

- A fast replenishing toolbox: Larvae come back each turn, and units return to the Extra Deck to be used again.
- Cannot negate. Weak to the loss of Hatchery and the structures, and to effects that stop Special Summons.
- Strength to aim at: about Beetrooper (Claude's choice, not confirmed).
- Limits needed because units come back: each unit once per turn, and a fixed number of Larvae per turn.

## Roles (proposed)

| Role | Card | Type |
|---|---|---|
| Engine: Larvae each turn | Hatchery | Field Spell |
| Starter: finds Hatchery, or becomes a structure from the Deck | Drone | Monster |
| Second source of Larvae | Queen | Monster |
| Unlocks Zerglings | Spawning Pool | Continuous Trap |
| Unlocks Hydralisk | Hydralisk Den | Continuous Trap |
| Unlocks Mutalisk | Spire | Continuous Trap |
| Unlocks Ultralisk | Ultralisk Cavern | Continuous Trap |
| Summons a unit in the opponent's turn | Nydus Network | Trap or Quick-Play Spell |
| 1 Larva: pressure and speed | Zerglings | Fusion |
| 2 Larvae: destroys monsters | Hydralisk | Fusion |
| 2 Larvae: answers Spells/Traps, attacks past monsters | Mutalisk | Fusion |
| 3 Larvae: finisher | Ultralisk | Fusion |

## Upgrades with counters (B, chosen)

- **A. Only on Hatchery** (recommended, refused): grows as Hatchery, Lair, Hive. 1 counter, once per turn, when a unit is summoned
  from the Extra Deck. Counters give more Larvae, and one can be removed to save Hatchery from destruction.
- **B. On every structure** (chosen): each one improves its own unit. Up to 5 counts to follow, slower.
- Counters improve; they do not unlock units, because the structures already do that. No counters on units, which would lose
  them when they return.

## Cards (12 approved by Miguel 2026-12-29; second version and "Zerg Metamorphosis" 2026-12-30; data for `cdb.py new` in Zerg.json)

**Zerg Drone** (Level 2, EARTH Insect, ATK 500/DEF 800)

> If this card is Normal or Special Summoned: You can add 1 "Zerg Hatchery" or 1 "Zerg Nydus Network" from your Deck to your hand. During your Main Phase: You can Tribute this card; place 1 "Zerg" Continuous Trap from your Deck face-up in your Spell & Trap Zone. You can only use each effect of "Zerg Drone" once per turn.

**Zerg Queen** (Level 4, EARTH Insect, ATK 1500/DEF 2000)

> If you control a "Zerg" card: You can Special Summon this card from your hand. If this card is Normal or Special Summoned: You can Special Summon 1 "Larva Token" (Insect/EARTH/Level 1/ATK 0/DEF 0), also you cannot Special Summon from the Extra Deck for the rest of this turn, except "Zerg" monsters. During the Main Phase (Quick Effect): You can Tribute 1 "Larva Token"; Special Summon 1 "Zerg Drone" from your Deck. During your opponent's Main Phase (Quick Effect): You can Fusion Summon 1 Fusion Monster from your Extra Deck that mentions a "Zerg" Continuous Trap you control, using monsters you control as material. "Larva Tokens" cannot be Tributed for a Tribute Summon, or used as material for a Fusion, Synchro, or Link Summon, except for a "Zerg" monster. You can only use each effect of "Zerg Queen" once per turn.

**Zerg Zerglings** (Level 2, EARTH Insect, ATK 1200/DEF 400)

> 1 "Larva Token"
> Must be either Fusion Summoned with the effect of a "Zerg" card, or Special Summoned (from your Extra Deck) by Tributing the above card while you control "Zerg Spawning Pool". You can only Special Summon "Zerg Zerglings" once per turn. If this face-up card would leave the field, return it to the Extra Deck instead. (Quick Effect): You can remove 2 Evolution Counters from 1 "Zerg" card you control; return this card to the Extra Deck. You can only use this effect of "Zerg Zerglings" once per turn. If this card is Special Summoned: You can activate 1 of these effects;
>
> ● Target 1 Spell/Trap your opponent controls; destroy it.
>
> ● Target 1 card in your opponent's GY; banish it.

**Zerg Hydralisk** (Level 5, EARTH Insect, ATK 2000/DEF 1000)

> "Larva Token" + "Larva Token"
> Must be either Fusion Summoned with the effect of a "Zerg" card, or Special Summoned (from your Extra Deck) by Tributing the above cards while you control "Zerg Hydralisk Den". You can only Special Summon "Zerg Hydralisk(s)" once per turn. If this face-up card would leave the field, return it to the Extra Deck instead. (Quick Effect): You can remove 2 Evolution Counters from 1 "Zerg" card you control; return this card to the Extra Deck. You can only use this effect of "Zerg Hydralisk" once per turn. If this card is Special Summoned: You can target 1 monster your opponent controls; destroy it.

**Zerg Mutalisk** (Level 5, WIND Insect, ATK 1800/DEF 1200)

> "Larva Token" + "Larva Token"
> Must be either Fusion Summoned with the effect of a "Zerg" card, or Special Summoned (from your Extra Deck) by Tributing the above cards while you control "Zerg Spire". You can only Special Summon "Zerg Mutalisk(s)" once per turn. If this face-up card would leave the field, return it to the Extra Deck instead. (Quick Effect): You can remove 2 Evolution Counters from 1 "Zerg" card you control; return this card to the Extra Deck. You can only use this effect of "Zerg Mutalisk" once per turn. If this card is Special Summoned: You can target 1 card your opponent controls; return it to the hand.

**Zerg Ultralisk** (Level 10, EARTH Insect, ATK 3500/DEF 3000)

> "Larva Token" + "Larva Token" + "Larva Token"
> Must be either Fusion Summoned with the effect of a "Zerg" card, or Special Summoned (from your Extra Deck) by Tributing the above cards while you control "Zerg Ultralisk Cavern". You can only Special Summon "Zerg Ultralisk(s)" once per turn. If this face-up card would leave the field, return it to the Extra Deck instead. (Quick Effect): You can remove 2 Evolution Counters from 1 "Zerg" card you control; return this card to the Extra Deck. You can only use this effect of "Zerg Ultralisk" once per turn. If this card is Special Summoned: You can destroy cards your opponent controls, up to the number of "Zerg" Continuous Traps you control.

**Zerg Hatchery** (field spell)

> When this card is activated: You can add 1 "Zerg Queen" from your Deck to your hand. Each time a "Zerg" Fusion Monster(s) is Special Summoned to your field, place 1 Evolution Counter on this card (max. 3). During your Main Phase: You can Special Summon up to 2 "Larva Tokens" (Insect/EARTH/Level 1/ATK 0/DEF 0), then you can place 1 "Zerg Drone" or 1 "Zerg" Continuous Trap from your GY on the bottom of your Deck, also you cannot Special Summon from the Extra Deck for the rest of this turn, except "Zerg" monsters. If a "Zerg" Fusion Monster(s) you control leaves the field: You can remove any number of Evolution Counters from this card; Special Summon that many "Larva Tokens". "Larva Tokens" cannot be Tributed for a Tribute Summon, or used as material for a Fusion, Synchro, or Link Summon, except for a "Zerg" monster. You can only use each effect of "Zerg Hatchery" once per turn.

**Zerg Spawning Pool** (continuous trap)

> You can only control 1 "Zerg Spawning Pool". If you control "Zerg Hatchery", you can activate this card from your hand. Each time a "Zerg" Fusion Monster(s) is Special Summoned to your field, place 1 Evolution Counter on this card (max. 5). "Zerg Zerglings" you control gains these effects, based on the number of Evolution Counters on this card.
>
> ● 1+: This card can make a second attack during each Battle Phase.
>
> ● 3+: When you activate this card's effect, you can activate both of the listed effects, in sequence, instead of 1.
>
> ● 5+: Each of this card's listed effects can target up to 2 cards.

**Zerg Hydralisk Den** (continuous trap)

> You can only control 1 "Zerg Hydralisk Den". If you control "Zerg Hatchery", you can activate this card from your hand. Each time a "Zerg" Fusion Monster(s) is Special Summoned to your field, place 1 Evolution Counter on this card (max. 5). "Zerg Hydralisk" you control gains these effects, based on the number of Evolution Counters on this card.
>
> ● 1+: Each time this card's effect destroys a monster(s), inflict 500 damage to your opponent for each.
>
> ● 3+: This card's effect can target up to 2 monsters.
>
> ● 5+: Monsters destroyed by this card's effect are banished instead of being sent to the GY.

**Zerg Spire** (continuous trap)

> You can only control 1 "Zerg Spire". If you control "Zerg Hatchery", you can activate this card from your hand. Each time a "Zerg" Fusion Monster(s) is Special Summoned to your field, place 1 Evolution Counter on this card (max. 5). "Zerg Mutalisk" you control gains these effects, based on the number of Evolution Counters on this card.
>
> ● 1+: This card can attack directly.
>
> ● 3+: This card's effect can target up to 2 cards.
>
> ● 5+: Cards targeted by this card's effect are shuffled into the Deck instead of being returned to the hand.

**Zerg Ultralisk Cavern** (continuous trap)

> You can only control 1 "Zerg Ultralisk Cavern". If you control "Zerg Hatchery", you can activate this card from your hand. Each time a "Zerg" Fusion Monster(s) is Special Summoned to your field, place 1 Evolution Counter on this card (max. 5). "Zerg Ultralisk" you control gains these effects, based on the number of Evolution Counters on this card.
>
> ● 1+: This card cannot be destroyed by battle.
>
> ● 3+: This card cannot be destroyed by your opponent's card effects.
>
> ● 5+: Your opponent cannot activate cards or effects in response to the activation of this card's effect.

**Zerg Nydus Network** (quickplay spell)

> During the Main Phase: Fusion Summon 1 Fusion Monster from your Extra Deck that mentions a "Zerg" Continuous Trap you control, using monsters you control as material. During your Main Phase, except the turn this card was sent to the GY: You can return 1 "Zerg" Fusion Monster you control to the Extra Deck; Set this card from your GY, but banish it when it leaves the field. You can only use each effect of "Zerg Nydus Network" once per turn.

**Zerg Metamorphosis** (spell)

> Add 1 "Zerg Drone" or 1 "Zerg Queen" from your Deck to your hand, then, if you control a "Zerg" Continuous Trap, you can Special Summon 1 "Larva Token" (Insect/EARTH/Level 1/ATK 0/DEF 0), also you cannot Special Summon from the Extra Deck for the rest of this turn, except "Zerg" monsters. "Larva Tokens" cannot be Tributed for a Tribute Summon, or used as material for a Fusion, Synchro, or Link Summon, except for a "Zerg" monster. You can only activate 1 "Zerg Metamorphosis" per turn.

Refused versions: Hatchery "growth" (more Larvae per counter), Ultralisk "attacker" (attacks all monsters, piercing).

Rules behind the texts: a Summon by a monster's own procedure is not a Fusion Summon (Q&A #13475), hence "either ... or" in
the units, and Nydus Network asks for the structure itself. Tokens as Fusion Material: "Dual Avatar Invitation".

## Critical check (2026-12-29, by reasoning; nothing played yet)

1. **The first turn leaves nothing that stops the opponent** unless Nydus Network was drawn (3 copies: 34%).
   Fixed (Miguel): Drone adds Hatchery or Nydus Network.
2. **A unit that survives cannot be used again**: only its removal by the opponent brings it back.
   Fixed (Miguel): the GY effect of Nydus Network returns a unit as cost, instead of waiting for one to leave.
3. Larvae were free Tributes and Link Materials for other decks. Fixed (Miguel): Hatchery and Queen shield them, except for
   a "Zerg" monster. Models: "Jurrac Stauriko", "Offering to the Immortals", "Gold Pride - Eliminator".
   A full "cannot be Tributed" would also stop "Nibiru, the Primal Being" (Q&A #24035), so only the Tribute Summon is named.
4. The limit on the Extra Deck stays (Miguel): a pure Zerg deck.
5. No infinite loop found: every effect has a limit per turn and each unit is summoned once per turn.
6. Tested in the engine (13 duel tests, 1800 random duels): Fusion Monsters with one material, and the Fusion Summon with
   Tokens by Nydus Network, both work.

## Versions of the rule that were offered

- **A. Tech tree** (chosen). A Drone is used up and becomes a structure, a face-up Continuous Spell. Each structure
  allows the Contact Fusion of certain units, which consumes small monsters. Price: the Drone and the Spell & Trap Zones.
- **B. Evolution chain.** Units evolve into one another by Contact Fusion, also in the opponent's turn. The structure is
  itself a material and is used up.
- **C. Tiers.** The number of structures with different names is the tier. A higher tier opens larger units and
  improves the small ones. Price: a slow start, and each structure lost lowers the tier.

Closest official cards: Centur-Ion (monsters that become Continuous Traps), Ritual Beast (Contact Fusion, splits
again in either turn), Fur Hire (counts different names). A search of the official texts found no Extra Deck monster that needs a
certain Spell on the field for its Contact Fusion.

## Decisions

| Date | Choice | Who |
|---|---|---|
| 2026-12-29 | Theme and play pattern, Contact Fusion for the units | Miguel |
| 2026-12-29 | Rule A, with a Field Spell (Hatchery) that spawns Larvae used for the Contact Fusion | Miguel |
| 2026-12-29 | Larva is a Token; mix of swarm and adaptation; units return to the Extra Deck when they leave the field, which cannot be negated | Miguel |
| 2026-12-29 | Ultralisk has its own structure: 5 structures with Hatchery. Structures can be upgraded with counters | Miguel |
| 2026-12-29 | Counters on every structure (Claude recommended only Hatchery) | Miguel |
| 2026-12-29 | Hatchery 2 (replacement), Ultralisk 2 (breaker) | Miguel |
| 2026-12-29 | Hatchery finds Queen; the units are the toolbox, with removal as in Paleozoic. Zerglings lose the search | Miguel |
| 2026-12-29 | Hydralisk Den and Spire approved; Zerglings grow with their structure too; Nydus Network is a Quick-Play Spell or Trap | Miguel |
| 2026-12-29 | All 12 texts approved; Nydus Network Fusion Summons | Miguel |
| 2026-12-29 | Drone also finds Nydus Network; Nydus Network returns a unit as cost | Miguel |
| 2026-12-29 | Larvae shielded from other decks, and the Extra Deck limit kept | Miguel |
| 2026-12-29 | Material line repeats the name, as "Cyber Twin Dragon" does | Miguel |
| 2026-12-29 | Pictures made with Midjourney, dark and realistic instead of anime-like; cards drawn with ygocarder | Miguel |
| 2026-12-30 | "Zerg Metamorphosis" for consistency, instead of structures that add Drone (over-consistent) | Miguel |
| 2026-12-30 | Queen Fusion Summons in the opponent's turn; the units accept the effect of any "Zerg" card | Miguel |
| 2026-12-30 | Structures count any "Zerg" Fusion Monster, with power-ups for their own unit at 1, 3 and 5 counters | Miguel |
| 2026-12-30 | Zerglings also banish from the opponent's GY (refused: they summon a Larva) | Miguel |
| 2026-12-30 | Effects stay on Summon; "burrow" returns a unit for 2 counters from 1 "Zerg" card, no splitting | Miguel |
| 2026-12-30 | The Larva of "Zerg Metamorphosis" is shielded too | Miguel |
| 2026-12-30 | The 4 structures are Continuous Traps ("I want to keep the theme purple"), activatable from the hand with "Zerg Hatchery"; Hatchery, Nydus Network and Metamorphosis stay Spells | Miguel |
| 2026-12-30 | The effects that a structure gives say "this card" for the unit, as official cards do ("The Weather Rainy Canvas", "Allure Palace") | Miguel |
| 2026-12-30 | You can only control 1 of each structure | Miguel |
| 2026-12-30 | A Link-2 is added: "Zerg Overlord" (support), from 2 EARTH Insect monsters, including a "Zerg" monster; it returns to the Extra Deck like the units. Not chosen: Kerrigan (a third play in the opponent's turn), Infestor (takes control) | Miguel |

## Open problems

- Drafts waiting for Miguel (2026-12-31), not scripted:
  - **Zerg Overlord** (Link-2, WIND Insect, ATK 800, arrows bottom left and bottom right): 2 EARTH Insect monsters, including a "Zerg" monster / You can only Special Summon "Zerg Overlord(s)" once per turn. If this face-up card would leave the field, return it to the Extra Deck instead. Your opponent cannot target "Zerg" Spells/Traps you control with card effects. Your opponent cannot target "Zerg" monsters this card points to with card effects. If this card is Link Summoned: You can place 1 "Zerg Hatchery" or 1 "Zerg" Continuous Trap from your GY face-up on your field. You can only use this effect of "Zerg Overlord" once per turn.
  - **Zerg Nydus Network**: During the Main Phase: Activate 1 of these effects; / ● Fusion Summon 1 Fusion Monster from your Extra Deck that mentions a "Zerg" Continuous Trap you control, using monsters you control as material. / ● Immediately after this effect resolves, Link Summon 1 "Zerg" Link Monster using monsters you control as material. / During your Main Phase, except the turn this card was sent to the GY: You can return 1 "Zerg" Fusion or Link Monster you control to the Extra Deck; Set this card from your GY, but banish it when it leaves the field. You can only use each effect of "Zerg Nydus Network" once per turn.

- Names: Miguel writes Drone, Hatchery and Larva, so StarCraft's names are assumed; not confirmed.
