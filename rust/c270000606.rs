//! Zerg Hatchery
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000606;
const SET_ZERG: u32 = 0xe06;
const TOKEN_LARVA: u32 = 270000699;
const COUNTER_EVOLUTION: u32 = 0xe06;
const CARD_DRONE: u32 = 270000600;
const CARD_QUEEN: u32 = 270000601;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[CARD_QUEEN, CARD_DRONE, TOKEN_LARVA], listed_series: &[SET_ZERG], counter_place_list: &[COUNTER_EVOLUTION], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_counter_permit(d, c, COUNTER_EVOLUTION as u16, None, None);
    card::set_counter_limit(d, c, COUNTER_EVOLUTION as u16, 3);
    // When this card is activated: You can add 1 "Zerg" Continuous Trap or "Zerg Queen" from your Deck to your hand
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_TOHAND + CATEGORY_SEARCH);
    effect::set_type(d, e1, EFFECT_TYPE_ACTIVATE);
    effect::set_code(d, e1, EVENT_FREE_CHAIN);
    effect::set_target(d, e1, Some(cost_target(acttg)));
    effect::set_operation(d, e1, Some(operation(actop)));
    card::register_effect(d, c, e1, false);
    // Each time a "Zerg" Fusion Monster(s) is Special Summoned to your field, place 1 Evolution Counter on this card
    let e2 = effect::create_effect(d, c);
    effect::set_type(d, e2, EFFECT_TYPE_FIELD + EFFECT_TYPE_CONTINUOUS);
    effect::set_code(d, e2, EVENT_SPSUMMON_SUCCESS);
    effect::set_range(d, e2, LOCATION_FZONE);
    effect::set_operation(d, e2, Some(operation(ctop)));
    card::register_effect(d, c, e2, false);
    // Special Summon up to 2 "Larva Tokens"
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 2));
    effect::set_category(d, e3, (CATEGORY_SPECIAL_SUMMON + CATEGORY_TOKEN) + CATEGORY_TODECK);
    effect::set_type(d, e3, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e3, LOCATION_FZONE);
    effect::set_count_limit(d, e3, 1, ID, 1, 0);
    effect::set_target(d, e3, Some(cost_target(tktg)));
    effect::set_operation(d, e3, Some(operation(tkop)));
    card::register_effect(d, c, e3, false);
    // Special Summon as many "Larva Tokens" as Evolution Counters removed
    let e4 = effect::create_effect(d, c);
    effect::set_description(d, e4, aux::stringid(ID, 3));
    effect::set_category(d, e4, CATEGORY_SPECIAL_SUMMON + CATEGORY_TOKEN);
    effect::set_type(d, e4, EFFECT_TYPE_FIELD + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e4, EFFECT_FLAG_DELAY + EFFECT_FLAG_DAMAGE_STEP, 0);
    effect::set_code(d, e4, EVENT_LEAVE_FIELD);
    effect::set_range(d, e4, LOCATION_FZONE);
    effect::set_count_limit(d, e4, 1, ID, 2, 0);
    effect::set_condition(d, e4, Some(condition(leavecon)));
    effect::set_cost(d, e4, Some(cost_target(leavecost)));
    effect::set_target(d, e4, Some(cost_target(leavetg)));
    effect::set_operation(d, e4, Some(operation(leaveop)));
    card::register_effect(d, c, e4, false);
}
fn thfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_able_to_hand(d, c, None) && (card::is_code(d, c, &[CARD_QUEEN]) || (card::is_set_card(d, c, &[SET_ZERG as u16]) && card::is_continuous_trap(d, c)))
}
fn acttg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return true;
    }
    duel::set_possible_operation_info(d, 0, CATEGORY_TOHAND, None, 1, tp, LOCATION_DECK as i32);
    true
}
fn actop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let v1 = effect::get_handler(d, e).nil();
    if !card::is_relate_to_effect(d, v1, e) || duel::has_flag_effect(d, tp, ID, None) {
        return;
    }
    let g = duel::get_matching_group(d, Some(&thfilter), tp, LOCATION_DECK, 0, NO_EX);
    if !g.is_empty() && duel::select_yes_no(d, tp, aux::stringid(ID, 1)) {
        duel::register_flag_effect(d, tp, ID, RESET_PHASE | PHASE_END, 0, 1, 0);
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_ATOHAND as u64);
        let sg = group::select(d, &g, tp, 1, 1, false, NO_EX).nil();
        duel::send_to_hand(d, &sg, None, REASON_EFFECT, None);
        duel::confirm_cards(d, 1 - tp, &sg);
    }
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
fn tktg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return maxlarva(d, tp) > 0 && canlarva(d, tp);
    }
    duel::set_operation_info(d, 0, CATEGORY_TOKEN, None, 1, tp, 0);
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, 0);
    duel::set_possible_operation_info(d, 0, CATEGORY_TODECK, None, 1, tp, LOCATION_GRAVE as i32);
    true
}
fn tdfilter(d: &mut Duel, c: CardId) -> bool {
    (card::is_code(d, c, &[CARD_DRONE]) || (card::is_set_card(d, c, &[SET_ZERG as u16]) && card::is_continuous_trap(d, c))) && card::is_able_to_deck(d, c)
}
fn tkop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let ft = maxlarva(d, tp).min(2);
    if ft > 0 && canlarva(d, tp) {
        let mut ct: i64 = 1;
        if ft > 1 {
            duel::hint(d, HINT_SELECTMSG as u8, tp, aux::stringid(ID, 5));
            ct = duel::announce_number_range(d, tp, Some(1), Some(ft as u32), &[]).nil().0 as i64;
        }
        spawn(d, e, tp, ct);
        let g = duel::get_matching_group(d, Some(&aux::necro_valley_filter(|d, c| tdfilter(d, c))), tp, LOCATION_GRAVE, 0, NO_EX);
        if !g.is_empty() && duel::select_yes_no(d, tp, aux::stringid(ID, 4)) {
            duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TODECK as u64);
            let sg = group::select(d, &g, tp, 1, 1, false, NO_EX).nil();
            duel::hint_selection(d, &sg, true);
            duel::break_effect(d);
            duel::send_to_deck(d, &sg, None, SEQ_DECKBOTTOM as i32, REASON_EFFECT, None);
        }
    }
    lock(d, e, tp);
}
fn leavefilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    card::is_previous_controler(d, c, tp) && card::is_previous_location(d, c, LOCATION_MZONE) && card::is_previous_position(d, c, POS_FACEUP) && card::is_previous_set_card(d, c, &[SET_ZERG as u16]) && card::is_previous_type_on_field(d, c, TYPE_FUSION)
}
fn leavecon(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    let eg = a.eg.clone();
    group::is_exists(d, eg.as_ref().nil(), &|d, c| leavefilter(d, c, tp), 1, NO_EX)
}
fn leavecost(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return card::is_can_remove_counter(d, c, tp, COUNTER_EVOLUTION as u16, 1, REASON_COST);
    }
    let max = ((((card::get_counter(d, c, COUNTER_EVOLUTION as u16) as i64)).min(maxlarva(d, tp)))).max(1);
    let mut ct: i64 = 1;
    if max > 1 {
        duel::hint(d, HINT_SELECTMSG as u8, tp, aux::stringid(ID, 6));
        ct = duel::announce_number_range(d, tp, Some(1), Some(max as u32), &[]).nil().0 as i64;
    }
    card::remove_counter(d, c, tp, COUNTER_EVOLUTION as u16, ct as u16, REASON_COST);
    effect::set_label(d, e, &[ct]);
    true
}
fn leavetg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if a.chk == Some(0) {
        return maxlarva(d, tp) > 0 && canlarva(d, tp);
    }
    let ct = effect::get_label(d, e);
    duel::set_target_param(d, ct as u32);
    duel::set_operation_info(d, 0, CATEGORY_TOKEN, None, ct as u8, tp, 0);
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, ct as u8, tp, 0);
    true
}
fn leaveop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let ct = duel::get_chain_info(d, 0, &[CHAININFO_TARGET_PARAM])[0].int() as u32;
    if maxlarva(d, tp) >= (ct as i64) && canlarva(d, tp) {
        spawn(d, e, tp, ct as i64);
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
fn spawn(d: &mut Duel, e: EffectId, tp: u8, ct: i64) {
    let c = effect::get_handler(d, e).nil();
    for i in 1..=ct as u32 {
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
            effect::set_description(d, e2, aux::stringid(ID, 7));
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
    effect::set_description(d, e1, aux::stringid(ID, 8));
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
