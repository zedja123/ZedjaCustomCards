//! Zerg Ultralisk Cavern
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000610;
const SET_ZERG: u32 = 0xe06;
const COUNTER_EVOLUTION: u32 = 0xe06;
const CARD_HATCHERY: u32 = 270000606;
const CARD_ULTRALISK: u32 = 270000605;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[CARD_HATCHERY, CARD_ULTRALISK], listed_series: &[SET_ZERG], counter_place_list: &[COUNTER_EVOLUTION], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_counter_permit(d, c, COUNTER_EVOLUTION as u16, None, None);
    card::set_counter_limit(d, c, COUNTER_EVOLUTION as u16, 5);
    // You can only control 1 "Zerg Ultralisk Cavern"
    card::set_unique_on_field(d, c, 1, 0, card::UniqueCode::Code(ID), None);
    // Activate
    let e0 = effect::create_effect(d, c);
    effect::set_type(d, e0, EFFECT_TYPE_ACTIVATE);
    effect::set_code(d, e0, EVENT_FREE_CHAIN);
    effect::set_hint_timing(d, e0, 0, Some(TIMING_MAIN_END | TIMINGS_CHECK_MONSTER));
    card::register_effect(d, c, e0, false);
    // If you control a face-up "Zerg" monster or "Zerg Hatchery", activate this card from your hand
    let e00 = effect::create_effect(d, c);
    effect::set_type(d, e00, EFFECT_TYPE_SINGLE);
    effect::set_code(d, e00, EFFECT_TRAP_ACT_IN_HAND);
    effect::set_condition(d, e00, Some(condition(handcon)));
    card::register_effect(d, c, e00, false);
    // Each time a "Zerg" Fusion Monster(s) is Special Summoned to your field, place 1 Evolution Counter on this card
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_FIELD + EFFECT_TYPE_CONTINUOUS);
    effect::set_code(d, e1, EVENT_SPSUMMON_SUCCESS);
    effect::set_range(d, e1, LOCATION_SZONE);
    effect::set_operation(d, e1, Some(operation(ctop)));
    card::register_effect(d, c, e1, false);
    // 1+: This card cannot be destroyed by battle
    let e2 = effect::create_effect(d, c);
    effect::set_type(d, e2, EFFECT_TYPE_FIELD);
    effect::set_code(d, e2, EFFECT_INDESTRUCTABLE_BATTLE);
    effect::set_range(d, e2, LOCATION_SZONE);
    effect::set_target_range(d, e2, LOCATION_MZONE, 0);
    effect::set_condition(d, e2, Some(condition(|d, a| {
        let e = a.e;
        { let v1 = effect::get_handler(d, e).nil(); card::get_counter(d, v1, COUNTER_EVOLUTION as u16) >= 1 }
    })));
    effect::set_target(d, e2, Some(effect_card_fn(unittg)));
    effect::set_value(d, e2, 1);
    card::register_effect(d, c, e2, false);
    // 3+: This card cannot be destroyed by your opponent's card effects
    let e3 = effect::create_effect(d, c);
    effect::set_type(d, e3, EFFECT_TYPE_FIELD);
    effect::set_code(d, e3, EFFECT_INDESTRUCTABLE_EFFECT);
    effect::set_range(d, e3, LOCATION_SZONE);
    effect::set_target_range(d, e3, LOCATION_MZONE, 0);
    effect::set_condition(d, e3, Some(condition(|d, a| {
        let e = a.e;
        { let v1 = effect::get_handler(d, e).nil(); card::get_counter(d, v1, COUNTER_EVOLUTION as u16) >= 3 }
    })));
    effect::set_target(d, e3, Some(effect_card_fn(unittg)));
    effect::set_value_fn(d, e3, aux::indoval());
    card::register_effect(d, c, e3, false);
    // "Zerg Ultralisk" gains effects, based on the number of Evolution Counters: the last step is in its own script
}
fn actfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c) && ((card::is_monster(d, c) && card::is_set_card(d, c, &[SET_ZERG as u16])) || card::is_code(d, c, &[CARD_HATCHERY]))
}
fn handcon(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let v1 = effect::get_handler_player(d, e);
    duel::is_existing_matching_card(d, Some(&actfilter), v1, LOCATION_ONFIELD, 0, 1, NO_EX)
}
fn ctfilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_ZERG as u16]) && card::is_fusion_monster(d, c) && card::is_controler(d, c, tp)
}
fn ctop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let eg = a.eg.clone();
    if group::is_exists(d, eg.as_ref().nil(), &|d, c| ctfilter(d, c, tp), 1, NO_EX) {
        let v1 = effect::get_handler(d, e).nil();
        card::add_counter(d, v1, COUNTER_EVOLUTION as u16, 1, false);
    }
}
fn unittg(d: &mut Duel, _e: EffectId, c: CardId) -> bool {
    card::is_code(d, c, &[CARD_ULTRALISK]) && !card::is_disabled(d, c)
}
