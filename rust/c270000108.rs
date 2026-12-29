//! Wiccanthrope Wataquera
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000108;
const SET_WICCANTHROPE: u32 = 0xe01;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_WICCANTHROPE], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    // Xyz Summon procedure: 2 Level 4 monsters, including a "Wiccanthrope" monster
    xyz::add_procedure(d, c, None, Some(4), 2, None, None, None, None, false, Some(xyz::ex_chk(xyzcheck)));
    // If this card is Xyz Summoned: You can target 1 Spell/Trap on the field; attach it to this card as material
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e1, EFFECT_FLAG_CARD_TARGET + EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e1, EVENT_SPSUMMON_SUCCESS);
    effect::set_count_limit(d, e1, 1, ID, 0, 0);
    effect::set_condition(d, e1, Some(condition(|d, a| {
        let e = a.e;
        { let v1 = effect::get_handler(d, e).nil(); card::is_xyz_summoned(d, v1) }
    })));
    effect::set_target(d, e1, Some(cost_target(attachtg)));
    effect::set_operation(d, e1, Some(operation(attachop)));
    card::register_effect(d, c, e1, false);
    // (Quick Effect): You can detach 1 material from this card; destroy 1 card on the field, then you can banish 1 Spell from your hand, field, or GY, and if you do, Set 1 "Wiccanthrope" Spell directly from your Deck, and it can be activated this turn
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_DESTROY);
    effect::set_type(d, e2, EFFECT_TYPE_QUICK_O);
    effect::set_code(d, e2, EVENT_FREE_CHAIN);
    effect::set_range(d, e2, LOCATION_MZONE);
    effect::set_hint_timing(d, e2, 0, Some(TIMINGS_CHECK_MONSTER_E));
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_cost(d, e2, Some(cost::detach_from_self(cost::Count::N(1), None, None)));
    effect::set_target(d, e2, Some(cost_target(destg)));
    effect::set_operation(d, e2, Some(operation(desop)));
    card::register_effect(d, c, e2, false);
}
fn xyzcheck(d: &mut Duel, g: &CardSet, tp: u8, xyz_: CardId) -> bool {
    group::is_exists(d, g, &|d, c| card::is_set_card_ctx(d, c, &[SET_WICCANTHROPE as u16], Some(xyz_), SUMMON_TYPE_XYZ as u64, Some(tp)), 1, NO_EX)
}
fn attachfilter(d: &mut Duel, c: CardId, xc: CardId, tp: u8) -> bool {
    card::is_spell_trap(d, c) && card::is_can_be_xyz_material(d, c, Some(xc), Some(tp), Some(REASON_EFFECT))
}
fn attachtg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if let Some(chkc) = a.chkc() {
        return card::is_on_field(d, chkc) && attachfilter(d, chkc, c, tp);
    }
    if a.chk == Some(0) {
        return duel::is_existing_target(d, Some(&|d, x| attachfilter(d, x, c, tp)), tp, LOCATION_ONFIELD, LOCATION_ONFIELD, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_XMATERIAL as u64);
    duel::select_target(d, tp, Some(&|d, x| attachfilter(d, x, c, tp)), tp, LOCATION_ONFIELD, LOCATION_ONFIELD, 1, 1, false, NO_EX);
    true
}
fn attachop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let c = effect::get_handler(d, e).nil();
    let tc = duel::first_target(d);
    if card::is_relate_to_effect(d, c, e) && card::is_relate_to_effect(d, tc.nil(), e) && !card::is_immune_to_effect(d, tc.nil(), e) {
        duel::overlay(d, c, tc.nil(), true);
    }
}
fn destg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, None, tp, LOCATION_ONFIELD, LOCATION_ONFIELD, 1, NO_EX);
    }
    let g = duel::get_field_group(d, tp, LOCATION_ONFIELD, LOCATION_ONFIELD);
    duel::set_operation_info(d, 0, CATEGORY_DESTROY, Some(g.clone()), 1, 0, 0);
    true
}
fn rmfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_spell(d, c) && card::is_able_to_remove(d, c, None, None, None)
}
fn setfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_WICCANTHROPE as u16]) && card::is_spell(d, c) && card::is_s_setable(d, c, false, None)
}
fn desop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_DESTROY as u64);
    let dg = duel::select_matching_card(d, tp, None, tp, LOCATION_ONFIELD, LOCATION_ONFIELD, 1, 1, false, NO_EX).nil();
    if dg.is_empty() {
        return;
    }
    duel::hint_selection(d, &dg, true);
    if duel::destroy(d, &dg, REASON_EFFECT, None, None) == 0 {
        return;
    }
    // Then you can banish 1 Spell from your hand, field, or GY, and if you do, Set 1 "Wiccanthrope" Spell directly from your Deck
    if duel::is_existing_matching_card(d, Some(&aux::necro_valley_filter(|d, c| rmfilter(d, c))), tp, (LOCATION_HAND | LOCATION_ONFIELD) | LOCATION_GRAVE, 0, 1, NO_EX) && duel::is_existing_matching_card(d, Some(&setfilter), tp, LOCATION_DECK, 0, 1, NO_EX) && duel::select_yes_no(d, tp, aux::stringid(ID, 2)) {
        duel::break_effect(d);
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_REMOVE as u64);
        let rg = duel::select_matching_card(d, tp, Some(&aux::necro_valley_filter(|d, c| rmfilter(d, c))), tp, (LOCATION_HAND | LOCATION_ONFIELD) | LOCATION_GRAVE, 0, 1, 1, false, NO_EX).nil();
        if rg.is_empty() || duel::remove(d, &rg, POS_FACEUP as u8, REASON_EFFECT, None, None) == 0 {
            return;
        }
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SET as u64);
        let v1 = duel::select_matching_card(d, tp, Some(&setfilter), tp, LOCATION_DECK, 0, 1, 1, false, NO_EX).nil();
        let sc = group::get_first(d, &v1);
        if sc.is_some() && duel::s_set(d, tp, sc.nil(), None, true) > 0 && card::is_quick_play_spell(d, sc.nil()) {
            // It can be activated this turn
            let v2 = effect::get_handler(d, e);
            let e1 = effect::create_effect(d, v2.nil());
            effect::set_description(d, e1, aux::stringid(ID, 3));
            effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
            effect::set_property(d, e1, EFFECT_FLAG_SET_AVAILABLE + EFFECT_FLAG_CLIENT_HINT, 0);
            effect::set_code(d, e1, EFFECT_QP_ACT_IN_SET_TURN);
            effect::set_reset(d, e1, RESET_EVENT | RESETS_STANDARD, 1);
            card::register_effect(d, sc.nil(), e1, false);
        }
    }
}
