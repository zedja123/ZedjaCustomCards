//! Milacresy Rakakeri
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000511;
const SET_MILACRESY: u32 = 0xe05;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_MILACRESY], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    // Synchro Summon procedure: 1 "Milacresy" Tuner + 1 non-Tuner "Milacresy" monster
    synchro::add_procedure(d, c, Some(mat_filter(|d, c, sc, st, tp| card::is_set_card_ctx(d, c, &[SET_MILACRESY as u16], sc, st, Some(tp)))), 1, 1, Some(synchro::non_tuner_ex(nontunerfilter)), 1, 1, Some(mat_filter(lnktunerfilter)), None, None, None, None);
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
    // If this card is Synchro Summoned: You can banish the top 5 cards of your Deck, then you can Special Summon 1 "Milacresy" monster from your GY or banishment
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_REMOVE + CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e1, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e1, EVENT_SPSUMMON_SUCCESS);
    effect::set_count_limit(d, e1, 1, ID, 0, 0);
    effect::set_condition(d, e1, Some(condition(|d, a| {
        let e = a.e;
        { let v1 = effect::get_handler(d, e).nil(); card::is_synchro_summoned(d, v1) }
    })));
    effect::set_target(d, e1, Some(cost_target(rmtg)));
    effect::set_operation(d, e1, Some(operation(rmop)));
    card::register_effect(d, c, e1, false);
    // If you control no monsters, or all monsters you control are "Milacresy" monsters: You can shuffle 3 of your banished "Milacresy" cards into the Deck, then Special Summon this card from your GY, but banish it when it leaves the field
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 2));
    effect::set_category(d, e2, CATEGORY_TODECK + CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e2, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e2, LOCATION_GRAVE);
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_condition(d, e2, Some(condition(|d, a| {
        let e = a.e;
        { let v1 = effect::get_handler_player(d, e); !duel::is_existing_matching_card(d, Some(&nonmilfilter), v1, LOCATION_MZONE, 0, 1, NO_EX) }
    })));
    effect::set_target(d, e2, Some(cost_target(gysptg)));
    effect::set_operation(d, e2, Some(operation(gyspop)));
    card::register_effect(d, c, e2, false);
}
fn lnktunerfilter(d: &mut Duel, c: CardId, sc: Option<CardId>, sumtype: u64, tp: u8) -> bool {
    card::is_set_card_ctx(d, c, &[SET_MILACRESY as u16], sc, sumtype, Some(tp)) && card::is_link_monster(d, c)
}
fn nontunerfilter(d: &mut Duel, c: CardId, sc: Option<CardId>, sumtype: u64, tp: u8) -> bool {
    card::is_set_card_ctx(d, c, &[SET_MILACRESY as u16], sc, sumtype, Some(tp)) && !card::is_link_monster(d, c)
}
fn rmtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        let v1 = duel::get_decktop_group(d, tp, 5);
        return group::filter_count(d, &v1, &|d, c| card::is_able_to_remove(d, c, None, None, None), NO_EX) == 5;
    }
    duel::set_operation_info(d, 0, CATEGORY_REMOVE, None, 5, tp, LOCATION_DECK as i32);
    duel::set_possible_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, (LOCATION_GRAVE | LOCATION_REMOVED) as i32);
    true
}
fn spfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8) -> bool {
    card::is_set_card(d, c, &[SET_MILACRESY as u16]) && card::is_monster(d, c) && card::is_faceup(d, c) && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None)
}
fn rmop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let g = duel::get_decktop_group(d, tp, 5);
    if g.len() < 5 {
        return;
    }
    duel::disable_shuffle_check(d, true);
    if duel::remove(d, &g, POS_FACEUP as u8, REASON_EFFECT, None, None) > 0 && duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && duel::is_existing_matching_card(d, Some(&aux::necro_valley_filter(|d, c| spfilter(d, c, e, tp))), tp, LOCATION_GRAVE | LOCATION_REMOVED, 0, 1, NO_EX) && duel::select_yes_no(d, tp, aux::stringid(ID, 1)) {
        duel::break_effect(d);
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
        let sg = duel::select_matching_card(d, tp, Some(&aux::necro_valley_filter(|d, c| spfilter(d, c, e, tp))), tp, LOCATION_GRAVE | LOCATION_REMOVED, 0, 1, 1, false, NO_EX).nil();
        if !sg.is_empty() {
            duel::special_summon(d, &sg, 0, tp, tp, false, false, POS_FACEUP as u8, None);
        }
    }
}
fn nonmilfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_facedown(d, c) || !card::is_set_card(d, c, &[SET_MILACRESY as u16])
}
fn tdfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_MILACRESY as u16]) && card::is_faceup(d, c) && card::is_able_to_deck(d, c)
}
fn gysptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&tdfilter), tp, LOCATION_REMOVED, 0, 3, NO_EX) && duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None);
    }
    duel::set_operation_info(d, 0, CATEGORY_TODECK, None, 3, tp, LOCATION_REMOVED as i32);
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, Some(c.into()), 1, tp, 0);
    true
}
fn gyspop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TODECK as u64);
    let g = duel::select_matching_card(d, tp, Some(&tdfilter), tp, LOCATION_REMOVED, 0, 3, 3, false, NO_EX).nil();
    if g.len() < 3 {
        return;
    }
    duel::hint_selection(d, &g, true);
    if duel::send_to_deck(d, &g, None, SEQ_DECKSHUFFLE as i32, REASON_EFFECT, None) == 3 && card::is_relate_to_effect(d, c, e) && duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 {
        duel::break_effect(d);
        if duel::special_summon(d, c, 0, tp, tp, false, false, POS_FACEUP as u8, None) > 0 {
            // Banish it when it leaves the field
            let e1 = effect::create_effect(d, c);
            effect::set_description(d, e1, 3300);
            effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
            effect::set_property(d, e1, EFFECT_FLAG_CANNOT_DISABLE + EFFECT_FLAG_CLIENT_HINT, 0);
            effect::set_code(d, e1, EFFECT_LEAVE_FIELD_REDIRECT);
            effect::set_value(d, e1, LOCATION_REMOVED as i64);
            effect::set_reset(d, e1, RESET_EVENT | RESETS_REDIRECT, 1);
            card::register_effect(d, c, e1, true);
        }
    }
}
