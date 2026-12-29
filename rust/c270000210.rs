//! The True Ashens - King
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000210;

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    card::set_unique_on_field(d, c, 1, 0, card::UniqueCode::Code(ID), None);
    // Link Summon procedure: 1+ Zombie monsters
    link::add_procedure(d, c, Some(mat_filter(|d, c, sc, st, tp| card::is_race_ctx(d, c, RACE_ZOMBIE, sc, st, Some(tp)))), 1, Some(4), None, None, None);
    // For this card's Link Summon, you can also use Zombie monster cards in your Spell & Trap Zone as material
    let e0a = effect::create_effect(d, c);
    effect::set_type(d, e0a, EFFECT_TYPE_FIELD);
    effect::set_property(d, e0a, (EFFECT_FLAG_PLAYER_TARGET | EFFECT_FLAG_CANNOT_DISABLE) | EFFECT_FLAG_SET_AVAILABLE, 0);
    effect::set_code(d, e0a, EFFECT_EXTRA_MATERIAL);
    effect::set_range(d, e0a, LOCATION_EXTRA);
    effect::set_target_range(d, e0a, 1, 0);
    effect::set_operation(d, e0a, Some(lua_fn(|_d, _a| true)));
    effect::set_value_fn(d, e0a, lua_fn(extraval));
    card::register_effect(d, c, e0a, false);
    let e0b = effect::create_effect(d, c);
    effect::set_type(d, e0b, EFFECT_TYPE_FIELD);
    effect::set_code(d, e0b, EFFECT_ADD_TYPE);
    effect::set_range(d, e0b, LOCATION_EXTRA);
    effect::set_target_range(d, e0b, LOCATION_SZONE, 0);
    effect::set_condition(d, e0b, Some(condition(|d, a| {
        let e = a.e;
        { let v1 = effect::get_handler_player(d, e); duel::get_flag_effect(d, v1, ID) > 0 }
    })));
    effect::set_target(d, e0b, Some(effect_card_fn(|d, _e, c| stmatfilter(d, c))));
    effect::set_value(d, e0b, TYPE_MONSTER as i64);
    card::register_effect(d, c, e0b, false);
    // Neither player can Special Summon monsters from the hand, except Zombie monsters
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_FIELD);
    effect::set_property(d, e1, EFFECT_FLAG_PLAYER_TARGET, 0);
    effect::set_code(d, e1, EFFECT_CANNOT_SPECIAL_SUMMON);
    effect::set_range(d, e1, LOCATION_MZONE);
    effect::set_target_range(d, e1, 1, 1);
    effect::set_target(d, e1, Some(effect_card_fn(|d, _e, c| card::is_location(d, c, LOCATION_HAND) && !card::is_race(d, c, RACE_ZOMBIE))));
    card::register_effect(d, c, e1, false);
    // If this card was Link Summoned, all monsters on the field and in the GYs become Zombie monsters
    let e2 = effect::create_effect(d, c);
    effect::set_type(d, e2, EFFECT_TYPE_FIELD);
    effect::set_code(d, e2, EFFECT_CHANGE_RACE);
    effect::set_range(d, e2, LOCATION_MZONE);
    effect::set_target_range(d, e2, LOCATION_MZONE | LOCATION_GRAVE, LOCATION_MZONE | LOCATION_GRAVE);
    effect::set_condition(d, e2, Some(condition(|d, a| {
        let e = a.e;
        { let v1 = effect::get_handler(d, e).nil(); card::is_link_summoned(d, v1) }
    })));
    effect::set_target(d, e2, Some(effect_card_fn(|d, _e, c| card::is_monster(d, c))));
    effect::set_value(d, e2, RACE_ZOMBIE as i64);
    card::register_effect(d, c, e2, false);
    // Once per turn (Quick Effect): You can target 1 monster in either GY; Special Summon it to your field
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 0));
    effect::set_category(d, e3, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e3, EFFECT_TYPE_QUICK_O);
    effect::set_property(d, e3, EFFECT_FLAG_CARD_TARGET, 0);
    effect::set_code(d, e3, EVENT_FREE_CHAIN);
    effect::set_range(d, e3, LOCATION_MZONE);
    effect::set_hint_timing(d, e3, 0, Some(TIMINGS_CHECK_MONSTER_E));
    effect::set_count_limit(d, e3, 1, 0, 0, 0);
    effect::set_target(d, e3, Some(cost_target(sptg)));
    effect::set_operation(d, e3, Some(operation(spop)));
    card::register_effect(d, c, e3, false);
}
fn stmatfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c) && card::get_sequence(d, c) < 5 && card::is_original_type(d, c, TYPE_MONSTER) && card::is_original_race(d, c, RACE_ZOMBIE)
}
fn extraval(d: &mut Duel, a: Args) -> Value {
    let chk = a.int(0);
    let e = a.e(2);
    if chk == 0 {
        let tp = a.p(3);
        let sc = a.card(4);
        if a.int(1) as u32 != SUMMON_TYPE_LINK || sc != effect::get_handler(d, e) {
            return Value::Group(CardSet::new());
        }
        duel::register_flag_effect(d, tp, ID, 0, 0, 1, 0);
        return Value::Group(duel::get_matching_group(d, Some(&stmatfilter), tp, LOCATION_SZONE, 0, NO_EX));
    } else if chk == 2 {
        let p = effect::get_handler_player(d, e);
        duel::reset_flag_effect(d, p, ID);
    }
    Value::Nil
}
fn spfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8) -> bool {
    card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None)
}
fn sptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if let Some(chkc) = a.chkc() {
        return card::is_location(d, chkc, LOCATION_GRAVE) && spfilter(d, chkc, e, tp);
    }
    if a.chk == Some(0) {
        return duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && duel::is_existing_target(d, Some(&|d, c| spfilter(d, c, e, tp)), tp, LOCATION_GRAVE, LOCATION_GRAVE, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let g = duel::select_target(d, tp, Some(&|d, c| spfilter(d, c, e, tp)), tp, LOCATION_GRAVE, LOCATION_GRAVE, 1, 1, false, NO_EX);
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, g.clone(), 1, 0, 0);
    true
}
fn spop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let tc = duel::first_target(d);
    if card::is_relate_to_effect(d, tc.nil(), e) {
        duel::special_summon(d, tc.nil(), 0, tp, tp, false, false, POS_FACEUP as u8, None);
    }
}
