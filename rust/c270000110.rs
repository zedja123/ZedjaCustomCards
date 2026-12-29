//! Wiccanthrope Sperelfler
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000110;
const SET_WICCANTHROPE: u32 = 0xe01;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_WICCANTHROPE], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    // Xyz Summon procedure: 2 Level 5 monsters, or 1 Rank 4 or lower "Wiccanthrope" Xyz Monster you control
    xyz::add_procedure(d, c, None, Some(5), 2, Some(xyz::alter_filter(ovfilter)), Some(aux::stringid(ID, 0)), None, None, false, None);
    // "Wiccanthrope" monsters you control gain 300 ATK/DEF for each face-up banished Spell
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_FIELD);
    effect::set_code(d, e1, EFFECT_UPDATE_ATTACK);
    effect::set_range(d, e1, LOCATION_MZONE);
    effect::set_target_range(d, e1, LOCATION_MZONE, 0);
    effect::set_target(d, e1, Some(effect_card_fn(|d, _e, c| card::is_set_card(d, c, &[SET_WICCANTHROPE as u16]))));
    effect::set_value_fn(d, e1, effect_card_value(atkval));
    card::register_effect(d, c, e1, false);
    let e2 = effect::clone(d, e1);
    effect::set_code(d, e2, EFFECT_UPDATE_DEFENSE);
    card::register_effect(d, c, e2, false);
    // (Quick Effect): You can detach 1 material from this card; Special Summon 1 "Wiccanthrope" monster from your GY, but banish it when it leaves the field, then you can banish 1 Spell from your hand, field, or GY, and if you do, attach 1 Spell from your Deck to 1 Xyz Monster you control as material
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 1));
    effect::set_category(d, e3, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e3, EFFECT_TYPE_QUICK_O);
    effect::set_code(d, e3, EVENT_FREE_CHAIN);
    effect::set_range(d, e3, LOCATION_MZONE);
    effect::set_hint_timing(d, e3, 0, Some(TIMINGS_CHECK_MONSTER_E));
    effect::set_count_limit(d, e3, 1, ID, 0, 0);
    effect::set_cost(d, e3, Some(cost::detach_from_self(cost::Count::N(1), None, None)));
    effect::set_target(d, e3, Some(cost_target(sptg)));
    effect::set_operation(d, e3, Some(operation(spop)));
    card::register_effect(d, c, e3, false);
}
fn ovfilter(d: &mut Duel, c: CardId, tp: u8, lc: CardId) -> bool {
    card::is_faceup(d, c) && card::is_type_ctx(d, c, TYPE_XYZ, Some(lc), SUMMON_TYPE_XYZ as u64, Some(tp)) && card::is_rank_below(d, c, 4) && card::is_set_card_ctx(d, c, &[SET_WICCANTHROPE as u16], Some(lc), SUMMON_TYPE_XYZ as u64, Some(tp))
}
fn atkval(d: &mut Duel, _e: EffectId, _c: CardId) -> i64 {
    ((duel::get_matching_group_count(d, Some(&aux::faceup_filter(|d, c| card::is_spell(d, c))), 0, LOCATION_REMOVED, LOCATION_REMOVED, NO_EX) as i64)) * 300
}
fn spfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8) -> bool {
    card::is_set_card(d, c, &[SET_WICCANTHROPE as u16]) && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None)
}
fn sptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && duel::is_existing_matching_card(d, Some(&|d, c| spfilter(d, c, e, tp)), tp, LOCATION_GRAVE, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, LOCATION_GRAVE as i32);
    true
}
fn rmfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_spell(d, c) && card::is_able_to_remove(d, c, None, None, None)
}
fn xyzfilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    card::is_faceup(d, c) && card::is_type(d, c, TYPE_XYZ) && duel::is_existing_matching_card(d, Some(&|d, x| matfilter(d, x, c, tp)), tp, LOCATION_DECK, 0, 1, NO_EX)
}
fn matfilter(d: &mut Duel, c: CardId, xc: CardId, tp: u8) -> bool {
    card::is_spell(d, c) && card::is_can_be_xyz_material(d, c, Some(xc), Some(tp), Some(REASON_EFFECT))
}
fn spop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 <= 0 {
        return;
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let v1 = duel::select_matching_card(d, tp, Some(&aux::necro_valley_filter(|d, c| spfilter(d, c, e, tp))), tp, LOCATION_GRAVE, 0, 1, 1, false, NO_EX).nil();
    let tc = group::get_first(d, &v1);
    if !(tc.is_some() && duel::special_summon(d, tc.nil(), 0, tp, tp, false, false, POS_FACEUP as u8, None) > 0) {
        return;
    }
    // Banish it when it leaves the field
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, 3300);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
    effect::set_property(d, e1, EFFECT_FLAG_CANNOT_DISABLE + EFFECT_FLAG_CLIENT_HINT, 0);
    effect::set_code(d, e1, EFFECT_LEAVE_FIELD_REDIRECT);
    effect::set_value(d, e1, LOCATION_REMOVED as i64);
    effect::set_reset(d, e1, RESET_EVENT | RESETS_REDIRECT, 1);
    card::register_effect(d, tc.nil(), e1, true);
    // Then you can banish 1 Spell from your hand, field, or GY, and if you do, attach 1 Spell from your Deck to 1 Xyz Monster you control as material
    if duel::is_existing_matching_card(d, Some(&aux::necro_valley_filter(|d, c| rmfilter(d, c))), tp, (LOCATION_HAND | LOCATION_ONFIELD) | LOCATION_GRAVE, 0, 1, NO_EX) && duel::is_existing_matching_card(d, Some(&|d, c| xyzfilter(d, c, tp)), tp, LOCATION_MZONE, 0, 1, NO_EX) && duel::select_yes_no(d, tp, aux::stringid(ID, 2)) {
        duel::break_effect(d);
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_REMOVE as u64);
        let rg = duel::select_matching_card(d, tp, Some(&aux::necro_valley_filter(|d, c| rmfilter(d, c))), tp, (LOCATION_HAND | LOCATION_ONFIELD) | LOCATION_GRAVE, 0, 1, 1, false, NO_EX).nil();
        if rg.is_empty() || duel::remove(d, &rg, POS_FACEUP as u8, REASON_EFFECT, None, None) == 0 {
            return;
        }
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_FACEUP as u64);
        let v2 = duel::select_matching_card(d, tp, Some(&|d, c| xyzfilter(d, c, tp)), tp, LOCATION_MZONE, 0, 1, 1, false, NO_EX).nil();
        let xc = group::get_first(d, &v2);
        if xc.is_none() {
            return;
        }
        duel::hint_selection(d, xc.nil(), true);
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_XMATERIAL as u64);
        let mg = duel::select_matching_card(d, tp, Some(&|d, c| matfilter(d, c, xc.nil(), tp)), tp, LOCATION_DECK, 0, 1, 1, false, NO_EX).nil();
        if !mg.is_empty() {
            duel::overlay(d, xc.nil(), &mg, false);
        }
    }
}
