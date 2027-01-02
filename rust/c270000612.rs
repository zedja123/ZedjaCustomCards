//! Zerg Metamorphosis
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000612;
const SET_ZERG: u32 = 0xe06;
const TOKEN_LARVA: u32 = 270000699;
const CARD_DRONE: u32 = 270000600;
const CARD_QUEEN: u32 = 270000601;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[CARD_DRONE, CARD_QUEEN, TOKEN_LARVA], listed_series: &[SET_ZERG], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // Add 1 "Zerg Drone" or 1 "Zerg Queen" from your Deck to your hand
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, ((CATEGORY_TOHAND + CATEGORY_SEARCH) + CATEGORY_SPECIAL_SUMMON) + CATEGORY_TOKEN);
    effect::set_type(d, e1, EFFECT_TYPE_ACTIVATE);
    effect::set_code(d, e1, EVENT_FREE_CHAIN);
    effect::set_count_limit(d, e1, 1, ID, 0, EFFECT_COUNT_CODE_OATH as u8);
    effect::set_target(d, e1, Some(cost_target(target)));
    effect::set_operation(d, e1, Some(operation(activate)));
    card::register_effect(d, c, e1, false);
}
fn thfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_code(d, c, &[CARD_DRONE, CARD_QUEEN]) && card::is_able_to_hand(d, c, None)
}
fn structfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_ZERG as u16]) && card::is_continuous_trap(d, c)
}
fn target(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&thfilter), tp, LOCATION_DECK, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_TOHAND, None, 1, tp, LOCATION_DECK as i32);
    duel::set_possible_operation_info(d, 0, CATEGORY_TOKEN, None, 1, tp, 0);
    duel::set_possible_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, 0);
    true
}
fn activate(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_ATOHAND as u64);
    let g = duel::select_matching_card(d, tp, Some(&thfilter), tp, LOCATION_DECK, 0, 1, 1, false, NO_EX).nil();
    if !g.is_empty() && duel::send_to_hand(d, &g, None, REASON_EFFECT, None) > 0 && { let v1 = group::get_first(d, &g).nil(); card::is_location(d, v1, LOCATION_HAND) } {
        duel::confirm_cards(d, 1 - tp, &g);
        duel::shuffle_hand(d, tp);
        if duel::is_existing_matching_card(d, Some(&structfilter), tp, LOCATION_ONFIELD, 0, 1, NO_EX) {
            if maxlarva(d, tp) > 0 && canlarva(d, tp) && duel::select_yes_no(d, tp, aux::stringid(ID, 1)) {
                duel::break_effect(d);
                spawn(d, e, tp, 1);
            }
            // Apply the Extra Deck restriction only when the Continuous Trap condition is met.
            lock(d, e, tp);
        }
    }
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
    for i in 1..=ct {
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
            effect::set_description(d, e2, aux::stringid(ID, 2));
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
    effect::set_description(d, e1, aux::stringid(ID, 3));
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
