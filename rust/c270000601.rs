//! Zerg Queen
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000601;
const SET_ZERG: u32 = 0xe06;
const TOKEN_LARVA: u32 = 270000699;
const CARD_DRONE: u32 = 270000600;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[TOKEN_LARVA, CARD_DRONE], listed_series: &[SET_ZERG], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // Special Summon this card from your hand
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e1, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e1, LOCATION_HAND);
    effect::set_count_limit(d, e1, 1, ID, 0, 0);
    effect::set_condition(d, e1, Some(condition(|d, a| {
        let tp = a.tp;
        duel::is_existing_matching_card(d, Some(&aux::faceup_filter(|d, c| card::is_set_card(d, c, &[SET_ZERG as u16]))), tp, LOCATION_ONFIELD, 0, 1, NO_EX)
    })));
    effect::set_target(d, e1, Some(cost_target(selfsptg)));
    effect::set_operation(d, e1, Some(operation(selfspop)));
    card::register_effect(d, c, e1, false);
    // Special Summon 1 "Larva Token"
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_SPECIAL_SUMMON + CATEGORY_TOKEN);
    effect::set_type(d, e2, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e2, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e2, EVENT_SUMMON_SUCCESS);
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_target(d, e2, Some(cost_target(tktg)));
    effect::set_operation(d, e2, Some(operation(tkop)));
    card::register_effect(d, c, e2, false);
    let e3 = effect::clone(d, e2);
    effect::set_code(d, e3, EVENT_SPSUMMON_SUCCESS);
    card::register_effect(d, c, e3, false);
    // Special Summon 1 "Zerg Drone" from your Deck
    let e4 = effect::create_effect(d, c);
    effect::set_description(d, e4, aux::stringid(ID, 2));
    effect::set_category(d, e4, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e4, EFFECT_TYPE_QUICK_O);
    effect::set_code(d, e4, EVENT_FREE_CHAIN);
    effect::set_range(d, e4, LOCATION_MZONE);
    effect::set_count_limit(d, e4, 1, ID, 2, 0);
    effect::set_hint_timing(d, e4, 0, Some(TIMING_MAIN_END | TIMINGS_CHECK_MONSTER));
    effect::set_condition(d, e4, Some(condition(|d, _a| duel::is_main_phase(d, None))));
    effect::set_cost(d, e4, Some(cost_target(dronecost)));
    effect::set_target(d, e4, Some(cost_target(dronetg)));
    effect::set_operation(d, e4, Some(operation(droneop)));
    card::register_effect(d, c, e4, false);
    // Fusion Summon 1 Fusion Monster from your Extra Deck that mentions a "Zerg" Continuous Spell you control, using monsters you control as material
    let fusion_params = fusion::SummonEff { fusfilter: Some(std::sync::Arc::new(fusfilter)), matfilter: Some(fusion::on_field_mat()), ..Default::default() };
    let e5 = effect::create_effect(d, c);
    effect::set_description(d, e5, aux::stringid(ID, 5));
    effect::set_category(d, e5, CATEGORY_SPECIAL_SUMMON + CATEGORY_FUSION_SUMMON);
    effect::set_type(d, e5, EFFECT_TYPE_QUICK_O);
    effect::set_code(d, e5, EVENT_FREE_CHAIN);
    effect::set_range(d, e5, LOCATION_MZONE);
    effect::set_count_limit(d, e5, 1, ID, 3, 0);
    effect::set_hint_timing(d, e5, 0, Some(TIMING_MAIN_END | TIMINGS_CHECK_MONSTER));
    effect::set_condition(d, e5, Some(condition(|d, a| {
        let tp = a.tp;
        duel::is_main_phase(d, Some(1 - tp))
    })));
    let tg = fusion::summon_eff_tg(d, fusion_params.clone());
    effect::set_target(d, e5, Some(tg));
    let op = fusion::summon_eff_op(d, fusion_params);
    effect::set_operation(d, e5, Some(op));
    card::register_effect(d, c, e5, false);
}
fn selfsptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None);
    }
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, Some(c.into()), 1, tp, 0);
    true
}
fn selfspop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if card::is_relate_to_effect(d, c, e) {
        duel::special_summon(d, c, 0, tp, tp, false, false, POS_FACEUP as u8, None);
    }
}
fn tktg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return maxlarva(d, tp) > 0 && canlarva(d, tp);
    }
    duel::set_operation_info(d, 0, CATEGORY_TOKEN, None, 1, tp, 0);
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, 0);
    true
}
fn tkop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    if maxlarva(d, tp) > 0 && canlarva(d, tp) {
        spawn(d, e, tp, 1);
    }
    lock(d, e, tp);
}
fn dronecost(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::check_release_group_cost(d, tp, Some(&|d, c| card::is_code(d, c, &[TOKEN_LARVA])), 1, 1, false, Some(&|d: &mut Duel, sg: &CardSet, tp: u8, exg: &CardSet| aux::release_check_mmz(d, sg, tp, exg)), NO_EX);
    }
    let g = duel::select_release_group_cost(d, tp, Some(&|d, c| card::is_code(d, c, &[TOKEN_LARVA])), 1, 1, false, Some(&|d: &mut Duel, sg: &CardSet, tp: u8, exg: &CardSet| aux::release_check_mmz(d, sg, tp, exg)), NO_EX);
    duel::release(d, g, REASON_COST, None);
    true
}
fn dronefilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8) -> bool {
    card::is_code(d, c, &[CARD_DRONE]) && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None)
}
fn dronetg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&|d, c| dronefilter(d, c, e, tp)), tp, LOCATION_DECK, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, LOCATION_DECK as i32);
    true
}
fn droneop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    if duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 <= 0 {
        return;
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let g = duel::select_matching_card(d, tp, Some(&|d, c| dronefilter(d, c, e, tp)), tp, LOCATION_DECK, 0, 1, 1, false, NO_EX).nil();
    if !g.is_empty() {
        duel::special_summon(d, &g, 0, tp, tp, false, false, POS_FACEUP as u8, None);
    }
}
fn structfilter(d: &mut Duel, c: CardId, fc: CardId) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_ZERG as u16]) && card::is_continuous_spell(d, c) && { let v1 = card::get_code(d, c)[0]; card::lists_code(d, fc, &[v1]) }
}
fn fusfilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    duel::is_existing_matching_card(d, Some(&|d, x| structfilter(d, x, c)), tp, LOCATION_ONFIELD, 0, 1, NO_EX)
}
fn larvasum(d: &mut Duel, _e: EffectId, c: CardId) -> bool {
    !card::is_set_card(d, c, &[SET_ZERG as u16])
}
fn larvamat(d: &mut Duel, a: Args) -> bool {
    let c = a.card(1);
    let sumtype = a.int(2);
    if c.is_none() || card::is_set_card(d, c.nil(), &[SET_ZERG as u16]) {
        return false;
    }
    sumtype == (SUMMON_TYPE_FUSION as i64) || sumtype == (SUMMON_TYPE_SYNCHRO as i64) || sumtype == (SUMMON_TYPE_LINK as i64)
}
fn canlarva(d: &mut Duel, tp: u8) -> bool {
    duel::is_player_can_special_summon_monster(d, tp, TOKEN_LARVA, duel::MonsterData { setcodes: Some(vec![0]), type_: Some(TYPES_TOKEN), attack: Some(0), defense: Some(0), level: Some(1), race: Some(RACE_INSECT), attribute: Some(ATTRIBUTE_EARTH) }, None, None, 0)
}
fn maxlarva(d: &mut Duel, tp: u8) -> i64 {
    let mut ft = duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0;
    if ft > 1 && duel::is_player_affected_by_effect(d, tp, CARD_BLUEEYES_SPIRIT).is_some() {
        ft = 1;
    }
    ft as i64
}
fn spawn(d: &mut Duel, e: EffectId, tp: u8, ct: u32) {
    let c = effect::get_handler(d, e).nil();
    for _ in 1..=ct {
        let token = duel::create_token(d, tp, TOKEN_LARVA);
        if duel::special_summon_step(d, token.nil(), 0, tp, tp, false, false, POS_FACEUP as u8, None) {
            // Cannot be Tributed for a Tribute Summon, except for a "Zerg" monster
            let e1 = effect::create_effect(d, c);
            effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
            effect::set_property(d, e1, EFFECT_FLAG_CANNOT_DISABLE, 0);
            effect::set_code(d, e1, EFFECT_UNRELEASABLE_SUM);
            effect::set_value_fn(d, e1, effect_card_fn(larvasum));
            effect::set_reset(d, e1, RESET_EVENT | RESETS_STANDARD, 1);
            card::register_effect(d, token.nil(), e1, true);
            // Cannot be used as material for a Fusion, Synchro, or Link Summon, except for a "Zerg" monster
            let e2 = effect::create_effect(d, c);
            effect::set_description(d, e2, aux::stringid(ID, 3));
            effect::set_type(d, e2, EFFECT_TYPE_SINGLE);
            effect::set_property(d, e2, EFFECT_FLAG_CANNOT_DISABLE + EFFECT_FLAG_CLIENT_HINT, 0);
            effect::set_code(d, e2, EFFECT_CANNOT_BE_MATERIAL);
            effect::set_value_fn(d, e2, lua_fn(larvamat));
            effect::set_reset(d, e2, RESET_EVENT | RESETS_STANDARD, 1);
            card::register_effect(d, token.nil(), e2, true);
        }
    }
    duel::special_summon_complete(d);
}
fn lock(d: &mut Duel, e: EffectId, tp: u8) {
    // You cannot Special Summon from the Extra Deck for the rest of this turn, except "Zerg" monsters
    let v1 = effect::get_handler(d, e);
    let e1 = effect::create_effect(d, v1.nil());
    effect::set_description(d, e1, aux::stringid(ID, 4));
    effect::set_type(d, e1, EFFECT_TYPE_FIELD);
    effect::set_property(d, e1, EFFECT_FLAG_PLAYER_TARGET + EFFECT_FLAG_CLIENT_HINT, 0);
    effect::set_code(d, e1, EFFECT_CANNOT_SPECIAL_SUMMON);
    effect::set_target_range(d, e1, 1, 0);
    effect::set_target(d, e1, Some(effect_card_fn(|d, _e, c| card::is_location(d, c, LOCATION_EXTRA) && !card::is_set_card(d, c, &[SET_ZERG as u16]))));
    effect::set_reset(d, e1, RESET_PHASE | PHASE_END, 1);
    duel::register_effect(d, e1, tp);
    // "Clock Lizard" check
    let v2 = effect::get_handler(d, e);
    aux::add_temp_lizard_check(d, v2.nil(), tp, Some(effect_card_fn(|d, _e, c| !card::is_original_set_card(d, c, &[SET_ZERG as u16]))), None, None, None, None);
}
