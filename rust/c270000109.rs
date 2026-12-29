//! Wiccanthrope Spedallacer
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000109;
const SET_WICCANTHROPE: u32 = 0xe01;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_WICCANTHROPE], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    // Xyz Summon procedure: 2 Level 4 monsters, including a "Wiccanthrope" monster
    xyz::add_procedure(d, c, None, Some(4), 2, None, None, None, None, false, Some(xyz::ex_chk(xyzcheck)));
    // If this card is Xyz Summoned: You can target 1 "Wiccanthrope" card in your GY; add it to your hand
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_TOHAND);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e1, EFFECT_FLAG_CARD_TARGET + EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e1, EVENT_SPSUMMON_SUCCESS);
    effect::set_count_limit(d, e1, 1, ID, 0, 0);
    effect::set_condition(d, e1, Some(condition(|d, a| {
        let e = a.e;
        { let v1 = effect::get_handler(d, e).nil(); card::is_xyz_summoned(d, v1) }
    })));
    effect::set_target(d, e1, Some(cost_target(thtg)));
    effect::set_operation(d, e1, Some(operation(thop)));
    card::register_effect(d, c, e1, false);
    // (Quick Effect): You can detach 1 material from this card, then target 1 face-up card on the field; negate its effects until the end of this turn, then you can banish 1 Spell from your hand, field, or GY, and if you do, inflict 500 damage to your opponent
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_DISABLE + CATEGORY_DAMAGE);
    effect::set_type(d, e2, EFFECT_TYPE_QUICK_O);
    effect::set_property(d, e2, EFFECT_FLAG_CARD_TARGET, 0);
    effect::set_code(d, e2, EVENT_FREE_CHAIN);
    effect::set_range(d, e2, LOCATION_MZONE);
    effect::set_hint_timing(d, e2, 0, Some(TIMINGS_CHECK_MONSTER_E));
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_cost(d, e2, Some(cost::detach_from_self(cost::Count::N(1), None, None)));
    effect::set_target(d, e2, Some(cost_target(distg)));
    effect::set_operation(d, e2, Some(operation(disop)));
    card::register_effect(d, c, e2, false);
}
fn xyzcheck(d: &mut Duel, g: &CardSet, tp: u8, xyz_: CardId) -> bool {
    group::is_exists(d, g, &|d, c| card::is_set_card_ctx(d, c, &[SET_WICCANTHROPE as u16], Some(xyz_), SUMMON_TYPE_XYZ as u64, Some(tp)), 1, NO_EX)
}
fn thfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_WICCANTHROPE as u16]) && card::is_able_to_hand(d, c, None)
}
fn thtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if let Some(chkc) = a.chkc() {
        return card::is_controler(d, chkc, tp) && card::is_location(d, chkc, LOCATION_GRAVE) && thfilter(d, chkc);
    }
    if a.chk == Some(0) {
        return duel::is_existing_target(d, Some(&thfilter), tp, LOCATION_GRAVE, 0, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_ATOHAND as u64);
    let g = duel::select_target(d, tp, Some(&thfilter), tp, LOCATION_GRAVE, 0, 1, 1, false, NO_EX);
    duel::set_operation_info(d, 0, CATEGORY_TOHAND, g.clone(), 1, 0, 0);
    true
}
fn thop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let tc = duel::first_target(d);
    if card::is_relate_to_effect(d, tc.nil(), e) {
        duel::send_to_hand(d, tc.nil(), None, REASON_EFFECT, None);
        duel::confirm_cards(d, 1 - tp, tc.nil());
    }
}
fn distg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if let Some(chkc) = a.chkc() {
        return card::is_on_field(d, chkc) && card::is_negatable(d, chkc);
    }
    if a.chk == Some(0) {
        return duel::is_existing_target(d, Some(&|d, c| card::is_negatable(d, c)), tp, LOCATION_ONFIELD, LOCATION_ONFIELD, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_NEGATE as u64);
    let g = duel::select_target(d, tp, Some(&|d, c| card::is_negatable(d, c)), tp, LOCATION_ONFIELD, LOCATION_ONFIELD, 1, 1, false, NO_EX);
    duel::set_operation_info(d, 0, CATEGORY_DISABLE, g.clone(), 1, 0, 0);
    duel::set_possible_operation_info(d, 0, CATEGORY_DAMAGE, None, 0, 1 - tp, 500);
    true
}
fn rmfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_spell(d, c) && card::is_able_to_remove(d, c, None, None, None)
}
fn disop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let tc = duel::first_target(d);
    if !(card::is_relate_to_effect(d, tc.nil(), e) && card::is_faceup(d, tc.nil()) && card::is_can_be_disabled_by_effect(d, tc.nil(), e, true)) {
        return;
    }
    // Negate its effects until the end of this turn
    let v1 = effect::get_handler(d, e);
    card::negate_effects(d, tc.nil(), v1.nil(), Some(RESET_PHASE | PHASE_END), true, None);
    duel::adjust_instantly(d, tc);
    // Then you can banish 1 Spell from your hand, field, or GY, and if you do, inflict 500 damage to your opponent
    if duel::is_existing_matching_card(d, Some(&aux::necro_valley_filter(|d, c| rmfilter(d, c))), tp, (LOCATION_HAND | LOCATION_ONFIELD) | LOCATION_GRAVE, 0, 1, NO_EX) && duel::select_yes_no(d, tp, aux::stringid(ID, 2)) {
        duel::break_effect(d);
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_REMOVE as u64);
        let rg = duel::select_matching_card(d, tp, Some(&aux::necro_valley_filter(|d, c| rmfilter(d, c))), tp, (LOCATION_HAND | LOCATION_ONFIELD) | LOCATION_GRAVE, 0, 1, 1, false, NO_EX).nil();
        if !rg.is_empty() && duel::remove(d, &rg, POS_FACEUP as u8, REASON_EFFECT, None, None) > 0 {
            duel::damage(d, 1 - tp, 500, REASON_EFFECT, false, None);
        }
    }
}
