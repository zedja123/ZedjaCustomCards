//! Milacresy Darkllunism Sacrifice
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000507;
const SET_MILACRESY: u32 = 0xe05;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_MILACRESY], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // Send 1 "Milacresy" monster from your Deck to the GY, or, if you control no monsters, you can Special Summon it instead
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_TOGRAVE + CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e1, EFFECT_TYPE_ACTIVATE);
    effect::set_code(d, e1, EVENT_FREE_CHAIN);
    effect::set_count_limit(d, e1, 1, ID, 0, EFFECT_COUNT_CODE_OATH as u8);
    effect::set_target(d, e1, Some(cost_target(target)));
    effect::set_operation(d, e1, Some(operation(activate)));
    card::register_effect(d, c, e1, false);
    // If this card is banished: You can Set this card
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 2));
    effect::set_type(d, e2, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e2, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e2, EVENT_REMOVE);
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_target(d, e2, Some(cost_target(settg)));
    effect::set_operation(d, e2, Some(operation(setop)));
    card::register_effect(d, c, e2, false);
}
fn filter(d: &mut Duel, c: CardId, e: EffectId, tp: u8, ss: bool) -> bool {
    card::is_set_card(d, c, &[SET_MILACRESY as u16]) && card::is_monster(d, c) && (card::is_able_to_grave(d, c, None) || (ss && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None)))
}
fn sscheck(d: &mut Duel, tp: u8) -> bool {
    duel::get_field_group_count(d, tp, LOCATION_MZONE, 0) == 0 && duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0
}
fn target(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if a.chk == Some(0) {
        let v1 = sscheck(d, tp);
        return duel::is_existing_matching_card(d, Some(&|d, c| filter(d, c, e, tp, v1)), tp, LOCATION_DECK, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_TOGRAVE, None, 1, tp, LOCATION_DECK as i32);
    duel::set_possible_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, LOCATION_DECK as i32);
    true
}
fn activate(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let ss = sscheck(d, tp);
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SELECT as u64);
    let v1 = duel::select_matching_card(d, tp, Some(&|d, c| filter(d, c, e, tp, ss)), tp, LOCATION_DECK, 0, 1, 1, false, NO_EX).nil();
    let tc = group::get_first(d, &v1);
    if tc.is_none() {
        return;
    }
    if ss && card::is_can_be_special_summoned(d, tc.nil(), e, 0, tp, false, false, None, None, None) && (!card::is_able_to_grave(d, tc.nil(), None) || duel::select_yes_no(d, tp, aux::stringid(ID, 1))) {
        duel::special_summon(d, tc.nil(), 0, tp, tp, false, false, POS_FACEUP as u8, None);
    } else {
        duel::send_to_grave(d, tc.nil(), REASON_EFFECT, None, None);
    }
}
fn settg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return card::is_faceup(d, c) && card::is_s_setable(d, c, false, None);
    }
    true
}
fn setop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if card::is_relate_to_effect(d, c, e) {
        duel::s_set(d, tp, c, None, true);
    }
}
