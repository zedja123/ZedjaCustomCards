//! Milacresy Invallunism - Amarae
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000504;
const SET_MILACRESY: u32 = 0xe05;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_MILACRESY], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // If this card is Normal or Special Summoned: You can banish the top 3 cards of your Deck, then you can Special Summon 1 "Milacresy" monster from your Deck or banishment
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_REMOVE + CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e1, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e1, EVENT_SUMMON_SUCCESS);
    effect::set_count_limit(d, e1, 1, ID, 0, 0);
    effect::set_target(d, e1, Some(cost_target(rmtg)));
    effect::set_operation(d, e1, Some(operation(rmop)));
    card::register_effect(d, c, e1, false);
    let e2 = effect::clone(d, e1);
    effect::set_code(d, e2, EVENT_SPSUMMON_SUCCESS);
    card::register_effect(d, c, e2, false);
    // During the Main Phase (Quick Effect): You can target 1 monster on the field; it cannot be used as material for a Fusion, Synchro, Xyz, or Link Summon until the end of this Chain
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 2));
    effect::set_type(d, e3, EFFECT_TYPE_QUICK_O);
    effect::set_property(d, e3, EFFECT_FLAG_CARD_TARGET, 0);
    effect::set_code(d, e3, EVENT_FREE_CHAIN);
    effect::set_range(d, e3, LOCATION_MZONE);
    effect::set_hint_timing(d, e3, 0, Some(TIMING_MAIN_END | TIMINGS_CHECK_MONSTER));
    effect::set_count_limit(d, e3, 1, ID, 1, 0);
    effect::set_condition(d, e3, Some(condition(|d, _a| duel::is_main_phase(d, None))));
    effect::set_target(d, e3, Some(cost_target(mattg)));
    effect::set_operation(d, e3, Some(operation(matop)));
    card::register_effect(d, c, e3, false);
}
fn rmtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        let v1 = duel::get_decktop_group(d, tp, 3);
        return group::filter_count(d, &v1, &|d, c| card::is_able_to_remove(d, c, None, None, None), NO_EX) == 3;
    }
    duel::set_operation_info(d, 0, CATEGORY_REMOVE, None, 3, tp, LOCATION_DECK as i32);
    duel::set_possible_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, (LOCATION_DECK | LOCATION_REMOVED) as i32);
    true
}
fn spfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8) -> bool {
    card::is_set_card(d, c, &[SET_MILACRESY as u16]) && card::is_monster(d, c) && (card::is_location(d, c, LOCATION_DECK) || card::is_faceup(d, c)) && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None)
}
fn rmop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let g = duel::get_decktop_group(d, tp, 3);
    if g.len() < 3 {
        return;
    }
    duel::disable_shuffle_check(d, true);
    if duel::remove(d, &g, POS_FACEUP as u8, REASON_EFFECT, None, None) > 0 && duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && duel::is_existing_matching_card(d, Some(&|d, c| spfilter(d, c, e, tp)), tp, LOCATION_DECK | LOCATION_REMOVED, 0, 1, NO_EX) && duel::select_yes_no(d, tp, aux::stringid(ID, 1)) {
        duel::break_effect(d);
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
        let sg = duel::select_matching_card(d, tp, Some(&|d, c| spfilter(d, c, e, tp)), tp, LOCATION_DECK | LOCATION_REMOVED, 0, 1, 1, false, NO_EX).nil();
        if !sg.is_empty() {
            duel::special_summon(d, &sg, 0, tp, tp, false, false, POS_FACEUP as u8, None);
        }
    }
}
fn mattg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if let Some(chkc) = a.chkc() {
        return card::is_location(d, chkc, LOCATION_MZONE);
    }
    if a.chk == Some(0) {
        return duel::is_existing_target(d, None, tp, LOCATION_MZONE, LOCATION_MZONE, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TARGET as u64);
    duel::select_target(d, tp, None, tp, LOCATION_MZONE, LOCATION_MZONE, 1, 1, false, NO_EX);
    true
}
fn matop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tc = duel::first_target(d);
    if !card::is_relate_to_effect(d, tc.nil(), e) {
        return;
    }
    // It cannot be used as material for a Fusion, Synchro, Xyz, or Link Summon until the end of this Chain
    let v1 = effect::get_handler(d, e);
    let e1 = effect::create_effect(d, v1.nil());
    effect::set_description(d, e1, aux::stringid(ID, 3));
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
    effect::set_property(d, e1, EFFECT_FLAG_CLIENT_HINT, 0);
    effect::set_code(d, e1, EFFECT_CANNOT_BE_MATERIAL);
    effect::set_value_fn(d, e1, aux::cannotmatfilter(&[SUMMON_TYPE_FUSION, SUMMON_TYPE_SYNCHRO, SUMMON_TYPE_XYZ, SUMMON_TYPE_LINK]));
    effect::set_reset(d, e1, (RESET_EVENT | RESETS_STANDARD) | RESET_CHAIN, 1);
    card::register_effect(d, tc.nil(), e1, false);
}
