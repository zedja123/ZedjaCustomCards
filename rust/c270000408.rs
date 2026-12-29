//! Build Driver - Sky Wall
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000408;
const SET_BUILD_RIDER: u32 = 0x1e04;
const SET_BUILD_DRIVER: u32 = 0x2e04;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_BUILD_RIDER, SET_BUILD_DRIVER], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // When this card is activated: You can add 1 "Build Rider" monster from your Deck to your hand
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_TOHAND + CATEGORY_SEARCH);
    effect::set_type(d, e1, EFFECT_TYPE_ACTIVATE);
    effect::set_code(d, e1, EVENT_FREE_CHAIN);
    effect::set_target(d, e1, Some(cost_target(acttg)));
    effect::set_operation(d, e1, Some(operation(actop)));
    card::register_effect(d, c, e1, false);
    // During your turn, from the start of the Battle Phase, "Build Rider" monsters you control gain 500 ATK
    let e2 = effect::create_effect(d, c);
    effect::set_type(d, e2, EFFECT_TYPE_FIELD);
    effect::set_code(d, e2, EFFECT_UPDATE_ATTACK);
    effect::set_range(d, e2, LOCATION_FZONE);
    effect::set_target_range(d, e2, LOCATION_MZONE, 0);
    effect::set_condition(d, e2, Some(condition(atkcon)));
    effect::set_target(d, e2, Some(effect_card_fn(|d, _e, c| card::is_set_card(d, c, &[SET_BUILD_RIDER as u16]))));
    effect::set_value(d, e2, 500);
    card::register_effect(d, c, e2, false);
    // During the End Phase: You can target 1 of your banished "Build Driver" Spells/Traps; Set it
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 1));
    effect::set_type(d, e3, EFFECT_TYPE_FIELD + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e3, EFFECT_FLAG_CARD_TARGET, 0);
    effect::set_code(d, e3, EVENT_PHASE + PHASE_END);
    effect::set_range(d, e3, LOCATION_FZONE);
    effect::set_count_limit(d, e3, 1, ID, 1, 0);
    effect::set_target(d, e3, Some(cost_target(settg)));
    effect::set_operation(d, e3, Some(operation(setop)));
    card::register_effect(d, c, e3, false);
}
fn thfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_BUILD_RIDER as u16]) && card::is_monster(d, c) && card::is_able_to_hand(d, c, None)
}
fn acttg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return true;
    }
    if duel::get_flag_effect(d, tp, ID) == 0 && duel::is_existing_matching_card(d, Some(&thfilter), tp, LOCATION_DECK, 0, 1, NO_EX) {
        duel::set_possible_operation_info(d, 0, CATEGORY_TOHAND, None, 1, tp, LOCATION_DECK as i32);
    }
    true
}
fn actop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let v1 = effect::get_handler(d, e).nil();
    if !card::is_relate_to_effect(d, v1, e) || duel::get_flag_effect(d, tp, ID) > 0 {
        return;
    }
    let g = duel::get_matching_group(d, Some(&thfilter), tp, LOCATION_DECK, 0, NO_EX);
    if !g.is_empty() && duel::select_yes_no(d, tp, aux::stringid(ID, 2)) {
        duel::register_flag_effect(d, tp, ID, RESET_PHASE | PHASE_END, 0, 1, 0);
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_ATOHAND as u64);
        let sg = group::select(d, &g, tp, 1, 1, false, NO_EX).nil();
        duel::send_to_hand(d, &sg, None, REASON_EFFECT, None);
        duel::confirm_cards(d, 1 - tp, &sg);
    }
}
fn atkcon(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let v1 = effect::get_handler_player(d, e);
    duel::is_turn_player(d, v1) && duel::get_current_phase(d) >= PHASE_BATTLE_START
}
fn setfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_BUILD_DRIVER as u16]) && card::is_spell_trap(d, c) && card::is_s_setable(d, c, false, None)
}
fn settg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if let Some(chkc) = a.chkc() {
        return card::is_controler(d, chkc, tp) && card::is_location(d, chkc, LOCATION_REMOVED) && setfilter(d, chkc);
    }
    if a.chk == Some(0) {
        return duel::is_existing_target(d, Some(&setfilter), tp, LOCATION_REMOVED, 0, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SET as u64);
    duel::select_target(d, tp, Some(&setfilter), tp, LOCATION_REMOVED, 0, 1, 1, false, NO_EX);
    true
}
fn setop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let tc = duel::first_target(d);
    if card::is_relate_to_effect(d, tc.nil(), e) && card::is_s_setable(d, tc.nil(), false, None) {
        duel::s_set(d, tp, tc.nil(), None, true);
    }
}
