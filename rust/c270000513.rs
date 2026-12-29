//! Milacresy Ceronius
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000513;
const SET_MILACRESY: u32 = 0xe05;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_MILACRESY], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    // Synchro Summon procedure: 1+ "Milacresy" Tuners + 1+ non-Tuner "Milacresy" monsters
    synchro::add_procedure(d, c, Some(mat_filter(|d, c, sc, st, tp| card::is_set_card_ctx(d, c, &[SET_MILACRESY as u16], sc, st, Some(tp)))), 1, 99, Some(synchro::non_tuner_ex(nontunerfilter)), 1, 99, Some(mat_filter(lnktunerfilter)), None, Some(synchro::req_fn(tunerreq)), None, None);
    // For this card's Synchro Summon, you can treat 1 "Milacresy" Link Monster you control as a Tuner with a Level equal to its Link Rating
    for lk in 1..=6 {
        let e0 = effect::create_effect(d, c);
        effect::set_type(d, e0, EFFECT_TYPE_FIELD);
        effect::set_property(d, e0, EFFECT_FLAG_CANNOT_DISABLE + EFFECT_FLAG_IGNORE_IMMUNE, 0);
        effect::set_code(d, e0, EFFECT_SYNCHRO_LEVEL);
        effect::set_range(d, e0, LOCATION_EXTRA);
        effect::set_target_range(d, e0, LOCATION_MZONE, 0);
        effect::set_target(d, e0, Some(effect_card_fn(move |d, _e, c| card::is_set_card(d, c, &[SET_MILACRESY as u16]) && card::is_link(d, c, &[lk]))));
        effect::set_value(d, e0, lk as i64);
        card::register_effect(d, c, e0, false);
    }
    let e0b = effect::create_effect(d, c);
    effect::set_type(d, e0b, EFFECT_TYPE_FIELD);
    effect::set_property(d, e0b, EFFECT_FLAG_CANNOT_DISABLE + EFFECT_FLAG_IGNORE_IMMUNE, 0);
    effect::set_code(d, e0b, EFFECT_CANNOT_BE_SYNCHRO_MATERIAL);
    effect::set_range(d, e0b, LOCATION_EXTRA);
    effect::set_target_range(d, e0b, LOCATION_MZONE, 0);
    effect::set_target(d, e0b, Some(effect_card_fn(|d, _e, c| card::is_set_card(d, c, &[SET_MILACRESY as u16]) && card::is_link_monster(d, c))));
    effect::set_value_fn(d, e0b, lua_fn(|d, a| {
        let sc = a.card(1);
        sc.is_some() && !card::is_set_card(d, sc.nil(), &[SET_MILACRESY as u16])
    }));
    card::register_effect(d, c, e0b, false);
    // If this card is Synchro Summoned: You can shuffle up to 4 "Milacresy" cards from your GY and/or banishment into the Deck, then draw 1 card for every 2 cards shuffled into the Deck, also, until the end of this Chain, the activations and effects of your "Milacresy" cards cannot be negated
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_TODECK + CATEGORY_DRAW);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e1, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e1, EVENT_SPSUMMON_SUCCESS);
    effect::set_count_limit(d, e1, 1, ID, 0, 0);
    effect::set_condition(d, e1, Some(condition(|d, a| {
        let e = a.e;
        { let v1 = effect::get_handler(d, e).nil(); card::is_synchro_summoned(d, v1) }
    })));
    effect::set_target(d, e1, Some(cost_target(tdtg)));
    effect::set_operation(d, e1, Some(operation(tdop)));
    card::register_effect(d, c, e1, false);
    // If this Synchro Summoned card leaves the field: You can Special Summon 1 "Milacresy" monster from your Deck or Extra Deck
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e2, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e2, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e2, EVENT_LEAVE_FIELD);
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_condition(d, e2, Some(condition(spcon)));
    effect::set_target(d, e2, Some(cost_target(sptg)));
    effect::set_operation(d, e2, Some(operation(spop)));
    card::register_effect(d, c, e2, false);
}
fn lnktunerfilter(d: &mut Duel, c: CardId, sc: Option<CardId>, sumtype: u64, tp: u8) -> bool {
    card::is_set_card_ctx(d, c, &[SET_MILACRESY as u16], sc, sumtype, Some(tp)) && card::is_link_monster(d, c)
}
fn nontunerfilter(d: &mut Duel, c: CardId, sc: Option<CardId>, sumtype: u64, tp: u8) -> bool {
    card::is_set_card_ctx(d, c, &[SET_MILACRESY as u16], sc, sumtype, Some(tp)) && !card::is_link_monster(d, c)
}
fn tunerreq(d: &mut Duel, g: &CardSet, _sc: CardId, _tp: u8) -> bool {
    group::filter_count(d, g, &|d, c| card::is_link_monster(d, c), NO_EX) <= 1
}
fn tdfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_MILACRESY as u16]) && card::is_faceup(d, c) && card::is_able_to_deck(d, c)
}
fn tdtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&tdfilter), tp, LOCATION_GRAVE | LOCATION_REMOVED, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_TODECK, None, 1, tp, (LOCATION_GRAVE | LOCATION_REMOVED) as i32);
    duel::set_possible_operation_info(d, 0, CATEGORY_DRAW, None, 0, tp, 1);
    true
}
fn tdop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TODECK as u64);
    let g = duel::select_matching_card(d, tp, Some(&aux::necro_valley_filter(|d, c| tdfilter(d, c))), tp, LOCATION_GRAVE | LOCATION_REMOVED, 0, 1, 4, false, NO_EX).nil();
    if !g.is_empty() {
        duel::hint_selection(d, &g, true);
        if duel::send_to_deck(d, &g, None, SEQ_DECKSHUFFLE as i32, REASON_EFFECT, None) > 0 {
            let og = duel::get_operated_group(d);
            let ct = group::filter_count(d, &og, &|d, c| card::is_location(d, c, LOCATION_DECK | LOCATION_EXTRA), NO_EX);
            if ct >= 2 && duel::is_player_can_draw(d, tp, 0) {
                if group::is_exists(d, &og, &|d, c| card::is_location(d, c, LOCATION_DECK), 1, NO_EX) {
                    duel::shuffle_deck(d, tp);
                }
                duel::break_effect(d);
                duel::draw(d, tp, ((ct as i64).div_euclid(2)) as u32, REASON_EFFECT);
            }
        }
    }
    let c = effect::get_handler(d, e).nil();
    // Also, until the end of this Chain, the activations and effects of your "Milacresy" cards cannot be negated
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_FIELD);
    effect::set_code(d, e1, EFFECT_CANNOT_INACTIVATE);
    effect::set_value_fn(d, e1, lua_fn(chainfilter));
    effect::set_reset(d, e1, RESET_CHAIN, 1);
    duel::register_effect(d, e1, tp);
    let e2 = effect::clone(d, e1);
    effect::set_code(d, e2, EFFECT_CANNOT_DISEFFECT);
    duel::register_effect(d, e2, tp);
    let e3 = effect::create_effect(d, c);
    effect::set_type(d, e3, EFFECT_TYPE_FIELD);
    effect::set_code(d, e3, EFFECT_CANNOT_DISABLE);
    effect::set_target_range(d, e3, LOCATION_ONFIELD, 0);
    effect::set_target(d, e3, Some(effect_card_fn(|d, _e, c| card::is_set_card(d, c, &[SET_MILACRESY as u16]))));
    effect::set_reset(d, e3, RESET_CHAIN, 1);
    duel::register_effect(d, e3, tp);
}
fn chainfilter(d: &mut Duel, a: Args) -> bool {
    let e = a.e(0);
    let ct = a.int(1);
    let info = duel::get_chain_info(d, ct as u8, &[CHAININFO_TRIGGERING_PLAYER, CHAININFO_TRIGGERING_EFFECT]);
    let p = match info[0] { Value::Int(p) => Some(p), _ => None };
    let te = info[1].as_effect();
    p == Some(effect::get_handler_player(d, e) as i64) && { let v1 = effect::get_handler(d, te.nil()).nil(); card::is_set_card(d, v1, &[SET_MILACRESY as u16]) }
}
fn spcon(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let c = effect::get_handler(d, e).nil();
    card::is_previous_location(d, c, LOCATION_MZONE) && card::is_synchro_summoned(d, c)
}
fn spfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8) -> bool {
    if !(card::is_set_card(d, c, &[SET_MILACRESY as u16]) && card::is_monster(d, c) && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None)) {
        return false;
    }
    if card::is_location(d, c, LOCATION_EXTRA) {
        return duel::get_location_count_from_ex(d, tp, Some(tp), NO_EX, duel::ExtraCard::Card(c), None).0 > 0;
    }
    duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0
}
fn sptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&|d, c| spfilter(d, c, e, tp)), tp, LOCATION_DECK | LOCATION_EXTRA, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, (LOCATION_DECK | LOCATION_EXTRA) as i32);
    true
}
fn spop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let g = duel::select_matching_card(d, tp, Some(&|d, c| spfilter(d, c, e, tp)), tp, LOCATION_DECK | LOCATION_EXTRA, 0, 1, 1, false, NO_EX).nil();
    if !g.is_empty() {
        duel::special_summon(d, &g, 0, tp, tp, false, false, POS_FACEUP as u8, None);
    }
}
