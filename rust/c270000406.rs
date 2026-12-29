//! Build Driver - Love and Peace
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000406;
const SET_BUILD_RIDER: u32 = 0x1e04;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_BUILD_RIDER], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // Target 1 "Build Rider" Link Monster you control; apply the following effect(s) in sequence, based on its Attribute(s)
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, (CATEGORY_ATKCHANGE + CATEGORY_RECOVER) + CATEGORY_DESTROY);
    effect::set_type(d, e1, EFFECT_TYPE_ACTIVATE);
    effect::set_property(d, e1, EFFECT_FLAG_CARD_TARGET, 0);
    effect::set_code(d, e1, EVENT_FREE_CHAIN);
    effect::set_hint_timing(d, e1, 0, Some(TIMINGS_CHECK_MONSTER_E));
    effect::set_count_limit(d, e1, 1, ID, 0, EFFECT_COUNT_CODE_OATH as u8);
    effect::set_target(d, e1, Some(cost_target(target)));
    effect::set_operation(d, e1, Some(operation(activate)));
    card::register_effect(d, c, e1, false);
}
fn filter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_BUILD_RIDER as u16]) && card::is_link_monster(d, c)
}
fn target(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if let Some(chkc) = a.chkc() {
        return card::is_controler(d, chkc, tp) && card::is_location(d, chkc, LOCATION_MZONE) && filter(d, chkc);
    }
    if a.chk == Some(0) {
        return duel::is_existing_target(d, Some(&filter), tp, LOCATION_MZONE, 0, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_FACEUP as u64);
    let v1 = duel::select_target(d, tp, Some(&filter), tp, LOCATION_MZONE, 0, 1, 1, false, NO_EX).nil();
    let tc = group::get_first(d, &v1);
    if card::is_attribute(d, tc.nil(), ATTRIBUTE_WATER) {
        duel::set_operation_info(d, 0, CATEGORY_RECOVER, None, 0, tp, 1000);
    }
    if card::is_attribute(d, tc.nil(), ATTRIBUTE_EARTH | ATTRIBUTE_WIND) {
        duel::set_possible_operation_info(d, 0, CATEGORY_DESTROY, None, 1, 1 - tp, LOCATION_ONFIELD as i32);
    }
    true
}
fn activate(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    let tc = duel::first_target(d);
    if !(card::is_relate_to_effect(d, tc.nil(), e) && card::is_faceup(d, tc.nil())) {
        return;
    }
    let mut applied = false;
    let mut step = |d: &mut Duel| {
if applied {
duel::break_effect(d);
}
applied = true;
};
    // FIRE: It gains 500 ATK until the end of this turn
    if card::is_attribute(d, tc.nil(), ATTRIBUTE_FIRE) {
        step(d);
        let e1 = effect::create_effect(d, c);
        effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
        effect::set_code(d, e1, EFFECT_UPDATE_ATTACK);
        effect::set_value(d, e1, 500);
        effect::set_reset(d, e1, ((RESET_EVENT | RESETS_STANDARD) | RESET_PHASE) | PHASE_END, 1);
        card::register_effect(d, tc.nil(), e1, false);
    }
    // WATER: Gain 1000 LP
    if card::is_attribute(d, tc.nil(), ATTRIBUTE_WATER) {
        step(d);
        duel::recover(d, tp, 1000, REASON_EFFECT, false, None);
    }
    // EARTH: Destroy 1 face-up card your opponent controls
    if card::is_attribute(d, tc.nil(), ATTRIBUTE_EARTH) && duel::is_existing_matching_card(d, Some(&|d, c| card::is_faceup(d, c)), tp, 0, LOCATION_ONFIELD, 1, NO_EX) {
        step(d);
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_DESTROY as u64);
        let g = duel::select_matching_card(d, tp, Some(&|d, c| card::is_faceup(d, c)), tp, 0, LOCATION_ONFIELD, 1, 1, false, NO_EX).nil();
        duel::hint_selection(d, &g, true);
        duel::destroy(d, &g, REASON_EFFECT, None, None);
    }
    // WIND: Destroy 1 face-down card your opponent controls
    if card::is_attribute(d, tc.nil(), ATTRIBUTE_WIND) && duel::is_existing_matching_card(d, Some(&|d, c| card::is_facedown(d, c)), tp, 0, LOCATION_ONFIELD, 1, NO_EX) {
        step(d);
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_DESTROY as u64);
        let g = duel::select_matching_card(d, tp, Some(&|d, c| card::is_facedown(d, c)), tp, 0, LOCATION_ONFIELD, 1, 1, false, NO_EX).nil();
        duel::hint_selection(d, &g, true);
        duel::destroy(d, &g, REASON_EFFECT, None, None);
    }
    if !(card::is_relate_to_effect(d, tc.nil(), e) && card::is_faceup(d, tc.nil())) {
        return;
    }
    // LIGHT: It can attack directly this turn
    if card::is_attribute(d, tc.nil(), ATTRIBUTE_LIGHT) {
        step(d);
        let e2 = effect::create_effect(d, c);
        effect::set_description(d, e2, 3205);
        effect::set_type(d, e2, EFFECT_TYPE_SINGLE);
        effect::set_property(d, e2, EFFECT_FLAG_CLIENT_HINT, 0);
        effect::set_code(d, e2, EFFECT_DIRECT_ATTACK);
        effect::set_reset(d, e2, ((RESET_EVENT | RESETS_STANDARD) | RESET_PHASE) | PHASE_END, 1);
        card::register_effect(d, tc.nil(), e2, false);
    }
    // DARK: If it attacks a Defense Position monster this turn, it inflicts piercing battle damage
    if card::is_attribute(d, tc.nil(), ATTRIBUTE_DARK) {
        step(d);
        let e3 = effect::create_effect(d, c);
        effect::set_description(d, e3, 3208);
        effect::set_type(d, e3, EFFECT_TYPE_SINGLE);
        effect::set_property(d, e3, EFFECT_FLAG_CLIENT_HINT, 0);
        effect::set_code(d, e3, EFFECT_PIERCE);
        effect::set_reset(d, e3, ((RESET_EVENT | RESETS_STANDARD) | RESET_PHASE) | PHASE_END, 1);
        card::register_effect(d, tc.nil(), e3, false);
    }
}
