//! Wiccanthrope Serwapentar
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000105;
const SET_WICCANTHROPE: u32 = 0xe01;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_WICCANTHROPE], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // You can discard 1 card; Special Summon this card from your GY
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e1, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e1, LOCATION_GRAVE);
    effect::set_count_limit(d, e1, 1, ID, 0, 0);
    effect::set_cost(d, e1, Some(cost::discard(None, false, None, None, None)));
    effect::set_target(d, e1, Some(cost_target(sptg)));
    effect::set_operation(d, e1, Some(operation(spop)));
    card::register_effect(d, c, e1, false);
    // If this card is Normal or Special Summoned: You can target 1 face-up banished card; shuffle it into the Deck, or, if it is a "Wiccanthrope" Spell you own, you can add it to your hand instead
    let e2a = effect::create_effect(d, c);
    effect::set_description(d, e2a, aux::stringid(ID, 1));
    effect::set_category(d, e2a, CATEGORY_TODECK + CATEGORY_TOHAND);
    effect::set_type(d, e2a, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e2a, EFFECT_FLAG_CARD_TARGET + EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e2a, EVENT_SUMMON_SUCCESS);
    effect::set_count_limit(d, e2a, 1, ID, 1, 0);
    effect::set_target(d, e2a, Some(cost_target(tdtg)));
    effect::set_operation(d, e2a, Some(operation(tdop)));
    card::register_effect(d, c, e2a, false);
    let e2b = effect::clone(d, e2a);
    effect::set_code(d, e2b, EVENT_SPSUMMON_SUCCESS);
    card::register_effect(d, c, e2b, false);
    // You can banish 1 Spell from your hand, field, or GY; the Levels and Ranks of all face-up monsters on the field become 4
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 2));
    effect::set_category(d, e3, CATEGORY_LVCHANGE);
    effect::set_type(d, e3, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e3, LOCATION_MZONE);
    effect::set_count_limit(d, e3, 1, ID, 2, 0);
    effect::set_cost(d, e3, Some(cost_target(lvcost)));
    effect::set_target(d, e3, Some(cost_target(lvtg)));
    effect::set_operation(d, e3, Some(operation(lvop)));
    card::register_effect(d, c, e3, false);
}
fn sptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None);
    }
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, Some(c.into()), 1, 0, 0);
    true
}
fn spop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if card::is_relate_to_effect(d, c, e) {
        duel::special_summon(d, c, 0, tp, tp, false, false, POS_FACEUP as u8, None);
    }
}
fn thcheck(d: &mut Duel, c: CardId, tp: u8) -> bool {
    card::is_owner(d, c, tp) && card::is_set_card(d, c, &[SET_WICCANTHROPE as u16]) && card::is_spell(d, c) && card::is_able_to_hand(d, c, None)
}
fn tdfilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    card::is_faceup(d, c) && (card::is_able_to_deck(d, c) || thcheck(d, c, tp))
}
fn tdtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if let Some(chkc) = a.chkc() {
        return card::is_location(d, chkc, LOCATION_REMOVED) && tdfilter(d, chkc, tp);
    }
    if a.chk == Some(0) {
        return duel::is_existing_target(d, Some(&|d, c| tdfilter(d, c, tp)), tp, LOCATION_REMOVED, LOCATION_REMOVED, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TARGET as u64);
    let g = duel::select_target(d, tp, Some(&|d, c| tdfilter(d, c, tp)), tp, LOCATION_REMOVED, LOCATION_REMOVED, 1, 1, false, NO_EX);
    duel::set_operation_info(d, 0, CATEGORY_TODECK, g.clone(), 1, 0, 0);
    duel::set_possible_operation_info(d, 0, CATEGORY_TOHAND, g.clone(), 1, 0, 0);
    true
}
fn tdop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let tc = duel::first_target(d);
    if !card::is_relate_to_effect(d, tc.nil(), e) {
        return;
    }
    let b1 = card::is_able_to_deck(d, tc.nil());
    let b2 = thcheck(d, tc.nil(), tp);
    if b2 && (!b1 || duel::select_yes_no(d, tp, aux::stringid(ID, 3))) {
        duel::send_to_hand(d, tc.nil(), None, REASON_EFFECT, None);
        duel::confirm_cards(d, 1 - tp, tc.nil());
    } else if b1 {
        duel::send_to_deck(d, tc.nil(), None, SEQ_DECKSHUFFLE as i32, REASON_EFFECT, None);
    }
}
fn costfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_spell(d, c) && card::is_able_to_remove_as_cost(d, c, None)
}
fn lvcost(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&costfilter), tp, (LOCATION_HAND | LOCATION_ONFIELD) | LOCATION_GRAVE, 0, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_REMOVE as u64);
    let g = duel::select_matching_card(d, tp, Some(&costfilter), tp, (LOCATION_HAND | LOCATION_ONFIELD) | LOCATION_GRAVE, 0, 1, 1, false, NO_EX).nil();
    duel::remove(d, &g, POS_FACEUP as u8, REASON_COST, None, None);
    true
}
fn lvfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c) && ((card::has_level(d, c) && !card::is_level(d, c, &[4])) || (card::is_type(d, c, TYPE_XYZ) && !card::is_rank(d, c, &[4])))
}
fn lvtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&lvfilter), tp, LOCATION_MZONE, LOCATION_MZONE, 1, NO_EX);
    }
    true
}
fn lvop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    let v1 = duel::get_matching_group(d, Some(&|d, c| card::is_faceup(d, c)), tp, LOCATION_MZONE, LOCATION_MZONE, NO_EX);
    for tc in group::iter(d, &v1) {
        if card::has_level(d, tc) {
            // Its Level becomes 4
            let e1 = effect::create_effect(d, c);
            effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
            effect::set_code(d, e1, EFFECT_CHANGE_LEVEL);
            effect::set_value(d, e1, 4);
            effect::set_reset(d, e1, RESET_EVENT | RESETS_STANDARD, 1);
            card::register_effect(d, tc, e1, false);
        }
        if card::is_type(d, tc, TYPE_XYZ) {
            // Its Rank becomes 4
            let e2 = effect::create_effect(d, c);
            effect::set_type(d, e2, EFFECT_TYPE_SINGLE);
            effect::set_code(d, e2, EFFECT_CHANGE_RANK);
            effect::set_value(d, e2, 4);
            effect::set_reset(d, e2, RESET_EVENT | RESETS_STANDARD, 1);
            card::register_effect(d, tc, e2, false);
        }
    }
}
