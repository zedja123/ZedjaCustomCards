//! Fire King Sanctfire Kuranix
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 271000004;

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // If your monster(s) that was originally FIRE is destroyed by battle or card effect: You can Special Summon this card from your GY (if it was there when the monster was destroyed) or hand (even if not), and if you do, it gains ATK equal to the combined ATK those destroyed monsters had, until the end of this turn
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_SPECIAL_SUMMON + CATEGORY_ATKCHANGE);
    effect::set_type(d, e1, EFFECT_TYPE_FIELD + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e1, EFFECT_FLAG_DAMAGE_STEP + EFFECT_FLAG_DELAY, EFFECT_FLAG2_CHECK_SIMULTANEOUS);
    effect::set_code(d, e1, EVENT_DESTROYED);
    effect::set_range(d, e1, LOCATION_HAND | LOCATION_GRAVE);
    effect::set_count_limit(d, e1, 1, ID, 0, 0);
    effect::set_condition(d, e1, Some(condition(spcon)));
    effect::set_target(d, e1, Some(cost_target(sptg)));
    effect::set_operation(d, e1, Some(operation(spop)));
    card::register_effect(d, c, e1, false);
    // You cannot Special Summon monsters, except FIRE monsters
    let e2 = effect::create_effect(d, c);
    effect::set_type(d, e2, EFFECT_TYPE_FIELD);
    effect::set_property(d, e2, EFFECT_FLAG_PLAYER_TARGET, 0);
    effect::set_code(d, e2, EFFECT_CANNOT_SPECIAL_SUMMON);
    effect::set_range(d, e2, LOCATION_MZONE);
    effect::set_target_range(d, e2, 1, 0);
    effect::set_target(d, e2, Some(effect_card_fn(|d, _e, c| !card::is_attribute(d, c, ATTRIBUTE_FIRE))));
    card::register_effect(d, c, e2, false);
}
fn spconfilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    card::is_reason(d, c, REASON_BATTLE | REASON_EFFECT) && card::is_original_attribute(d, c, ATTRIBUTE_FIRE) && card::is_previous_controler(d, c, tp) && !card::is_previous_location(d, c, LOCATION_SZONE)
}
fn spcon(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    let eg = a.eg.clone();
    group::is_exists(d, eg.as_ref().nil(), &|d, c| spconfilter(d, c, tp), 1, NO_EX)
}
fn sptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let eg = a.eg.clone();
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None) && !(card::is_location(d, c, LOCATION_GRAVE) && group::is_contains(eg.as_ref().nil(), c));
    }
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, Some(c.into()), 1, tp, 0);
    true
}
fn spop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let eg = a.eg.clone();
    let c = effect::get_handler(d, e).nil();
    if !card::is_relate_to_effect(d, c, e) || duel::special_summon(d, c, 0, tp, tp, false, false, POS_FACEUP as u8, None) == 0 {
        return;
    }
    let mut atk: i64 = 0;
    let v1 = group::filter(d, eg.as_ref().nil(), &|d, c| spconfilter(d, c, tp), NO_EX);
    for tc in group::iter(d, &v1) {
        atk += if card::is_previous_location(d, tc, LOCATION_MZONE) { card::get_previous_attack_on_field(d, tc) as i64 } else { card::get_base_attack(d, tc) as i64 };
    }
    if atk > 0 {
        // It gains ATK equal to the combined ATK those destroyed monsters had, until the end of this turn
        let e1 = effect::create_effect(d, c);
        effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
        effect::set_code(d, e1, EFFECT_UPDATE_ATTACK);
        effect::set_value(d, e1, atk);
        effect::set_reset(d, e1, ((RESET_EVENT | RESETS_STANDARD_DISABLE) | RESET_PHASE) | PHASE_END, 1);
        card::register_effect(d, c, e1, false);
    }
}
