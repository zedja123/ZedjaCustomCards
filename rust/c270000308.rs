//! Lavoisier Sphere Field
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000308;
const SET_LAVOISIER: u32 = 0xe03;
const SET_LAVOISIER_ARSENAL: u32 = 0x1e03;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_LAVOISIER, SET_LAVOISIER_ARSENAL], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // When this card is activated: Add 1 "Lavoisier" monster from your Deck to your hand
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_TOHAND + CATEGORY_SEARCH);
    effect::set_type(d, e1, EFFECT_TYPE_ACTIVATE);
    effect::set_code(d, e1, EVENT_FREE_CHAIN);
    effect::set_count_limit(d, e1, 1, ID, 0, EFFECT_COUNT_CODE_OATH as u8);
    effect::set_target(d, e1, Some(cost_target(acttg)));
    effect::set_operation(d, e1, Some(operation(actop)));
    card::register_effect(d, c, e1, false);
    // Once per turn, during your turn, when your opponent activates a card or effect in response to the activation of your "Lavoisier" card or effect: You can destroy 1 monster in your hand or field; negate that effect
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_DISABLE);
    effect::set_type(d, e2, EFFECT_TYPE_QUICK_O);
    effect::set_property(d, e2, EFFECT_FLAG_DAMAGE_STEP + EFFECT_FLAG_DAMAGE_CAL, 0);
    effect::set_code(d, e2, EVENT_CHAINING);
    effect::set_range(d, e2, LOCATION_FZONE);
    effect::set_count_limit(d, e2, 1, 0, 0, 0);
    effect::set_condition(d, e2, Some(condition(discon)));
    effect::set_cost(d, e2, Some(cost_target(discost)));
    effect::set_target(d, e2, Some(cost_target(distg)));
    effect::set_operation(d, e2, Some(operation(disop)));
    card::register_effect(d, c, e2, false);
    // Once per turn: You can Ritual Summon 1 "Lavoisier Arsenal" Ritual Monster from your Deck, by Tributing monsters from your hand or field whose total Levels equal or exceed its Level
    let e3 = ritual::create_proc(
        d,
        c,
        ritual::RitualProc {
            lvtype: RITPROC_GREATER,
            filter: Some(std::sync::Arc::new(|d: &mut Duel, x: CardId| card::is_set_card(d, x, &[SET_LAVOISIER_ARSENAL as u16]))),
            desc: Some(aux::stringid(ID, 2)),
            location: Some(LOCATION_DECK),
            ..Default::default()
        },
    );
    effect::set_type(d, e3, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e3, LOCATION_FZONE);
    effect::set_count_limit(d, e3, 1, 0, 0, 0);
    card::register_effect(d, c, e3, false);
}
fn thfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_LAVOISIER as u16]) && card::is_monster(d, c) && card::is_able_to_hand(d, c, None)
}
fn acttg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&thfilter), tp, LOCATION_DECK, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_TOHAND, None, 1, tp, LOCATION_DECK as i32);
    true
}
fn actop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let v1 = effect::get_handler(d, e).nil();
    if !card::is_relate_to_effect(d, v1, e) {
        return;
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_ATOHAND as u64);
    let g = duel::select_matching_card(d, tp, Some(&thfilter), tp, LOCATION_DECK, 0, 1, 1, false, NO_EX).nil();
    if !g.is_empty() {
        duel::send_to_hand(d, &g, None, REASON_EFFECT, None);
        duel::confirm_cards(d, 1 - tp, &g);
    }
}
fn discon(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    let ev = a.ev;
    let rp = a.rp;
    if !(duel::is_turn_player(d, tp) && rp == (1 - tp) && ev > 1 && duel::is_chain_disablable(d, ev as u8)) {
        return false;
    }
    let info = duel::get_chain_info(d, (((ev as i64)) - 1) as u8, &[CHAININFO_TRIGGERING_EFFECT, CHAININFO_TRIGGERING_PLAYER]);
    let te = info[0].as_effect();
    let p = match info[1] { Value::Int(p) => Some(p), _ => None };
    p == Some(tp as i64) && { let v1 = effect::get_handler(d, te.nil()).nil(); card::is_set_card(d, v1, &[SET_LAVOISIER as u16]) }
}
fn costfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_monster(d, c) && card::is_destructable(d, c, None)
}
fn discost(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&costfilter), tp, LOCATION_HAND | LOCATION_MZONE, 0, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_DESTROY as u64);
    let g = duel::select_matching_card(d, tp, Some(&costfilter), tp, LOCATION_HAND | LOCATION_MZONE, 0, 1, 1, false, NO_EX).nil();
    duel::destroy(d, &g, REASON_COST, None, None);
    true
}
fn distg(d: &mut Duel, a: &EffArgs) -> bool {
    let eg = a.eg.clone();
    if a.chk == Some(0) {
        return true;
    }
    duel::set_operation_info(d, 0, CATEGORY_DISABLE, eg.clone(), 1, 0, 0);
    true
}
fn disop(d: &mut Duel, a: &EffArgs) {
    let ev = a.ev;
    duel::negate_effect(d, ev as u8);
}
