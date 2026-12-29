//! Wiccanthrope Enchantment
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000107;
const SET_WICCANTHROPE: u32 = 0xe01;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_WICCANTHROPE], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // If you control a face-up "Wiccanthrope" monster: Target 1 card on the field; apply the appropriate effect
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_DESTROY);
    effect::set_type(d, e1, EFFECT_TYPE_ACTIVATE);
    effect::set_property(d, e1, EFFECT_FLAG_CARD_TARGET, 0);
    effect::set_code(d, e1, EVENT_FREE_CHAIN);
    effect::set_hint_timing(d, e1, 0, Some(TIMINGS_CHECK_MONSTER_E));
    effect::set_count_limit(d, e1, 1, ID, 0, 0);
    effect::set_condition(d, e1, Some(condition(cond)));
    effect::set_target(d, e1, Some(cost_target(target)));
    effect::set_operation(d, e1, Some(operation(activate)));
    card::register_effect(d, c, e1, false);
    // If this card is banished: You can draw 1 card
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_DRAW);
    effect::set_type(d, e2, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e2, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e2, EVENT_REMOVE);
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_target(d, e2, Some(cost_target(drtg)));
    effect::set_operation(d, e2, Some(operation(drop_op)));
    card::register_effect(d, c, e2, false);
}
fn cfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_WICCANTHROPE as u16])
}
fn cond(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    duel::is_existing_matching_card(d, Some(&cfilter), tp, LOCATION_MZONE, 0, 1, NO_EX)
}
fn ownfilter(d: &mut Duel, c: Option<CardId>, tp: u8) -> bool {
    card::is_controler(d, c.nil(), tp) && card::is_faceup(d, c.nil()) && card::is_set_card(d, c.nil(), &[SET_WICCANTHROPE as u16])
}
fn target(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if let Some(chkc) = a.chkc() {
        return card::is_on_field(d, chkc) && chkc != c;
    }
    if a.chk == Some(0) {
        return duel::is_existing_target(d, None, tp, LOCATION_ONFIELD, LOCATION_ONFIELD, 1, c.into());
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TARGET as u64);
    let v1 = duel::select_target(d, tp, None, tp, LOCATION_ONFIELD, LOCATION_ONFIELD, 1, 1, false, c.into()).nil();
    let tc = group::get_first(d, &v1);
    if !ownfilter(d, tc, tp) {
        duel::set_operation_info(d, 0, CATEGORY_DESTROY, tc.map(CardSet::from_card), 1, 0, 0);
    }
    true
}
fn activate(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    let tc = duel::first_target(d);
    if !card::is_relate_to_effect(d, tc.nil(), e) {
        return;
    }
    if ownfilter(d, tc, tp) {
        // "Wiccanthrope" card you control: It cannot be destroyed by battle or card effects this turn
        let e1 = effect::create_effect(d, c);
        effect::set_description(d, e1, 3000);
        effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
        effect::set_property(d, e1, EFFECT_FLAG_CLIENT_HINT, 0);
        effect::set_code(d, e1, EFFECT_INDESTRUCTABLE_BATTLE);
        effect::set_value(d, e1, 1);
        effect::set_reset(d, e1, ((RESET_EVENT | RESETS_STANDARD) | RESET_PHASE) | PHASE_END, 1);
        card::register_effect(d, tc.nil(), e1, false);
        let e2 = effect::clone(d, e1);
        effect::set_description(d, e2, 3001);
        effect::set_code(d, e2, EFFECT_INDESTRUCTABLE_EFFECT);
        card::register_effect(d, tc.nil(), e2, false);
    } else {
        // Any other card: Destroy it, then, if you control a "Wiccanthrope" Xyz Monster, neither player can Set or Special Summon cards with its original name for the rest of this turn
        let code = card::get_original_code_rule(d, tc.nil())[0];
        if duel::destroy(d, tc.nil(), REASON_EFFECT, None, None) > 0 && duel::is_existing_matching_card(d, Some(&xyzfilter), tp, LOCATION_MZONE, 0, 1, NO_EX) {
            duel::break_effect(d);
            let e1 = effect::create_effect(d, c);
            effect::set_description(d, e1, aux::stringid(ID, 2));
            effect::set_type(d, e1, EFFECT_TYPE_FIELD);
            effect::set_property(d, e1, EFFECT_FLAG_PLAYER_TARGET + EFFECT_FLAG_CLIENT_HINT, 0);
            effect::set_code(d, e1, EFFECT_CANNOT_SPECIAL_SUMMON);
            effect::set_target_range(d, e1, 1, 1);
            effect::set_label(d, e1, &[code as i64]);
            effect::set_target(d, e1, Some(effect_card_fn(|d, e, c| { let v1 = effect::get_label(d, e); card::is_original_code_rule(d, c, &[v1 as u32]) })));
            effect::set_reset(d, e1, RESET_PHASE | PHASE_END, 1);
            duel::register_effect(d, e1, tp);
            let e2 = effect::clone(d, e1);
            effect::set_code(d, e2, EFFECT_CANNOT_MSET);
            duel::register_effect(d, e2, tp);
            let e3 = effect::clone(d, e1);
            effect::set_code(d, e3, EFFECT_CANNOT_SSET);
            duel::register_effect(d, e3, tp);
        }
    }
}
fn xyzfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_WICCANTHROPE as u16]) && card::is_type(d, c, TYPE_XYZ)
}
fn drtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_player_can_draw(d, tp, 1);
    }
    duel::set_target_player(d, tp);
    duel::set_target_param(d, 1);
    duel::set_operation_info(d, 0, CATEGORY_DRAW, None, 0, tp, 1);
    true
}
fn drop_op(d: &mut Duel, _a: &EffArgs) {
    let info = duel::get_chain_info(d, 0, &[CHAININFO_TARGET_PLAYER, CHAININFO_TARGET_PARAM]);
    let p = info[0].int() as u8;
    let d_ = info[1].int() as u32;
    duel::draw(d, p, d_, REASON_EFFECT);
}
