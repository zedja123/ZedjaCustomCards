//! Prismiant Flanirror
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000005;
const SET_PRISMIANT: u32 = 0xe00;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_PRISMIANT], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    // Synchro Summon procedure: 1 Tuner + 1+ non-Tuner monsters
    synchro::add_procedure(d, c, None, 1, 1, Some(synchro::non_tuner(None)), 1, 99, None, None, None, None, None);
    // If this card was Synchro Summoned using only "Prismiant" monsters as material, it is unaffected by other cards' effects, except the effects of "Prismiant" cards
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
    effect::set_property(d, e1, EFFECT_FLAG_SINGLE_RANGE, 0);
    effect::set_code(d, e1, EFFECT_IMMUNE_EFFECT);
    effect::set_range(d, e1, LOCATION_MZONE);
    effect::set_condition(d, e1, Some(condition(|d, a| {
        let e = a.e;
        { let v1 = effect::get_handler(d, e).nil(); card::is_synchro_summoned(d, v1) && effect::get_label(d, e) == 1 }
    })));
    effect::set_value_fn(d, e1, lua_fn(immval));
    card::register_effect(d, c, e1, false);
    // Check the materials used for its Synchro Summon
    let e1a = effect::create_effect(d, c);
    effect::set_type(d, e1a, EFFECT_TYPE_SINGLE);
    effect::set_code(d, e1a, EFFECT_MATERIAL_CHECK);
    effect::set_value_fn(d, e1a, lua_fn(matcheck));
    effect::set_label_object(d, e1a, Value::Effect(e1));
    card::register_effect(d, c, e1a, false);
    // During each End Phase: This card loses 500 ATK and 300 DEF
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 0));
    effect::set_category(d, e2, CATEGORY_ATKCHANGE + CATEGORY_DEFCHANGE);
    effect::set_type(d, e2, EFFECT_TYPE_FIELD + EFFECT_TYPE_TRIGGER_F);
    effect::set_code(d, e2, EVENT_PHASE + PHASE_END);
    effect::set_range(d, e2, LOCATION_MZONE);
    effect::set_count_limit(d, e2, 1, 0, 0, 0);
    effect::set_operation(d, e2, Some(operation(atkop)));
    card::register_effect(d, c, e2, false);
}
fn immval(d: &mut Duel, a: Args) -> bool {
    let e = a.e(0);
    let te = a.v(1).as_effect();
    effect::get_owner(d, te.nil()) != effect::get_owner(d, e) && { let v1 = effect::get_owner(d, te.nil()).nil(); !card::is_set_card(d, v1, &[SET_PRISMIANT as u16]) }
}
fn matcheck(d: &mut Duel, a: Args) {
    let e = a.e(0);
    let c = a.c(1);
    let mg = card::get_material(d, c);
    if !mg.is_empty() && group::filter_count(d, &mg, &|d, c| card::is_set_card(d, c, &[SET_PRISMIANT as u16]), NO_EX) == mg.len() {
        let v1 = effect::get_label_object(d, e).as_effect().nil();
        effect::set_label(d, v1, &[1]);
    } else {
        let v2 = effect::get_label_object(d, e).as_effect().nil();
        effect::set_label(d, v2, &[0]);
    }
}
fn atkop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let c = effect::get_handler(d, e).nil();
    if !(card::is_relate_to_effect(d, c, e) && card::is_faceup(d, c)) {
        return;
    }
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
    effect::set_code(d, e1, EFFECT_UPDATE_ATTACK);
    effect::set_value(d, e1, -500);
    effect::set_reset(d, e1, RESET_EVENT | RESETS_STANDARD_DISABLE, 1);
    card::register_effect(d, c, e1, false);
    let e2 = effect::clone(d, e1);
    effect::set_code(d, e2, EFFECT_UPDATE_DEFENSE);
    effect::set_value(d, e2, -300);
    card::register_effect(d, c, e2, false);
}
