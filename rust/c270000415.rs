//! Build Rider - Sclash Grease
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000415;
const SET_BUILD_RIDER: u32 = 0x1e04;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_BUILD_RIDER], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    card::set_spsummon_once(d, c, ID);
    // Link Summon procedure: 1 "Build Rider" monster
    link::add_procedure(d, c, Some(mat_filter(|d, c, sc, st, tp| card::is_set_card_ctx(d, c, &[SET_BUILD_RIDER as u16], sc, st, Some(tp)))), 1, Some(1), None, None, None);
    // This card is also DARK-Attribute
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
    effect::set_property(d, e1, EFFECT_FLAG_SINGLE_RANGE, 0);
    effect::set_code(d, e1, EFFECT_ADD_ATTRIBUTE);
    effect::set_range(d, e1, LOCATION_MZONE);
    effect::set_value(d, e1, ATTRIBUTE_DARK as i64);
    card::register_effect(d, c, e1, false);
    // If this card is Special Summoned: You can target 1 card in either GY; banish it
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 0));
    effect::set_category(d, e2, CATEGORY_REMOVE);
    effect::set_type(d, e2, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e2, EFFECT_FLAG_CARD_TARGET + EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e2, EVENT_SPSUMMON_SUCCESS);
    effect::set_target(d, e2, Some(cost_target(rmtg)));
    effect::set_operation(d, e2, Some(operation(rmop)));
    card::register_effect(d, c, e2, false);
    // If this card is sent to the GY: You can target 1 banished "Build Rider" card; add it to its owner's hand or return it to the GY
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 1));
    effect::set_category(d, e3, CATEGORY_TOHAND + CATEGORY_TOGRAVE);
    effect::set_type(d, e3, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e3, EFFECT_FLAG_CARD_TARGET + EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e3, EVENT_TO_GRAVE);
    effect::set_target(d, e3, Some(cost_target(thtg)));
    effect::set_operation(d, e3, Some(operation(thop)));
    card::register_effect(d, c, e3, false);
}
fn rmtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if let Some(chkc) = a.chkc() {
        return card::is_location(d, chkc, LOCATION_GRAVE) && card::is_able_to_remove(d, chkc, None, None, None);
    }
    if a.chk == Some(0) {
        return duel::is_existing_target(d, Some(&|d, c| card::is_able_to_remove(d, c, None, None, None)), tp, LOCATION_GRAVE, LOCATION_GRAVE, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_REMOVE as u64);
    let g = duel::select_target(d, tp, Some(&|d, c| card::is_able_to_remove(d, c, None, None, None)), tp, LOCATION_GRAVE, LOCATION_GRAVE, 1, 1, false, NO_EX);
    duel::set_operation_info(d, 0, CATEGORY_REMOVE, g.clone(), 1, 0, 0);
    true
}
fn rmop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tc = duel::first_target(d);
    if card::is_relate_to_effect(d, tc.nil(), e) {
        duel::remove(d, tc.nil(), POS_FACEUP as u8, REASON_EFFECT, None, None);
    }
}
fn thfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_BUILD_RIDER as u16]) && (card::is_able_to_hand(d, c, None) || card::is_able_to_grave(d, c, None))
}
fn thtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if let Some(chkc) = a.chkc() {
        return card::is_location(d, chkc, LOCATION_REMOVED) && thfilter(d, chkc);
    }
    if a.chk == Some(0) {
        return duel::is_existing_target(d, Some(&thfilter), tp, LOCATION_REMOVED, LOCATION_REMOVED, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TARGET as u64);
    let g = duel::select_target(d, tp, Some(&thfilter), tp, LOCATION_REMOVED, LOCATION_REMOVED, 1, 1, false, NO_EX);
    duel::set_possible_operation_info(d, 0, CATEGORY_TOHAND, g.clone(), 1, 0, 0);
    duel::set_possible_operation_info(d, 0, CATEGORY_TOGRAVE, g.clone(), 1, 0, 0);
    true
}
fn thop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let tc = duel::first_target(d);
    if !card::is_relate_to_effect(d, tc.nil(), e) {
        return;
    }
    aux::to_hand_or_else(d, tc.nil(), tp, Some(&|d, c| card::is_able_to_grave(d, c, None)), Some(&|d, c| {
        duel::send_to_grave(d, c, REASON_EFFECT | REASON_RETURN, None, None);
        0
    }), Some(aux::stringid(ID, 2)));
}
