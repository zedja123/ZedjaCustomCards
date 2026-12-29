//! Lavoisier S.T.O.P.
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000309;
const SET_LAVOISIER: u32 = 0xe03;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_LAVOISIER], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // When your opponent activates a Spell/Trap Card or effect: Destroy 1 "Lavoisier" card you control; negate the activation, and if you do, banish that card
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_NEGATE + CATEGORY_REMOVE);
    effect::set_type(d, e1, EFFECT_TYPE_ACTIVATE);
    effect::set_property(d, e1, EFFECT_FLAG_DAMAGE_STEP + EFFECT_FLAG_DAMAGE_CAL, 0);
    effect::set_code(d, e1, EVENT_CHAINING);
    effect::set_condition(d, e1, Some(condition(negcon)));
    effect::set_cost(d, e1, Some(cost_target(negcost)));
    effect::set_target(d, e1, Some(cost_target(negtg)));
    effect::set_operation(d, e1, Some(operation(negop)));
    card::register_effect(d, c, e1, false);
    // If a "Lavoisier" card you control would be destroyed by a card effect, you can banish this card from your GY instead
    let e2 = effect::create_effect(d, c);
    effect::set_type(d, e2, EFFECT_TYPE_CONTINUOUS + EFFECT_TYPE_FIELD);
    effect::set_code(d, e2, EFFECT_DESTROY_REPLACE);
    effect::set_range(d, e2, LOCATION_GRAVE);
    effect::set_target(d, e2, Some(cost_target(reptg)));
    effect::set_value_fn(d, e2, effect_card_fn(repval));
    effect::set_operation(d, e2, Some(operation(repop)));
    card::register_effect(d, c, e2, false);
}
fn negcon(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    let ev = a.ev;
    let re = a.re;
    let rp = a.rp;
    rp == (1 - tp) && effect::is_spell_trap_effect(d, re.nil()) && duel::is_chain_negatable(d, ev as u8)
}
fn costfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_LAVOISIER as u16]) && card::is_destructable(d, c, None)
}
fn negcost(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&costfilter), tp, LOCATION_ONFIELD, 0, 1, c.into());
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_DESTROY as u64);
    let g = duel::select_matching_card(d, tp, Some(&costfilter), tp, LOCATION_ONFIELD, 0, 1, 1, false, c.into()).nil();
    duel::destroy(d, &g, REASON_COST, None, None);
    true
}
fn negtg(d: &mut Duel, a: &EffArgs) -> bool {
    let eg = a.eg.clone();
    let re = a.re;
    if a.chk == Some(0) {
        return true;
    }
    let rc = effect::get_handler(d, re.nil()).nil();
    duel::set_operation_info(d, 0, CATEGORY_NEGATE, eg.clone(), 1, 0, 0);
    if card::is_relate_to_effect(d, rc, re.nil()) && card::is_able_to_remove(d, rc, None, None, None) {
        duel::set_operation_info(d, 0, CATEGORY_REMOVE, eg.clone(), 1, 0, 0);
    }
    true
}
fn negop(d: &mut Duel, a: &EffArgs) {
    let eg = a.eg.clone();
    let ev = a.ev;
    let re = a.re;
    if duel::negate_activation(d, ev as u8) && { let v1 = effect::get_handler(d, re.nil()).nil(); card::is_relate_to_effect(d, v1, re.nil()) } {
        duel::remove(d, eg.clone().nil(), POS_FACEUP as u8, REASON_EFFECT, None, None);
    }
}
fn repfilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_LAVOISIER as u16]) && card::is_controler(d, c, tp) && card::is_on_field(d, c) && card::is_reason(d, c, REASON_EFFECT) && !card::is_reason(d, c, REASON_REPLACE)
}
fn reptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let eg = a.eg.clone();
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return card::is_able_to_remove(d, c, None, None, None) && group::is_exists(d, eg.as_ref().nil(), &|d, c| repfilter(d, c, tp), 1, NO_EX);
    }
    duel::select_effect_yes_no(d, tp, c, Some(96))
}
fn repval(d: &mut Duel, e: EffectId, c: CardId) -> bool {
    let v1 = effect::get_handler_player(d, e);
    repfilter(d, c, v1)
}
fn repop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let v1 = effect::get_handler(d, e);
    duel::remove(d, v1.nil(), POS_FACEUP as u8, REASON_EFFECT | REASON_REPLACE, None, None);
}
