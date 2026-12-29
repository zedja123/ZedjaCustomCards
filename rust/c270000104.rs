//! Wiccanthrope Walioright
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000104;
const SET_WICCANTHROPE: u32 = 0xe01;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[ID], listed_series: &[SET_WICCANTHROPE], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // If you control a "Wiccanthrope" monster, except "Wiccanthrope Walioright", you can Special Summon this card (from your hand)
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_type(d, e1, EFFECT_TYPE_FIELD);
    effect::set_property(d, e1, EFFECT_FLAG_UNCOPYABLE, 0);
    effect::set_code(d, e1, EFFECT_SPSUMMON_PROC);
    effect::set_range(d, e1, LOCATION_HAND);
    effect::set_count_limit(d, e1, 1, ID, 0, EFFECT_COUNT_CODE_OATH as u8);
    effect::set_condition(d, e1, Some(lua_fn(spproccon)));
    card::register_effect(d, c, e1, false);
    // If this card is Normal or Special Summoned: You can add 1 "Wiccanthrope" monster from your Deck to your hand
    let e2a = effect::create_effect(d, c);
    effect::set_description(d, e2a, aux::stringid(ID, 1));
    effect::set_category(d, e2a, CATEGORY_TOHAND + CATEGORY_SEARCH);
    effect::set_type(d, e2a, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e2a, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e2a, EVENT_SUMMON_SUCCESS);
    effect::set_count_limit(d, e2a, 1, ID, 1, 0);
    effect::set_target(d, e2a, Some(cost_target(thtg)));
    effect::set_operation(d, e2a, Some(operation(thop)));
    card::register_effect(d, c, e2a, false);
    let e2b = effect::clone(d, e2a);
    effect::set_code(d, e2b, EVENT_SPSUMMON_SUCCESS);
    card::register_effect(d, c, e2b, false);
    // You can banish 1 Spell from your hand, field, or GY; shuffle up to 3 cards from your GY and/or face-up banished cards into the Decks, except the card banished to activate this effect
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 2));
    effect::set_category(d, e3, CATEGORY_TODECK);
    effect::set_type(d, e3, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e3, LOCATION_MZONE);
    effect::set_count_limit(d, e3, 1, ID, 2, 0);
    effect::set_cost(d, e3, Some(cost_target(tdcost)));
    effect::set_target(d, e3, Some(cost_target(tdtg)));
    effect::set_operation(d, e3, Some(operation(tdop)));
    card::register_effect(d, c, e3, false);
}
fn spcfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_WICCANTHROPE as u16]) && !card::is_code(d, c, &[ID])
}
fn spproccon(d: &mut Duel, a: Args) -> bool {
    let c = a.card(1);
    if c.is_none() {
        return true;
    }
    let tp = card::get_controler(d, c.nil());
    duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && duel::is_existing_matching_card(d, Some(&spcfilter), tp, LOCATION_MZONE, 0, 1, NO_EX)
}
fn thfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_WICCANTHROPE as u16]) && card::is_monster(d, c) && card::is_able_to_hand(d, c, None)
}
fn thtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&thfilter), tp, LOCATION_DECK, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_TOHAND, None, 1, tp, LOCATION_DECK as i32);
    true
}
fn thop(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_ATOHAND as u64);
    let g = duel::select_matching_card(d, tp, Some(&thfilter), tp, LOCATION_DECK, 0, 1, 1, false, NO_EX).nil();
    if !g.is_empty() {
        duel::send_to_hand(d, &g, None, REASON_EFFECT, None);
        duel::confirm_cards(d, 1 - tp, &g);
    }
}
fn tdfilter(d: &mut Duel, c: CardId) -> bool {
    (card::is_location(d, c, LOCATION_GRAVE) || card::is_faceup(d, c)) && card::is_able_to_deck(d, c)
}
fn costfilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    card::is_spell(d, c) && card::is_able_to_remove_as_cost(d, c, None) && duel::is_existing_matching_card(d, Some(&tdfilter), tp, LOCATION_GRAVE | LOCATION_REMOVED, LOCATION_REMOVED, 1, c.into())
}
fn tdcost(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&|d, c| costfilter(d, c, tp)), tp, (LOCATION_HAND | LOCATION_ONFIELD) | LOCATION_GRAVE, 0, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_REMOVE as u64);
    let v1 = duel::select_matching_card(d, tp, Some(&|d, c| costfilter(d, c, tp)), tp, (LOCATION_HAND | LOCATION_ONFIELD) | LOCATION_GRAVE, 0, 1, 1, false, NO_EX).nil();
    let tc = group::get_first(d, &v1);
    duel::remove(d, tc.nil(), POS_FACEUP as u8, REASON_COST, None, None);
    // Remember the card banished to activate this effect
    card::create_effect_relation(d, tc.nil(), e);
    effect::set_label_object(d, e, tc.into());
    true
}
fn tdtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&tdfilter), tp, LOCATION_GRAVE | LOCATION_REMOVED, LOCATION_REMOVED, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_TODECK, None, 1, PLAYER_EITHER as u8, (LOCATION_GRAVE | LOCATION_REMOVED) as i32);
    true
}
fn tdop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let mut ex = effect::get_label_object(d, e).as_card();
    if ex.is_some() && !card::is_relate_to_effect(d, ex.nil(), e) {
        ex = None;
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TODECK as u64);
    let g = duel::select_matching_card(d, tp, Some(&aux::necro_valley_filter(|d, c| tdfilter(d, c))), tp, LOCATION_GRAVE | LOCATION_REMOVED, LOCATION_REMOVED, 1, 3, false, ex.into()).nil();
    if !g.is_empty() {
        duel::hint_selection(d, &g, true);
        duel::send_to_deck(d, &g, None, SEQ_DECKSHUFFLE as i32, REASON_EFFECT, None);
    }
}
