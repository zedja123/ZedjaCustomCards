//! Milacresy Essence - Layah
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000512;
const SET_MILACRESY: u32 = 0xe05;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_MILACRESY], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    card::add_must_be_synchro_summoned(d, c);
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
    // If this card is Synchro Summoned: You can look at the top 3 cards of your opponent's Deck, and if you do, place them on top of their Deck in any order
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e1, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e1, EVENT_SPSUMMON_SUCCESS);
    effect::set_count_limit(d, e1, 1, ID, 0, 0);
    effect::set_condition(d, e1, Some(condition(|d, a| {
        let e = a.e;
        { let v1 = effect::get_handler(d, e).nil(); card::is_synchro_summoned(d, v1) }
    })));
    effect::set_target(d, e1, Some(cost_target(sorttg)));
    effect::set_operation(d, e1, Some(operation(sortop)));
    card::register_effect(d, c, e1, false);
    // (Quick Effect): You can target 1 face-up monster on the field; negate its effects, and if you do, destroy it
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_DISABLE + CATEGORY_DESTROY);
    effect::set_type(d, e2, EFFECT_TYPE_QUICK_O);
    effect::set_property(d, e2, EFFECT_FLAG_CARD_TARGET, 0);
    effect::set_code(d, e2, EVENT_FREE_CHAIN);
    effect::set_range(d, e2, LOCATION_MZONE);
    effect::set_hint_timing(d, e2, 0, Some(TIMINGS_CHECK_MONSTER_E));
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_target(d, e2, Some(cost_target(distg)));
    effect::set_operation(d, e2, Some(operation(disop)));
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
fn sorttg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::get_field_group_count(d, tp, 0, LOCATION_DECK) >= 3;
    }
    true
}
fn sortop(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    if duel::get_field_group_count(d, tp, 0, LOCATION_DECK) < 3 {
        return;
    }
    duel::sort_decktop(d, tp, 1 - tp, 3);
}
fn distg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if let Some(chkc) = a.chkc() {
        return card::is_location(d, chkc, LOCATION_MZONE) && card::is_negatable_monster(d, chkc);
    }
    if a.chk == Some(0) {
        return duel::is_existing_target(d, Some(&|d, c| card::is_negatable_monster(d, c)), tp, LOCATION_MZONE, LOCATION_MZONE, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_NEGATE as u64);
    let g = duel::select_target(d, tp, Some(&|d, c| card::is_negatable_monster(d, c)), tp, LOCATION_MZONE, LOCATION_MZONE, 1, 1, false, NO_EX);
    duel::set_operation_info(d, 0, CATEGORY_DISABLE, g.clone(), 1, 0, 0);
    duel::set_operation_info(d, 0, CATEGORY_DESTROY, g.clone(), 1, 0, 0);
    true
}
fn disop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tc = duel::first_target(d);
    if !(card::is_relate_to_effect(d, tc.nil(), e) && card::is_faceup(d, tc.nil()) && card::is_can_be_disabled_by_effect(d, tc.nil(), e, true)) {
        return;
    }
    // Negate its effects, and if you do, destroy it
    let v1 = effect::get_handler(d, e);
    card::negate_effects(d, tc.nil(), v1.nil(), None, true, None);
    duel::adjust_instantly(d, tc);
    if card::is_disabled(d, tc.nil()) {
        duel::destroy(d, tc.nil(), REASON_EFFECT, None, None);
    }
}
