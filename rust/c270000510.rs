//! Milacresy Ancestor - Sanguina
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000510;
const SET_MILACRESY: u32 = 0xe05;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_MILACRESY], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    // Link Summon procedure: 2+ "Milacresy" monsters
    link::add_procedure(d, c, Some(mat_filter(|d, c, sc, st, tp| card::is_set_card_ctx(d, c, &[SET_MILACRESY as u16], sc, st, Some(tp)))), 2, None, None, None, None);
    // If this card is Special Summoned: You can banish the top 3 cards of your Deck, then you can destroy cards on the field, up to the number of "Milacresy" cards banished by this effect
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_REMOVE + CATEGORY_DESTROY);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e1, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e1, EVENT_SPSUMMON_SUCCESS);
    effect::set_count_limit(d, e1, 1, ID, 0, 0);
    effect::set_target(d, e1, Some(cost_target(rmtg)));
    effect::set_operation(d, e1, Some(operation(rmop)));
    card::register_effect(d, c, e1, false);
    // When your opponent activates a card or effect (Quick Effect): You can shuffle 2 of your banished "Milacresy" cards into the Deck, then negate that effect, and if you do, destroy that card
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 2));
    effect::set_category(d, e2, (CATEGORY_TODECK + CATEGORY_DISABLE) + CATEGORY_DESTROY);
    effect::set_type(d, e2, EFFECT_TYPE_QUICK_O);
    effect::set_property(d, e2, EFFECT_FLAG_DAMAGE_STEP + EFFECT_FLAG_DAMAGE_CAL, 0);
    effect::set_code(d, e2, EVENT_CHAINING);
    effect::set_range(d, e2, LOCATION_MZONE);
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_condition(d, e2, Some(condition(discon)));
    effect::set_target(d, e2, Some(cost_target(distg)));
    effect::set_operation(d, e2, Some(operation(disop)));
    card::register_effect(d, c, e2, false);
}
fn rmtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        let v1 = duel::get_decktop_group(d, tp, 3);
        return group::filter_count(d, &v1, &|d, c| card::is_able_to_remove(d, c, None, None, None), NO_EX) == 3;
    }
    duel::set_operation_info(d, 0, CATEGORY_REMOVE, None, 3, tp, LOCATION_DECK as i32);
    duel::set_possible_operation_info(d, 0, CATEGORY_DESTROY, None, 1, PLAYER_ALL as u8, LOCATION_ONFIELD as i32);
    true
}
fn rmop(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    let g = duel::get_decktop_group(d, tp, 3);
    if g.len() < 3 {
        return;
    }
    duel::disable_shuffle_check(d, true);
    if duel::remove(d, &g, POS_FACEUP as u8, REASON_EFFECT, None, None) == 0 {
        return;
    }
    let v1 = duel::get_operated_group(d);
    let ct = group::filter_count(d, &v1, &|d, c| card::is_location(d, c, LOCATION_REMOVED) && card::is_set_card(d, c, &[SET_MILACRESY as u16]), NO_EX);
    let dg = duel::get_field_group(d, tp, LOCATION_ONFIELD, LOCATION_ONFIELD);
    if ct > 0 && !dg.is_empty() && duel::select_yes_no(d, tp, aux::stringid(ID, 1)) {
        duel::break_effect(d);
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_DESTROY as u64);
        let sg = group::select(d, &dg, tp, 1, ct as u16, false, NO_EX).nil();
        duel::hint_selection(d, &sg, true);
        duel::destroy(d, &sg, REASON_EFFECT, None, None);
    }
}
fn discon(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let ev = a.ev;
    let rp = a.rp;
    rp == (1 - tp) && { let v1 = effect::get_handler(d, e).nil(); !card::is_status(d, v1, STATUS_BATTLE_DESTROYED) } && duel::is_chain_disablable(d, ev as u8)
}
fn tdfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_MILACRESY as u16]) && card::is_faceup(d, c) && card::is_able_to_deck(d, c)
}
fn distg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    let eg = a.eg.clone();
    let re = a.re;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&tdfilter), tp, LOCATION_REMOVED, 0, 2, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_TODECK, None, 2, tp, LOCATION_REMOVED as i32);
    duel::set_operation_info(d, 0, CATEGORY_DISABLE, eg.clone(), 1, 0, 0);
    let rc = effect::get_handler(d, re.nil()).nil();
    if card::is_destructable(d, rc, None) && card::is_relate_to_effect(d, rc, re.nil()) {
        duel::set_operation_info(d, 0, CATEGORY_DESTROY, eg.clone(), 1, 0, 0);
    }
    true
}
fn disop(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    let eg = a.eg.clone();
    let ev = a.ev;
    let re = a.re;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TODECK as u64);
    let g = duel::select_matching_card(d, tp, Some(&tdfilter), tp, LOCATION_REMOVED, 0, 2, 2, false, NO_EX).nil();
    if g.len() < 2 {
        return;
    }
    duel::hint_selection(d, &g, true);
    if duel::send_to_deck(d, &g, None, SEQ_DECKSHUFFLE as i32, REASON_EFFECT, None) == 2 {
        duel::break_effect(d);
        if duel::negate_effect(d, ev as u8) && { let v1 = effect::get_handler(d, re.nil()).nil(); card::is_relate_to_effect(d, v1, re.nil()) } {
            duel::destroy(d, eg.clone().nil(), REASON_EFFECT, None, None);
        }
    }
}
