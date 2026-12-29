//! Milacresy Darkllunism Defense
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000508;
const SET_MILACRESY: u32 = 0xe05;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_MILACRESY], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // When a monster effect or a Spell/Trap Card is activated while you control a "Milacresy" monster: Negate the activation, and if you do, destroy that card
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_NEGATE + CATEGORY_DESTROY);
    effect::set_type(d, e1, EFFECT_TYPE_ACTIVATE);
    effect::set_code(d, e1, EVENT_CHAINING);
    effect::set_count_limit(d, e1, 1, ID, 0, 0);
    effect::set_condition(d, e1, Some(condition(negcon)));
    effect::set_target(d, e1, Some(cost_target(negtg)));
    effect::set_operation(d, e1, Some(operation(negop)));
    card::register_effect(d, c, e1, false);
    // If this card is banished: You can Set this card
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_type(d, e2, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e2, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e2, EVENT_REMOVE);
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_target(d, e2, Some(cost_target(settg)));
    effect::set_operation(d, e2, Some(operation(setop)));
    card::register_effect(d, c, e2, false);
}
fn negcon(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    let ev = a.ev;
    let re = a.re;
    (effect::is_monster_effect(d, re.nil()) || effect::is_has_type(d, re.nil(), EFFECT_TYPE_ACTIVATE)) && duel::is_chain_negatable(d, ev as u8) && duel::is_existing_matching_card(d, Some(&aux::faceup_filter(|d, c| card::is_set_card(d, c, &[SET_MILACRESY as u16]))), tp, LOCATION_MZONE, 0, 1, NO_EX)
}
fn negtg(d: &mut Duel, a: &EffArgs) -> bool {
    let eg = a.eg.clone();
    let re = a.re;
    if a.chk == Some(0) {
        return true;
    }
    let rc = effect::get_handler(d, re.nil()).nil();
    duel::set_operation_info(d, 0, CATEGORY_NEGATE, eg.clone(), 1, 0, 0);
    if card::is_destructable(d, rc, None) && card::is_relate_to_effect(d, rc, re.nil()) {
        duel::set_operation_info(d, 0, CATEGORY_DESTROY, eg.clone(), 1, 0, 0);
    }
    true
}
fn negop(d: &mut Duel, a: &EffArgs) {
    let eg = a.eg.clone();
    let ev = a.ev;
    let re = a.re;
    if duel::negate_activation(d, ev as u8) && { let v1 = effect::get_handler(d, re.nil()).nil(); card::is_relate_to_effect(d, v1, re.nil()) } {
        duel::destroy(d, eg.clone().nil(), REASON_EFFECT, None, None);
    }
}
fn settg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return card::is_faceup(d, c) && card::is_s_setable(d, c, false, None);
    }
    true
}
fn setop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if card::is_relate_to_effect(d, c, e) {
        duel::s_set(d, tp, c, None, true);
    }
}
