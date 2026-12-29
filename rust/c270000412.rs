//! Build Rider - Rabbit Tank
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000412;
const SET_BUILD_RIDER: u32 = 0x1e04;
const SET_BUILD_DRIVER: u32 = 0x2e04;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_BUILD_RIDER, SET_BUILD_DRIVER], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    card::set_unique_on_field(d, c, 1, 0, card::UniqueCode::Code(ID), None);
    // Link Summon procedure: 1+ "Build Rider" monsters
    link::add_procedure(d, c, Some(mat_filter(|d, c, sc, st, tp| card::is_set_card_ctx(d, c, &[SET_BUILD_RIDER as u16], sc, st, Some(tp)))), 1, None, None, None, None);
    // This card is also WATER-Attribute
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
    effect::set_property(d, e1, EFFECT_FLAG_SINGLE_RANGE, 0);
    effect::set_code(d, e1, EFFECT_ADD_ATTRIBUTE);
    effect::set_range(d, e1, LOCATION_MZONE);
    effect::set_value(d, e1, ATTRIBUTE_WATER as i64);
    card::register_effect(d, c, e1, false);
    // If this card is Special Summoned: You can add 1 "Build Driver" or "Build Rider" card from your Deck to your hand
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 0));
    effect::set_category(d, e2, CATEGORY_TOHAND + CATEGORY_SEARCH);
    effect::set_type(d, e2, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e2, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e2, EVENT_SPSUMMON_SUCCESS);
    effect::set_count_limit(d, e2, 1, ID, 0, 0);
    effect::set_target(d, e2, Some(cost_target(thtg)));
    effect::set_operation(d, e2, Some(operation(thop)));
    card::register_effect(d, c, e2, false);
    // Once per turn (Quick Effect): You can target 1 face-up card your opponent controls; negate its effects until the end of this turn, and if you do, if it is a monster, you can have this card gain ATK equal to half that monster's ATK until the end of this turn
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 1));
    effect::set_category(d, e3, CATEGORY_DISABLE + CATEGORY_ATKCHANGE);
    effect::set_type(d, e3, EFFECT_TYPE_QUICK_O);
    effect::set_property(d, e3, EFFECT_FLAG_CARD_TARGET, 0);
    effect::set_code(d, e3, EVENT_FREE_CHAIN);
    effect::set_range(d, e3, LOCATION_MZONE);
    effect::set_hint_timing(d, e3, 0, Some(TIMINGS_CHECK_MONSTER_E));
    effect::set_count_limit(d, e3, 1, 0, 0, 0);
    effect::set_target(d, e3, Some(cost_target(distg)));
    effect::set_operation(d, e3, Some(operation(disop)));
    card::register_effect(d, c, e3, false);
}
fn thfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_BUILD_RIDER as u16, SET_BUILD_DRIVER as u16]) && card::is_able_to_hand(d, c, None)
}
fn thtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&thfilter), tp, LOCATION_DECK, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_TOHAND, None, 1, tp, LOCATION_DECK as i32);
    true
}
fn thop(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_ATOHAND as u64);
    let g = duel::select_matching_card(d, tp, Some(&thfilter), tp, LOCATION_DECK, 0, 1, 1, false, NO_EX).nil();
    if !g.is_empty() {
        duel::send_to_hand(d, &g, None, REASON_EFFECT, None);
        duel::confirm_cards(d, 1 - tp, &g);
    }
}
fn distg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if let Some(chkc) = a.chkc() {
        return card::is_controler(d, chkc, 1 - tp) && card::is_on_field(d, chkc) && card::is_negatable(d, chkc);
    }
    if a.chk == Some(0) {
        return duel::is_existing_target(d, Some(&|d, c| card::is_negatable(d, c)), tp, 0, LOCATION_ONFIELD, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_NEGATE as u64);
    let g = duel::select_target(d, tp, Some(&|d, c| card::is_negatable(d, c)), tp, 0, LOCATION_ONFIELD, 1, 1, false, NO_EX);
    duel::set_operation_info(d, 0, CATEGORY_DISABLE, g.clone(), 1, 0, 0);
    true
}
fn disop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    let tc = duel::first_target(d);
    if !(card::is_relate_to_effect(d, tc.nil(), e) && card::is_faceup(d, tc.nil()) && card::is_can_be_disabled_by_effect(d, tc.nil(), e, true)) {
        return;
    }
    // Negate its effects until the end of this turn
    card::negate_effects(d, tc.nil(), c, Some(RESET_PHASE | PHASE_END), true, None);
    duel::adjust_instantly(d, tc);
    let atk = (card::get_attack(d, tc.nil()) as i64).div_euclid(2);
    if card::is_monster(d, tc.nil()) && atk > 0 && card::is_relate_to_effect(d, c, e) && card::is_faceup(d, c) && duel::select_yes_no(d, tp, aux::stringid(ID, 2)) {
        // This card gains ATK equal to half that monster's ATK until the end of this turn
        let e1 = effect::create_effect(d, c);
        effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
        effect::set_code(d, e1, EFFECT_UPDATE_ATTACK);
        effect::set_value(d, e1, atk);
        effect::set_reset(d, e1, ((RESET_EVENT | RESETS_STANDARD_DISABLE) | RESET_PHASE) | PHASE_END, 1);
        card::register_effect(d, c, e1, false);
    }
}
