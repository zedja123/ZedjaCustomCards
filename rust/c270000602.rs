//! Zerg Zerglings
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000602;
const SET_ZERG: u32 = 0xe06;
const COUNTER_EVOLUTION: u32 = 0xe06;
const TOKEN_LARVA: u32 = 270000699;
const CARD_SPAWNING_POOL: u32 = 270000607;

/// `desgroup` and `rmgroup` of `e:GetChainData()`
const DESGROUP: u8 = chain::field::CARD;
const RMGROUP: u8 = chain::field::CARD + 1;
pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[ID, TOKEN_LARVA, CARD_SPAWNING_POOL], listed_series: &[SET_ZERG], ..ScriptInfo::DEFAULT };
pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    card::set_spsummon_once(d, c, ID);
    // Fusion Materials: 1 "Larva Token"
    fusion::add_proc_code_rep(d, c, TOKEN_LARVA, 1, false, false);
    // Must be either Fusion Summoned with the effect of a "Zerg" card, or Specially Summoned (from your Extra Deck) by Tributing the above card while you control "Zerg Spawning Pool"
    fusion::add_contact_proc(
        d,
        c,
        fusion::Contact {
            material_filter: Some(std::sync::Arc::new(contactfil)),
            material_operation: Some(std::sync::Arc::new(|d: &mut Duel, g: &CardSet, _tp: u8, _c: CardId| contactop(d, g))),
            sumcon: Some(Some(lua_fn(splimit))),
            condition: Some(std::sync::Arc::new(contactcon)),
            ..Default::default()
        },
    );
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
    // Destroy 1 Spell/Trap your opponent controls, or banish 1 card from your opponent's GY
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 0));
    effect::set_category(d, e3, CATEGORY_DESTROY + CATEGORY_REMOVE);
    effect::set_type(d, e3, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e3, EFFECT_FLAG_DELAY + EFFECT_FLAG_CARD_TARGET, 0);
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
    let Some(se) = a.v(1).as_effect() else { return false };
    let h = effect::get_handler(d, se).nil();
    let Some(e) = a.v(0).as_effect() else { return false };
    let c = effect::get_handler(d, e).nil();
    (effect::get_code(d, se) == EFFECT_SPSUMMON_PROC && h == c)
        || ((a.int(3) as u32 & SUMMON_TYPE_FUSION) == SUMMON_TYPE_FUSION
            && card::is_set_card(d, h, &[SET_ZERG as u16]))
}
fn contactcon(d: &mut Duel, tp: u8) -> bool {
    duel::is_existing_matching_card(d, Some(&aux::faceup_filter(|d, c| card::is_code(d, c, &[CARD_SPAWNING_POOL]))), tp, LOCATION_ONFIELD, 0, 1, NO_EX)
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
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return card::is_able_to_extra(d, c);
    }
    duel::set_operation_info(d, 0, CATEGORY_TOEXTRA, Some(c.into()), 1, tp, 0);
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
    let g = duel::get_matching_group(d, Some(&aux::faceup_filter(|d, c| card::is_code(d, c, &[CARD_SPAWNING_POOL]))), tp, LOCATION_ONFIELD, 0, NO_EX);
    let g = group::filter(d, &g, &|d, c| !card::is_disabled(d, c), NO_EX);
    group::get_max_group(d, &g, &|d, c| card::get_counter(d, c, COUNTER_EVOLUTION as u16) as i64).map_or(0, |(_, n)| n)
}
fn rmfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_able_to_remove(d, c, None, None, None)
}
fn target(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if a.chkc().is_some() {
        return false;
    }
    let b1 = duel::is_existing_target(d, Some(&|d, c| card::is_spell_trap(d, c)), tp, 0, LOCATION_ONFIELD, 1, NO_EX);
    let b2 = duel::is_existing_target(d, Some(&rmfilter), tp, 0, LOCATION_GRAVE, 1, NO_EX);
    if a.chk == Some(0) {
        return b1 || b2;
    }
    let evo = evolution(d, tp);
    let ct = if evo >= 5 { 2 } else { 1 };
    let op = duel::select_effect(d, tp, &[(b1, aux::stringid(ID, 2)), (b2, aux::stringid(ID, 3)), (b1 && b2 && evo >= 3, aux::stringid(ID, 4))]);
    let v1 = ((if op != Some(2) { CATEGORY_DESTROY } else { 0 })) + ((if op != Some(1) { CATEGORY_REMOVE } else { 0 }));
    effect::set_category(d, e, v1);
    if op != Some(2) {
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_DESTROY as u64);
        let g = duel::select_target(d, tp, Some(&|d, c| card::is_spell_trap(d, c)), tp, 0, LOCATION_ONFIELD, 1, ct, false, NO_EX).nil();
        chain::set_effect_data(d, e, None, DESGROUP, Value::Group(g.clone()));
        let n = g.len() as u8;
        duel::set_operation_info(d, 0, CATEGORY_DESTROY, Some(g), n, 1 - tp, 0);
    }
    if op != Some(1) {
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_REMOVE as u64);
        let g = duel::select_target(d, tp, Some(&rmfilter), tp, 0, LOCATION_GRAVE, 1, ct, false, NO_EX).nil();
        chain::set_effect_data(d, e, None, RMGROUP, Value::Group(g.clone()));
        let n = g.len() as u8;
        duel::set_operation_info(d, 0, CATEGORY_REMOVE, Some(g), n, 1 - tp, 0);
    }
    true
}
fn op(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let g1 = related(d, e, DESGROUP);
    let g2 = related(d, e, RMGROUP);
    let res = !g1.is_empty() && duel::destroy(d, &g1, REASON_EFFECT, None, None) > 0;
    if !g2.is_empty() {
        if res {
            duel::break_effect(d);
        }
        duel::remove(d, &g2, POS_FACEUP as u8, REASON_EFFECT, None, None);
    }
}
/// The targets kept in `e:GetChainData()` that are still related to the effect (none if there were none)
fn related(d: &mut Duel, e: EffectId, field: u8) -> CardSet {
    let g = chain::effect_data(d, e, None, field).as_group().cloned().unwrap_or_default();
    group::filter(d, &g, &|d, c| card::is_relate_to_effect(d, c, e), NO_EX)
}
