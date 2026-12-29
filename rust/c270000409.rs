//! Build Driver - Oh, No!
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000409;
const SET_BUILD_RIDER: u32 = 0x1e04;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_BUILD_RIDER], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // When a card or effect is activated while you control a Link-2 or higher "Build Rider" Link Monster: Negate the activation, and if you do, destroy that card
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_NEGATE + CATEGORY_DESTROY);
    effect::set_type(d, e1, EFFECT_TYPE_ACTIVATE);
    effect::set_property(d, e1, EFFECT_FLAG_DAMAGE_STEP + EFFECT_FLAG_DAMAGE_CAL, 0);
    effect::set_code(d, e1, EVENT_CHAINING);
    effect::set_count_limit(d, e1, 1, ID, 0, EFFECT_COUNT_CODE_OATH as u8);
    effect::set_condition(d, e1, Some(condition(negcon)));
    effect::set_target(d, e1, Some(cost_target(negtg)));
    effect::set_operation(d, e1, Some(operation(negop)));
    card::register_effect(d, c, e1, false);
    // During the Battle Phase: You can banish this card from your GY, then target 1 "Build Rider" monster you control; it also becomes DARK until the end of this turn
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_type(d, e2, EFFECT_TYPE_QUICK_O);
    effect::set_property(d, e2, EFFECT_FLAG_CARD_TARGET, 0);
    effect::set_code(d, e2, EVENT_FREE_CHAIN);
    effect::set_range(d, e2, LOCATION_GRAVE);
    effect::set_hint_timing(d, e2, TIMING_BATTLE_START | TIMING_BATTLE_PHASE, Some(TIMING_BATTLE_START | TIMING_BATTLE_PHASE));
    effect::set_condition(d, e2, Some(condition(|d, _a| duel::is_battle_phase(d, None))));
    effect::set_cost(d, e2, Some(cost::self_banish()));
    effect::set_target(d, e2, Some(cost_target(atttg)));
    effect::set_operation(d, e2, Some(operation(attop)));
    card::register_effect(d, c, e2, false);
}
fn cfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_BUILD_RIDER as u16]) && card::is_link_monster(d, c) && card::is_link_above(d, c, 2)
}
fn negcon(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    let ev = a.ev;
    duel::is_chain_negatable(d, ev as u8) && duel::is_existing_matching_card(d, Some(&cfilter), tp, LOCATION_MZONE, 0, 1, NO_EX)
}
fn negtg(d: &mut Duel, a: &EffArgs) -> bool {
    let eg = a.eg.clone();
    let re = a.re;
    if a.chk == Some(0) {
        return true;
    }
    let rc = effect::get_handler(d, re.nil()).nil();
    duel::set_operation_info(d, 0, CATEGORY_NEGATE, eg.clone(), 1, 0, 0);
    if card::is_relate_to_effect(d, rc, re.nil()) && card::is_destructable(d, rc, None) {
        duel::set_operation_info(d, 0, CATEGORY_DESTROY, eg.clone(), 1, 0, 0);
    }
    true
}
fn negop(d: &mut Duel, a: &EffArgs) {
    let eg = a.eg.clone();
    let ev = a.ev;
    let re = a.re;
    if duel::negate_activation(d, ev as u8) && { let v1 = effect::get_handler(d, re.nil()).nil(); card::is_relate_to_effect(d, v1, re.nil()) } {
        duel::destroy(d, eg.clone().nil(), REASON_EFFECT, None, None);
    }
}
fn attfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_BUILD_RIDER as u16]) && !card::is_attribute(d, c, ATTRIBUTE_DARK)
}
fn atttg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if let Some(chkc) = a.chkc() {
        return card::is_controler(d, chkc, tp) && card::is_location(d, chkc, LOCATION_MZONE) && attfilter(d, chkc);
    }
    if a.chk == Some(0) {
        return duel::is_existing_target(d, Some(&attfilter), tp, LOCATION_MZONE, 0, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_FACEUP as u64);
    duel::select_target(d, tp, Some(&attfilter), tp, LOCATION_MZONE, 0, 1, 1, false, NO_EX);
    true
}
fn attop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tc = duel::first_target(d);
    if card::is_relate_to_effect(d, tc.nil(), e) && card::is_faceup(d, tc.nil()) {
        // It also becomes DARK until the end of this turn
        let v1 = effect::get_handler(d, e);
        let e1 = effect::create_effect(d, v1.nil());
        effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
        effect::set_code(d, e1, EFFECT_ADD_ATTRIBUTE);
        effect::set_value(d, e1, ATTRIBUTE_DARK as i64);
        effect::set_reset(d, e1, ((RESET_EVENT | RESETS_STANDARD) | RESET_PHASE) | PHASE_END, 1);
        card::register_effect(d, tc.nil(), e1, false);
    }
}
