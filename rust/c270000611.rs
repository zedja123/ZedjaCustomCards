//! Zerg Nydus Network
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000611;
const SET_ZERG: u32 = 0xe06;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_ZERG], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // Fusion Summon 1 Fusion Monster from your Extra Deck that mentions a "Zerg" Continuous Spell you control, using monsters you control as material
    let p = fusion::SummonEff { fusfilter: Some(std::sync::Arc::new(fusfilter)), matfilter: Some(fusion::on_field_mat()), ..Default::default() };
    let e1 = fusion::create_summon_eff(d, c, p);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_count_limit(d, e1, 1, ID, 0, 0);
    effect::set_hint_timing(d, e1, 0, Some(TIMING_MAIN_END | TIMINGS_CHECK_MONSTER));
    effect::set_condition(d, e1, Some(condition(|d, _a| duel::is_main_phase(d, None))));
    card::register_effect(d, c, e1, false);
    // Set this card from your GY, but banish it when it leaves the field
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_LEAVE_GRAVE + CATEGORY_SET);
    effect::set_type(d, e2, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e2, LOCATION_GRAVE);
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_condition(d, e2, Some(aux::exccon()));
    effect::set_cost(d, e2, Some(cost_target(setcost)));
    effect::set_target(d, e2, Some(cost_target(settg)));
    effect::set_operation(d, e2, Some(operation(setop)));
    card::register_effect(d, c, e2, false);
}
fn structfilter(d: &mut Duel, c: CardId, fc: CardId) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_ZERG as u16]) && card::is_continuous_spell(d, c) && { let v1 = card::get_code(d, c)[0]; card::lists_code(d, fc, &[v1]) }
}
fn fusfilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    duel::is_existing_matching_card(d, Some(&|d, x| structfilter(d, x, c)), tp, LOCATION_ONFIELD, 0, 1, NO_EX)
}
fn costfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_ZERG as u16]) && card::is_fusion_monster(d, c) && card::is_able_to_extra_as_cost(d, c)
}
fn setcost(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&costfilter), tp, LOCATION_MZONE, 0, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TODECK as u64);
    let g = duel::select_matching_card(d, tp, Some(&costfilter), tp, LOCATION_MZONE, 0, 1, 1, false, NO_EX).nil();
    duel::hint_selection(d, &g, true);
    duel::send_to_deck(d, &g, None, SEQ_DECKSHUFFLE as i32, REASON_COST, None);
    true
}
fn settg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return card::is_s_setable(d, c, false, None);
    }
    duel::set_operation_info(d, 0, CATEGORY_LEAVE_GRAVE, Some(c.into()), 1, tp, 0);
    true
}
fn setop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if card::is_relate_to_effect(d, c, e) && duel::s_set(d, tp, c, None, true) > 0 {
        // Banish it when it leaves the field
        let e1 = effect::create_effect(d, c);
        effect::set_description(d, e1, 3300);
        effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
        effect::set_property(d, e1, EFFECT_FLAG_CANNOT_DISABLE + EFFECT_FLAG_CLIENT_HINT, 0);
        effect::set_code(d, e1, EFFECT_LEAVE_FIELD_REDIRECT);
        effect::set_value(d, e1, LOCATION_REMOVED as i64);
        effect::set_reset(d, e1, RESET_EVENT | RESETS_REDIRECT, 1);
        card::register_effect(d, c, e1, false);
    }
}
