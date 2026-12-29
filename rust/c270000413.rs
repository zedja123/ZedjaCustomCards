//! Build Rider - Rabbit Tank Sparkling
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000413;
const SET_BUILD_RIDER: u32 = 0x1e04;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_BUILD_RIDER], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    card::add_must_be_link_summoned(d, c);
    // Link Summon procedure: 1+ "Build Rider" monsters
    link::add_procedure(d, c, Some(mat_filter(|d, c, sc, st, tp| card::is_set_card_ctx(d, c, &[SET_BUILD_RIDER as u16], sc, st, Some(tp)))), 1, None, None, None, None);
    // You can only Link Summon "Build Rider - Rabbit Tank Sparkling" once per turn
    let e0 = effect::create_effect(d, c);
    effect::set_type(d, e0, EFFECT_TYPE_SINGLE + EFFECT_TYPE_CONTINUOUS);
    effect::set_property(d, e0, EFFECT_FLAG_CANNOT_DISABLE, 0);
    effect::set_code(d, e0, EVENT_SPSUMMON_SUCCESS);
    effect::set_condition(d, e0, Some(condition(|d, a| {
        let e = a.e;
        { let v1 = effect::get_handler(d, e).nil(); card::is_link_summoned(d, v1) }
    })));
    effect::set_operation(d, e0, Some(operation(regop)));
    card::register_effect(d, c, e0, false);
    // This card is also FIRE-Attribute
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
    effect::set_property(d, e1, EFFECT_FLAG_SINGLE_RANGE, 0);
    effect::set_code(d, e1, EFFECT_ADD_ATTRIBUTE);
    effect::set_range(d, e1, LOCATION_MZONE);
    effect::set_value(d, e1, ATTRIBUTE_FIRE as i64);
    card::register_effect(d, c, e1, false);
    // Cannot be targeted by card effects
    let e2 = effect::create_effect(d, c);
    effect::set_type(d, e2, EFFECT_TYPE_SINGLE);
    effect::set_property(d, e2, EFFECT_FLAG_SINGLE_RANGE, 0);
    effect::set_code(d, e2, EFFECT_CANNOT_BE_EFFECT_TARGET);
    effect::set_range(d, e2, LOCATION_MZONE);
    effect::set_value(d, e2, 1);
    card::register_effect(d, c, e2, false);
    // Once per turn, during the Battle Phase (Quick Effect): You can have this card gain ATK equal to half the combined original ATK of all monsters your opponent controls until the end of the Battle Phase, also it can attack all monsters your opponent controls once each this turn
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 0));
    effect::set_category(d, e3, CATEGORY_ATKCHANGE);
    effect::set_type(d, e3, EFFECT_TYPE_QUICK_O);
    effect::set_code(d, e3, EVENT_FREE_CHAIN);
    effect::set_range(d, e3, LOCATION_MZONE);
    effect::set_hint_timing(d, e3, TIMING_BATTLE_START | TIMING_BATTLE_PHASE, None);
    effect::set_count_limit(d, e3, 1, 0, 0, 0);
    effect::set_condition(d, e3, Some(condition(|d, _a| duel::is_battle_phase(d, None) && !duel::is_damage_step(d, None))));
    effect::set_operation(d, e3, Some(operation(atkop)));
    card::register_effect(d, c, e3, false);
    // If you control another face-up "Build Rider" monster, your opponent cannot activate cards or effects during the Battle Phase
    let e4 = effect::create_effect(d, c);
    effect::set_type(d, e4, EFFECT_TYPE_FIELD);
    effect::set_property(d, e4, EFFECT_FLAG_PLAYER_TARGET, 0);
    effect::set_code(d, e4, EFFECT_CANNOT_ACTIVATE);
    effect::set_range(d, e4, LOCATION_MZONE);
    effect::set_target_range(d, e4, 0, 1);
    effect::set_condition(d, e4, Some(condition(actcon)));
    effect::set_value(d, e4, 1);
    card::register_effect(d, c, e4, false);
}
fn regop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    // You cannot Link Summon "Build Rider - Rabbit Tank Sparkling" for the rest of this turn
    let v1 = effect::get_handler(d, e);
    let e1 = effect::create_effect(d, v1.nil());
    effect::set_type(d, e1, EFFECT_TYPE_FIELD);
    effect::set_property(d, e1, EFFECT_FLAG_PLAYER_TARGET, 0);
    effect::set_code(d, e1, EFFECT_CANNOT_SPECIAL_SUMMON);
    effect::set_target_range(d, e1, 1, 0);
    effect::set_target(d, e1, Some(lua_fn(|d, a| {
        let c = a.c(1);
        let sumtype = a.int(3);
        card::is_code(d, c, &[ID]) && ((sumtype as u32) & SUMMON_TYPE_LINK) == SUMMON_TYPE_LINK
    })));
    effect::set_reset(d, e1, RESET_PHASE | PHASE_END, 1);
    duel::register_effect(d, e1, tp);
}
fn atkop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if !(card::is_relate_to_effect(d, c, e) && card::is_faceup(d, c)) {
        return;
    }
    let mut atk: i64 = 0;
    let v1 = duel::get_matching_group(d, Some(&|d, c| card::is_faceup(d, c)), tp, 0, LOCATION_MZONE, NO_EX);
    for tc in group::iter(d, &v1) {
        atk = atk + (card::get_base_attack(d, tc).max(0) as i64);
    }
    atk = atk.div_euclid(2);
    if atk > 0 {
        // Gains ATK until the end of the Battle Phase
        let e1 = effect::create_effect(d, c);
        effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
        effect::set_code(d, e1, EFFECT_UPDATE_ATTACK);
        effect::set_value(d, e1, atk);
        effect::set_reset(d, e1, ((RESET_EVENT | RESETS_STANDARD_DISABLE) | RESET_PHASE) | PHASE_BATTLE, 1);
        card::register_effect(d, c, e1, false);
    }
    // Also it can attack all monsters your opponent controls once each this turn
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_type(d, e2, EFFECT_TYPE_SINGLE);
    effect::set_property(d, e2, EFFECT_FLAG_CLIENT_HINT, 0);
    effect::set_code(d, e2, EFFECT_ATTACK_ALL);
    effect::set_value(d, e2, 1);
    effect::set_reset(d, e2, ((RESET_EVENT | RESETS_STANDARD) | RESET_PHASE) | PHASE_END, 1);
    card::register_effect(d, c, e2, false);
}
fn actcon(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    duel::is_battle_phase(d, None) && { let v1 = effect::get_handler_player(d, e); let v2 = effect::get_handler(d, e); duel::is_existing_matching_card(d, Some(&aux::faceup_filter(|d, c| card::is_set_card(d, c, &[SET_BUILD_RIDER as u16]))), v1, LOCATION_MZONE, 0, 1, v2.into()) }
}
