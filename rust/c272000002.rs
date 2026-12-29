//! Gimmick Puppet Tyrant Heir
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 272000002;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_GIMMICK_PUPPET], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    card::set_unique_on_field(d, c, 1, 0, card::UniqueCode::Code(ID), None);
    // Xyz Summon procedure: 2 Level 12 monsters, or 1 Rank 8 "Gimmick Puppet" Xyz Monster you control
    xyz::add_procedure(d, c, None, Some(12), 2, Some(xyz::alter_filter(ovfilter)), Some(aux::stringid(ID, 0)), None, None, false, None);
    // Cannot be used as material for an Xyz Summon
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
    effect::set_property(d, e1, EFFECT_FLAG_CANNOT_DISABLE + EFFECT_FLAG_UNCOPYABLE, 0);
    effect::set_code(d, e1, EFFECT_CANNOT_BE_XYZ_MATERIAL);
    effect::set_value(d, e1, 1);
    card::register_effect(d, c, e1, false);
    // You take no battle damage from battles involving this card
    let e2 = effect::create_effect(d, c);
    effect::set_type(d, e2, EFFECT_TYPE_SINGLE);
    effect::set_code(d, e2, EFFECT_AVOID_BATTLE_DAMAGE);
    effect::set_value(d, e2, 1);
    card::register_effect(d, c, e2, false);
    // Before damage calculation, if this face-up Attack Position card is attacked by an opponent's monster: Inflict damage to your opponent equal to that monster's ATK
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 1));
    effect::set_category(d, e3, CATEGORY_DAMAGE);
    effect::set_type(d, e3, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_F);
    effect::set_code(d, e3, EVENT_BATTLE_CONFIRM);
    effect::set_condition(d, e3, Some(condition(damcon)));
    effect::set_target(d, e3, Some(cost_target(damtg)));
    effect::set_operation(d, e3, Some(operation(damop)));
    card::register_effect(d, c, e3, false);
    // Once per turn: You can detach all materials from this card (min. 1), then target 2 "Gimmick Puppet" monsters in your GY; Special Summon them, but negate their effects
    let e4 = effect::create_effect(d, c);
    effect::set_description(d, e4, aux::stringid(ID, 2));
    effect::set_category(d, e4, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e4, EFFECT_TYPE_IGNITION);
    effect::set_property(d, e4, EFFECT_FLAG_CARD_TARGET, 0);
    effect::set_range(d, e4, LOCATION_MZONE);
    effect::set_count_limit(d, e4, 1, 0, 0, 0);
    effect::set_cost(d, e4, Some(cost_target(spcost)));
    effect::set_target(d, e4, Some(cost_target(sptg)));
    effect::set_operation(d, e4, Some(operation(spop)));
    card::register_effect(d, c, e4, false);
}
fn ovfilter(d: &mut Duel, c: CardId, tp: u8, lc: CardId) -> bool {
    card::is_faceup(d, c) && card::is_rank(d, c, &[8]) && card::is_set_card_ctx(d, c, &[SET_GIMMICK_PUPPET as u16], Some(lc), SUMMON_TYPE_XYZ as u64, Some(tp)) && card::is_type_ctx(d, c, TYPE_XYZ, Some(lc), SUMMON_TYPE_XYZ as u64, Some(tp))
}
fn damcon(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    let a_ = duel::get_attacker(d);
    duel::get_attack_target(d) == Some(c) && card::is_attack_pos(d, c) && a_.is_some() && card::is_controler(d, a_.nil(), 1 - tp)
}
fn damtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return true;
    }
    let v1 = duel::get_attacker(d).nil();
    let v2 = card::get_attack(d, v1);
    duel::set_operation_info(d, 0, CATEGORY_DAMAGE, None, 0, 1 - tp, v2);
    true
}
fn damop(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    let a_ = duel::get_attacker(d);
    if a_.is_some() && card::is_relate_to_battle(d, a_.nil()) && card::is_faceup(d, a_.nil()) && card::get_attack(d, a_.nil()) > 0 {
        let v1 = card::get_attack(d, a_.nil());
        duel::damage(d, 1 - tp, v1 as i64, REASON_EFFECT, false, None);
    }
}
fn spcost(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    let ct = card::get_overlay_count(d, c);
    if a.chk == Some(0) {
        return ct > 0 && card::check_remove_overlay_card(d, c, tp, ct as u16, REASON_COST);
    }
    card::remove_overlay_card(d, c, tp, ct as u16, ct as u16, REASON_COST);
    true
}
fn spfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8) -> bool {
    card::is_set_card(d, c, &[SET_GIMMICK_PUPPET as u16]) && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None)
}
fn sptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if a.chkc().is_some() {
        return false;
    }
    if a.chk == Some(0) {
        return duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 1 && duel::is_player_affected_by_effect(d, tp, CARD_BLUEEYES_SPIRIT).is_none() && duel::is_existing_target(d, Some(&|d, c| spfilter(d, c, e, tp)), tp, LOCATION_GRAVE, 0, 2, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let g = duel::select_target(d, tp, Some(&|d, c| spfilter(d, c, e, tp)), tp, LOCATION_GRAVE, 0, 2, 2, false, NO_EX);
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, g.clone(), 2, 0, 0);
    true
}
fn spop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let v1 = duel::get_target_cards(d, e).nil();
    let g = group::filter(d, &v1, &|d, c| spfilter(d, c, e, tp), NO_EX);
    if g.is_empty() || (g.len() as i64) > (duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 as i64) || (g.len() > 1 && duel::is_player_affected_by_effect(d, tp, CARD_BLUEEYES_SPIRIT).is_some()) {
        return;
    }
    let c = effect::get_handler(d, e).nil();
    for tc in group::iter(d, &g) {
        if duel::special_summon_step(d, tc, 0, tp, tp, false, false, POS_FACEUP as u8, None) {
            // Negate its effects
            card::negate_effects(d, tc, c, None, false, None);
        }
    }
    duel::special_summon_complete(d);
}
