//! Rank-Up-Magic - Chaos Puppet Form
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 272000005;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_GIMMICK_PUPPET, SET_NUMBER_C, SET_CXYZ], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // During the Main Phase: Special Summon 1 "Gimmick Puppet" Xyz Monster from your Extra Deck or GY, then Special Summon from your Extra Deck, 1 "Number C" or "CXyz" monster that is 1 Rank higher than that monster, by using it as material
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e1, EFFECT_TYPE_ACTIVATE);
    effect::set_code(d, e1, EVENT_FREE_CHAIN);
    effect::set_hint_timing(d, e1, 0, Some(TIMING_MAIN_END));
    effect::set_count_limit(d, e1, 1, ID, 0, EFFECT_COUNT_CODE_DUEL as u8);
    effect::set_condition(d, e1, Some(condition(|d, _a| duel::is_main_phase(d, None))));
    effect::set_target(d, e1, Some(cost_target(target)));
    effect::set_operation(d, e1, Some(operation(activate)));
    card::register_effect(d, c, e1, false);
    // You can banish this card from your GY; look at your opponent's Deck and Extra Deck, and Special Summon 1 monster from among them to either player's field, ignoring its Summoning conditions
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e2, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e2, LOCATION_GRAVE);
    effect::set_count_limit(d, e2, 1, ID, 1, EFFECT_COUNT_CODE_DUEL as u8);
    effect::set_cost(d, e2, Some(cost::self_banish()));
    effect::set_target(d, e2, Some(cost_target(sptg)));
    effect::set_operation(d, e2, Some(operation(spop)));
    card::register_effect(d, c, e2, false);
}
fn filter1(d: &mut Duel, c: CardId, e: EffectId, tp: u8) -> bool {
    if !(card::is_set_card(d, c, &[SET_GIMMICK_PUPPET as u16]) && card::is_type(d, c, TYPE_XYZ) && (card::get_rank(d, c) > 0 || card::is_status(d, c, STATUS_NO_LEVEL)) && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None)) {
        return false;
    }
    if card::is_location(d, c, LOCATION_EXTRA) {
        if duel::get_location_count_from_ex(d, tp, Some(tp), NO_EX, duel::ExtraCard::Card(c), None).0 <= 0 {
            return false;
        }
    } else if duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 <= 0 {
        return false;
    }
    let pg = aux::get_must_be_material_group_opt(d, tp, Some(&CardSet::from_card(c)), tp, None, None, REASON_XYZ);
    (pg.len() <= 0 || (pg.len() == 1 && group::is_contains(&pg, c))) && { let v1 = card::get_rank(d, c) + 1; duel::is_existing_matching_card(d, Some(&|d, x| filter2(d, x, e, tp, c, v1)), tp, LOCATION_EXTRA, 0, 1, c.into()) }
}
fn filter2(d: &mut Duel, c: CardId, e: EffectId, tp: u8, mc: CardId, rk: u32) -> bool {
    if let Some(rum_limit) = crate::card_info(d, c).rum_limit {
        if !rum_limit(d, mc, e) {
            return false;
        }
    }
    card::is_type(d, c, TYPE_XYZ)
        && card::is_rank(d, c, &[rk])
        && card::is_set_card(d, c, &[SET_NUMBER_C as u16, SET_CXYZ as u16])
        && card::is_type_ctx(d, mc, TYPE_XYZ, Some(c), SUMMON_TYPE_XYZ as u64, Some(tp))
        && card::is_can_be_xyz_material(d, mc, Some(c), Some(tp), None)
        && duel::get_location_count_from_ex(d, tp, Some(tp), mc.into(), duel::ExtraCard::Card(c), None).0 > 0
        && card::is_can_be_special_summoned(d, c, e, SUMMON_TYPE_XYZ, tp, false, false, None, None, None)
}
fn target(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_player_can_special_summon_count(d, tp, 2) && duel::is_existing_matching_card(d, Some(&|d, c| filter1(d, c, e, tp)), tp, LOCATION_EXTRA | LOCATION_GRAVE, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 2, tp, (LOCATION_EXTRA | LOCATION_GRAVE) as i32);
    true
}
fn activate(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let v1 = duel::select_matching_card(d, tp, Some(&aux::necro_valley_filter(|d, c| filter1(d, c, e, tp))), tp, LOCATION_EXTRA | LOCATION_GRAVE, 0, 1, 1, false, NO_EX).nil();
    let tc = group::get_first(d, &v1);
    if tc.is_none() || duel::special_summon(d, tc.nil(), 0, tp, tp, false, false, POS_FACEUP as u8, None) == 0 {
        return;
    }
    let pg = aux::get_must_be_material_group_opt(d, tp, Some(&CardSet::from_card(tc.nil())), tp, None, None, REASON_XYZ);
    if pg.len() > 1 || (pg.len() == 1 && !group::is_contains(&pg, tc.nil())) {
        return;
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let v2 = card::get_rank(d, tc.nil()) + 1;
    let v3 = duel::select_matching_card(d, tp, Some(&|d, c| filter2(d, c, e, tp, tc.nil(), v2)), tp, LOCATION_EXTRA, 0, 1, 1, false, NO_EX).nil();
    let sc = group::get_first(d, &v3);
    if sc.is_some() {
        duel::break_effect(d);
        card::set_material(d, sc.nil(), CardSet::from_card(tc.nil()));
        duel::overlay(d, sc.nil(), tc.nil(), false);
        duel::special_summon(d, sc.nil(), SUMMON_TYPE_XYZ, tp, tp, false, false, POS_FACEUP as u8, None);
        card::complete_procedure(d, sc.nil());
    }
}
fn fieldcheck(d: &mut Duel, c: CardId, e: EffectId, tp: u8, p: u8) -> bool {
    if !card::is_can_be_special_summoned(d, c, e, 0, tp, true, false, Some(POS_FACEUP as u8), Some(p), None) {
        return false;
    }
    if card::is_location(d, c, LOCATION_EXTRA) {
        return duel::get_location_count_from_ex(d, p, Some(tp), NO_EX, duel::ExtraCard::Card(c), None).0 > 0;
    }
    duel::get_location_count(d, p, LOCATION_MZONE as u8, Some(tp), None, None).0 > 0
}
fn spfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8) -> bool {
    card::is_monster(d, c) && (fieldcheck(d, c, e, tp, tp) || fieldcheck(d, c, e, tp, 1 - tp))
}
fn sptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&|d, c| spfilter(d, c, e, tp)), tp, 0, LOCATION_DECK | LOCATION_EXTRA, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, 1 - tp, (LOCATION_DECK | LOCATION_EXTRA) as i32);
    true
}
fn spop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    // "look at ... and Special Summon": both parts are required, so do nothing if no monster can be Summoned
    let g = duel::get_field_group(d, tp, 0, LOCATION_DECK | LOCATION_EXTRA);
    let sg = group::filter(d, &g, &|d, c| spfilter(d, c, e, tp), NO_EX);
    if sg.is_empty() {
        return;
    }
    duel::confirm_cards(d, tp, &g);
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let v1 = group::select(d, &sg, tp, 1, 1, false, NO_EX).nil();
    let tc = group::get_first(d, &v1);
    let b1 = fieldcheck(d, tc.nil(), e, tp, tp);
    let b2 = fieldcheck(d, tc.nil(), e, tp, 1 - tp);
    let op = duel::select_effect(d, tp, &[(b1, aux::stringid(ID, 2)), (b2, aux::stringid(ID, 3))]);
    let p = if op == Some(1) { tp } else { (1 - tp) };
    duel::special_summon(d, tc.nil(), 0, tp, p, true, false, POS_FACEUP as u8, None);
    duel::shuffle_deck(d, 1 - tp);
    duel::shuffle_extra(d, 1 - tp);
}
