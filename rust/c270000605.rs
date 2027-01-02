//! Zerg Ultralisk
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000605;
const SET_ZERG: u32 = 0xe06;
const COUNTER_EVOLUTION: u32 = 0xe06;
const TOKEN_LARVA: u32 = 270000699;
const CARD_ULTRALISK_CAVERN: u32 = 270000610;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[ID, TOKEN_LARVA, CARD_ULTRALISK_CAVERN], listed_series: &[SET_ZERG], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    card::set_spsummon_once(d, c, ID);
    // Fusion Materials: 3 "Larva Tokens"
    fusion::add_proc_code_rep(d, c, TOKEN_LARVA, 3, false, false);
    // Must be either Fusion Summoned with the effect of a "Zerg" card, or Special Summoned (from your Extra Deck) by Tributing the above cards while you control "Zerg Ultralisk Cavern"
    fusion::add_contact_proc(d, c, fusion::Contact { material_filter: Some(std::sync::Arc::new(contactfil)), material_operation: Some(std::sync::Arc::new(|d, g, _, _| contactop(d, g))), sumcon: Some(Some(lua_fn(splimit))), condition: Some(std::sync::Arc::new(contactcon)), ..Default::default() });
    // If this face-up card would leave the field, return it to the Extra Deck instead
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
    effect::set_property(d, e1, EFFECT_FLAG_CANNOT_DISABLE, 0);
    effect::set_code(d, e1, EFFECT_LEAVE_FIELD_REDIRECT);
    effect::set_condition(d, e1, Some(condition(|d, a| {
        let e = a.e;
        { let v1 = effect::get_handler(d, e).nil(); card::is_faceup(d, v1) && { let v2 = effect::get_handler(d, e).nil(); card::get_destination(d, v2) != LOCATION_EXTRA } }
    })));
    effect::set_value(d, e1, LOCATION_DECKSHF as i64);
    card::register_effect(d, c, e1, false);
    // Return this card to the Extra Deck
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_TOEXTRA);
    effect::set_type(d, e2, EFFECT_TYPE_QUICK_O);
    effect::set_code(d, e2, EVENT_FREE_CHAIN);
    effect::set_range(d, e2, LOCATION_MZONE);
    effect::set_count_limit(d, e2, 1, ID, 0, 0);
    effect::set_hint_timing(d, e2, 0, Some(TIMING_MAIN_END | TIMINGS_CHECK_MONSTER_E));
    effect::set_cost(d, e2, Some(cost_target(burrowcost)));
    effect::set_target(d, e2, Some(cost_target(burrowtg)));
    effect::set_operation(d, e2, Some(operation(burrowop)));
    card::register_effect(d, c, e2, false);
    // Destroy cards your opponent controls, up to the number of "Zerg" Continuous Traps you control
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 0));
    effect::set_category(d, e3, CATEGORY_DESTROY);
    effect::set_type(d, e3, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e3, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e3, EVENT_SPSUMMON_SUCCESS);
    effect::set_target(d, e3, Some(cost_target(target)));
    effect::set_operation(d, e3, Some(operation(op)));
    card::register_effect(d, c, e3, false);
}
fn contactfil(d: &mut Duel, tp: u8) -> CardSet {
    duel::get_release_group(d, tp, false, false, None)
}
fn contactop(d: &mut Duel, g: &CardSet) {
    duel::release(d, g, REASON_COST | REASON_MATERIAL, None);
}
fn splimit(d: &mut Duel, a: Args) -> bool {
    let e = a.e(0);
    let se = a.v(1).as_effect();
    let st = a.int(3);
    if se.is_none() {
        return false;
    }
    let hc = effect::get_handler(d, se.nil()).nil();
    // Allow this card's own Contact Fusion procedure, or a Fusion Summon by a Zerg card effect.
    (effect::get_code(d, se.nil()) == EFFECT_SPSUMMON_PROC && Some(hc) == effect::get_handler(d, e)) || ((((st as u32) & SUMMON_TYPE_FUSION)) == SUMMON_TYPE_FUSION && true && card::is_set_card(d, hc, &[SET_ZERG as u16]))
}
fn contactcon(d: &mut Duel, tp: u8) -> bool {
    duel::is_existing_matching_card(d, Some(&aux::faceup_filter(|d, c| card::is_code(d, c, &[CARD_ULTRALISK_CAVERN]))), tp, LOCATION_ONFIELD, 0, 1, NO_EX)
}
fn burrowfilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_ZERG as u16]) && card::is_can_remove_counter(d, c, tp, COUNTER_EVOLUTION as u16, 2, REASON_COST)
}
fn burrowcost(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&|d, c| burrowfilter(d, c, tp)), tp, LOCATION_ONFIELD, 0, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_FACEUP as u64);
    let g = duel::select_matching_card(d, tp, Some(&|d, c| burrowfilter(d, c, tp)), tp, LOCATION_ONFIELD, 0, 1, 1, false, NO_EX).nil();
    duel::hint_selection(d, &g, true);
    let v1 = group::get_first(d, &g).nil();
    card::remove_counter(d, v1, tp, COUNTER_EVOLUTION as u16, 2, REASON_COST);
    true
}
fn burrowtg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let rp = a.rp;
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return card::is_able_to_extra(d, c);
    }
    duel::set_operation_info(d, 0, CATEGORY_TOEXTRA, Some(c.into()), 1, tp, 0);
    if evolution(d, tp) >= 5 {
        duel::set_chain_limit(d, lua_fn(|d, a| {
            let rp = a.p(1);
            let tp = a.p(2);
            tp == rp
        }));
    }
    if evolution(d, tp) >= 5 {
        duel::set_chain_limit(d, lua_fn(|d, a| {
            let rp = a.p(1);
            let tp = a.p(2);
            tp == rp
        }));
    }
    true
}
fn burrowop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let c = effect::get_handler(d, e).nil();
    if card::is_relate_to_effect(d, c, e) {
        duel::send_to_deck(d, c, None, SEQ_DECKSHUFFLE as i32, REASON_EFFECT, None);
    }
}
fn evolution(d: &mut Duel, tp: u8) -> i64 {
    let v1 = duel::get_matching_group(d, Some(&aux::faceup_filter(|d, c| card::is_code(d, c, &[CARD_ULTRALISK_CAVERN]))), tp, LOCATION_ONFIELD, 0, NO_EX);
    let g = group::filter(d, &v1, &|d, c| !(card::is_disabled(d, c)), NO_EX);
    (if !g.is_empty() { ({ let v2 = group::get_max_group(d, &g, &|d, c| card::get_counter(d, c, COUNTER_EVOLUTION as u16) as i64).map(|(g, _)| g).nil(); let v3 = group::get_first(d, &v2).nil(); card::get_counter(d, v3, COUNTER_EVOLUTION as u16) }) } else { 0 }) as i64
}
fn ctfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_ZERG as u16]) && card::is_continuous_trap(d, c)
}
fn target(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    let rp = a.rp;
    let g = duel::get_field_group(d, tp, 0, LOCATION_ONFIELD);
    if a.chk == Some(0) {
        return !g.is_empty() && duel::is_existing_matching_card(d, Some(&ctfilter), tp, LOCATION_ONFIELD, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_DESTROY, Some(g.clone()), 1, 1 - tp, 0);
    if evolution(d, tp) >= 5 {
        duel::set_chain_limit(d, lua_fn(|d, a| {
            let rp = a.p(1);
            let tp = a.p(2);
            tp == rp
        }));
    }
    true
}
fn op(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    let ct = duel::get_matching_group_count(d, Some(&ctfilter), tp, LOCATION_ONFIELD, 0, NO_EX);
    if ct == 0 {
        return;
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_DESTROY as u64);
    let g = duel::select_matching_card(d, tp, None, tp, 0, LOCATION_ONFIELD, 1, ct as u16, false, NO_EX).nil();
    if !g.is_empty() {
        duel::hint_selection(d, &g, true);
        duel::destroy(d, &g, REASON_EFFECT, None, None);
    }
}
