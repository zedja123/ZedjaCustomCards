//! The Ashens Cinder
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000202;
const TOKEN_CINDER: u32 = 270000299;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[ID, TOKEN_CINDER], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // When this card is activated: You can Special Summon 1 "Cinder Token" (Zombie/LIGHT/Level 5/ATK 2000/DEF 2000)
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_SPECIAL_SUMMON + CATEGORY_TOKEN);
    effect::set_type(d, e1, EFFECT_TYPE_ACTIVATE);
    effect::set_code(d, e1, EVENT_FREE_CHAIN);
    effect::set_target(d, e1, Some(cost_target(acttg)));
    effect::set_operation(d, e1, Some(operation(actop)));
    card::register_effect(d, c, e1, false);
    // During the Main Phase: You can target 1 monster card in a Spell & Trap Zone, or 1 Zombie monster in either GY; Special Summon it to your field
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e2, EFFECT_TYPE_QUICK_O);
    effect::set_property(d, e2, EFFECT_FLAG_CARD_TARGET, 0);
    effect::set_code(d, e2, EVENT_FREE_CHAIN);
    effect::set_range(d, e2, LOCATION_FZONE);
    effect::set_hint_timing(d, e2, 0, Some(TIMING_MAIN_END));
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_condition(d, e2, Some(condition(|d, _a| duel::is_main_phase(d, None))));
    effect::set_target(d, e2, Some(cost_target(sptg)));
    effect::set_operation(d, e2, Some(operation(spop)));
    card::register_effect(d, c, e2, false);
    // You can banish this card from your GY; activate 1 "The Ashens Cinder" directly from your Deck
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 2));
    effect::set_type(d, e3, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e3, LOCATION_GRAVE);
    effect::set_count_limit(d, e3, 1, ID, 2, 0);
    effect::set_cost(d, e3, Some(cost::self_banish()));
    effect::set_target(d, e3, Some(cost_target(acttg2)));
    effect::set_operation(d, e3, Some(operation(actop2)));
    card::register_effect(d, c, e3, false);
}
fn tokencheck(d: &mut Duel, tp: u8) -> bool {
    duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && duel::is_player_can_special_summon_monster(d, tp, TOKEN_CINDER, duel::MonsterData { setcodes: Some(vec![0]), type_: Some(TYPES_TOKEN), attack: Some(2000), defense: Some(2000), level: Some(5), race: Some(RACE_ZOMBIE), attribute: Some(ATTRIBUTE_LIGHT) }, None, None, 0)
}
fn acttg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return true;
    }
    if duel::get_flag_effect(d, tp, ID) == 0 && tokencheck(d, tp) {
        duel::set_possible_operation_info(d, 0, CATEGORY_TOKEN, None, 1, tp, 0);
        duel::set_possible_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, 0);
    }
    true
}
fn actop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let v1 = effect::get_handler(d, e).nil();
    if !card::is_relate_to_effect(d, v1, e) || duel::get_flag_effect(d, tp, ID) > 0 {
        return;
    }
    if tokencheck(d, tp) && duel::select_yes_no(d, tp, aux::stringid(ID, 3)) {
        duel::register_flag_effect(d, tp, ID, RESET_PHASE | PHASE_END, 0, 1, 0);
        let token = duel::create_token(d, tp, TOKEN_CINDER);
        duel::special_summon(d, token.nil(), 0, tp, tp, false, false, POS_FACEUP as u8, None);
    }
}
fn spfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8) -> bool {
    if !card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None) {
        return false;
    }
    if card::is_location(d, c, LOCATION_GRAVE) {
        return card::is_race(d, c, RACE_ZOMBIE);
    }
    card::is_faceup(d, c) && card::is_original_type(d, c, TYPE_MONSTER)
}
fn sptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if let Some(chkc) = a.chkc() {
        return card::is_location(d, chkc, LOCATION_SZONE | LOCATION_GRAVE) && spfilter(d, chkc, e, tp);
    }
    if a.chk == Some(0) {
        return duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && duel::is_existing_target(d, Some(&|d, c| spfilter(d, c, e, tp)), tp, LOCATION_SZONE | LOCATION_GRAVE, LOCATION_SZONE | LOCATION_GRAVE, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let g = duel::select_target(d, tp, Some(&|d, c| spfilter(d, c, e, tp)), tp, LOCATION_SZONE | LOCATION_GRAVE, LOCATION_SZONE | LOCATION_GRAVE, 1, 1, false, NO_EX);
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
fn actfilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    card::is_code(d, c, &[ID]) && { let v1 = card::get_activate_effect(d, c).first().copied().nil(); effect::is_activatable(d, v1, tp, true, true) }
}
fn acttg2(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&|d, c| actfilter(d, c, tp)), tp, LOCATION_DECK, 0, 1, NO_EX);
    }
    if !duel::check_phase_activity(d) {
        duel::register_flag_effect(d, tp, CARD_MAGICAL_MIDBREAKER, RESET_CHAIN, 0, 1, 0);
    }
    true
}
fn actop2(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TOFIELD as u64);
    let v1 = duel::select_matching_card(d, tp, Some(&|d, c| actfilter(d, c, tp)), tp, LOCATION_DECK, 0, 1, 1, false, NO_EX).nil();
    let tc = group::get_first(d, &v1);
    if tc.is_some() {
        duel::activate_field_spell(d, tc, a, None);
    }
}
