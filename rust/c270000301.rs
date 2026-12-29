//! Lavoisier Proust
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000301;
const SET_LAVOISIER: u32 = 0xe03;
const CARD_LAVOISIER_SPHERE_FIELD: u32 = 270000308;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[ID, CARD_LAVOISIER_SPHERE_FIELD], listed_series: &[SET_LAVOISIER], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // Pendulum Summon procedure
    pendulum::add_procedure(d, c, None, None);
    // If you control no monsters in your Main Monster Zones: You can Special Summon this card from your Pendulum Zone
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e1, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e1, LOCATION_PZONE);
    effect::set_count_limit(d, e1, 1, ID, 0, 0);
    effect::set_condition(d, e1, Some(condition(|d, a| {
        let tp = a.tp;
        !duel::is_existing_matching_card(d, None, tp, LOCATION_MMZONE, 0, 1, NO_EX)
    })));
    effect::set_cost(d, e1, Some(cost_target(lockcost)));
    effect::set_target(d, e1, Some(cost_target(sptg)));
    effect::set_operation(d, e1, Some(operation(spop)));
    card::register_effect(d, c, e1, false);
    // If a "Lavoisier" Link Monster(s) is Special Summoned to your field: You can Special Summon this card from your Pendulum Zone to your zone that Link Monster points to
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e2, EFFECT_TYPE_FIELD + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e2, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e2, EVENT_SPSUMMON_SUCCESS);
    effect::set_range(d, e2, LOCATION_PZONE);
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_condition(d, e2, Some(condition(linkspcon)));
    effect::set_cost(d, e2, Some(cost_target(lockcost)));
    effect::set_target(d, e2, Some(cost_target(linksptg)));
    effect::set_operation(d, e2, Some(operation(linkspop)));
    card::register_effect(d, c, e2, false);
    // If this card is Summoned: You can add 1 "Lavoisier" monster from your Deck to your hand, except "Lavoisier Proust"
    let e3a = effect::create_effect(d, c);
    effect::set_description(d, e3a, aux::stringid(ID, 2));
    effect::set_category(d, e3a, CATEGORY_TOHAND + CATEGORY_SEARCH);
    effect::set_type(d, e3a, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e3a, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e3a, EVENT_SUMMON_SUCCESS);
    effect::set_count_limit(d, e3a, 1, ID, 2, 0);
    effect::set_target(d, e3a, Some(cost_target(thtg)));
    effect::set_operation(d, e3a, Some(operation(thop)));
    card::register_effect(d, c, e3a, false);
    let e3b = effect::clone(d, e3a);
    effect::set_code(d, e3b, EVENT_FLIP_SUMMON_SUCCESS);
    card::register_effect(d, c, e3b, false);
    let e3c = effect::clone(d, e3a);
    effect::set_code(d, e3c, EVENT_SPSUMMON_SUCCESS);
    card::register_effect(d, c, e3c, false);
    // If a "Lavoisier" Link Monster(s) is Summoned to your field while this card is face-up in your Extra Deck: You can place this card in your Pendulum Zone
    let e4 = effect::create_effect(d, c);
    effect::set_description(d, e4, aux::stringid(ID, 3));
    effect::set_type(d, e4, EFFECT_TYPE_FIELD + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e4, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e4, EVENT_SPSUMMON_SUCCESS);
    effect::set_range(d, e4, LOCATION_EXTRA);
    effect::set_count_limit(d, e4, 1, ID, 3, 0);
    effect::set_condition(d, e4, Some(condition(pzcon)));
    effect::set_target(d, e4, Some(cost_target(pztg)));
    effect::set_operation(d, e4, Some(operation(pzop)));
    card::register_effect(d, c, e4, false);
    // While a Link Monster points to this card, that Link Monster gains this effect: You can add 1 "Lavoisier Sphere Field" from your Deck to your hand
    let e5 = effect::create_effect(d, c);
    effect::set_description(d, e5, aux::stringid(ID, 4));
    effect::set_category(d, e5, CATEGORY_TOHAND + CATEGORY_SEARCH);
    effect::set_type(d, e5, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e5, LOCATION_MZONE);
    effect::set_count_limit(d, e5, 1, ID, 4, 0);
    effect::set_target(d, e5, Some(cost_target(fthtg)));
    effect::set_operation(d, e5, Some(operation(fthop)));
    let e5a = effect::create_effect(d, c);
    effect::set_type(d, e5a, EFFECT_TYPE_FIELD + EFFECT_TYPE_GRANT);
    effect::set_range(d, e5a, LOCATION_MZONE);
    effect::set_target_range(d, e5a, LOCATION_MZONE, LOCATION_MZONE);
    effect::set_target(d, e5a, Some(effect_card_fn(granttg)));
    effect::set_label_object(d, e5a, Value::Effect(e5));
    card::register_effect(d, c, e5a, false);
    // Track Special Summons from the Extra Deck of non-"Lavoisier" monsters
    duel::add_custom_activity_counter(d, ID, ACTIVITY_SPSUMMON, lua_fn(|d, a| {
        let c = a.c(0);
        !card::is_summon_location(d, c, LOCATION_EXTRA) || card::is_set_card(d, c, &[SET_LAVOISIER as u16])
    }));
}
fn lockcost(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::get_custom_activity_count(d, ID, tp, ACTIVITY_SPSUMMON) == 0;
    }
    // You cannot Special Summon from the Extra Deck the turn you activate either of these effects, except "Lavoisier" monsters
    let v1 = effect::get_handler(d, e);
    let e1 = effect::create_effect(d, v1.nil());
    effect::set_description(d, e1, aux::stringid(ID, 5));
    effect::set_type(d, e1, EFFECT_TYPE_FIELD);
    effect::set_property(d, e1, (EFFECT_FLAG_PLAYER_TARGET + EFFECT_FLAG_OATH) + EFFECT_FLAG_CLIENT_HINT, 0);
    effect::set_code(d, e1, EFFECT_CANNOT_SPECIAL_SUMMON);
    effect::set_target_range(d, e1, 1, 0);
    effect::set_target(d, e1, Some(effect_card_fn(|d, _e, c| card::is_location(d, c, LOCATION_EXTRA) && !card::is_set_card(d, c, &[SET_LAVOISIER as u16]))));
    effect::set_reset(d, e1, RESET_PHASE | PHASE_END, 1);
    duel::register_effect(d, e1, tp);
    // "Clock Lizard" check
    let v2 = effect::get_handler(d, e);
    aux::add_temp_lizard_check(d, v2.nil(), tp, Some(effect_card_fn(|d, _e, c| !card::is_original_set_card(d, c, &[SET_LAVOISIER as u16]))), None, None, None, None);
    true
}
fn sptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None);
    }
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, Some(c.into()), 1, 0, 0);
    true
}
fn spop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if card::is_relate_to_effect(d, c, e) {
        duel::special_summon(d, c, 0, tp, tp, false, false, POS_FACEUP as u8, None);
    }
}
fn linkfilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    card::is_faceup(d, c) && card::is_link_monster(d, c) && card::is_set_card(d, c, &[SET_LAVOISIER as u16]) && card::is_controler(d, c, tp)
}
fn linkspcon(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    let eg = a.eg.clone();
    group::is_exists(d, eg.as_ref().nil(), &|d, c| linkfilter(d, c, tp), 1, NO_EX)
}
fn linkzone(d: &mut Duel, eg: &CardSet, tp: u8) -> i64 {
    let mut zone: i64 = 0;
    let v1 = group::filter(d, eg, &|d, c| linkfilter(d, c, tp), NO_EX);
    for tc in group::iter(d, &v1) {
        zone = ((zone as u32) | card::get_linked_zone(d, tc, Some(tp))) as i64;
    }
    ((zone as u32) & ZONES_MMZ) as i64
}
fn linksptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let eg = a.eg.clone();
    let c = effect::get_handler(d, e).nil();
    let zone = linkzone(d, &eg.clone().nil(), tp);
    if a.chk == Some(0) {
        return zone != 0 && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, Some(POS_FACEUP as u8), Some(tp), Some(zone as u32));
    }
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, Some(c.into()), 1, 0, 0);
    true
}
fn linkspop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let eg = a.eg.clone();
    let c = effect::get_handler(d, e).nil();
    let zone = linkzone(d, &eg.clone().nil(), tp);
    if card::is_relate_to_effect(d, c, e) && zone != 0 {
        duel::special_summon(d, c, 0, tp, tp, false, false, POS_FACEUP as u8, Some(zone as u32));
    }
}
fn thfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_LAVOISIER as u16]) && card::is_monster(d, c) && !card::is_code(d, c, &[ID]) && card::is_able_to_hand(d, c, None)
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
fn pzcon(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let eg = a.eg.clone();
    let v1 = effect::get_handler(d, e).nil();
    card::is_faceup(d, v1) && group::is_exists(d, eg.as_ref().nil(), &|d, c| linkfilter(d, c, tp), 1, NO_EX)
}
fn pztg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::check_pendulum_zones(d, tp) && { let v1 = effect::get_handler(d, e).nil(); !card::is_forbidden(d, v1) };
    }
    true
}
fn pzop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if card::is_relate_to_effect(d, c, e) && duel::check_pendulum_zones(d, tp) {
        duel::move_to_field(d, c, tp, tp, LOCATION_PZONE as u16, POS_FACEUP as u8, true, None);
    }
}
fn granttg(d: &mut Duel, e: EffectId, c: CardId) -> bool {
    card::is_link_monster(d, c) && { let v1 = card::get_linked_group(d, c); let v2 = effect::get_handler(d, e); group::is_contains(&v1, v2.nil()) }
}
fn fthfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_code(d, c, &[CARD_LAVOISIER_SPHERE_FIELD]) && card::is_able_to_hand(d, c, None)
}
fn fthtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&fthfilter), tp, LOCATION_DECK, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_TOHAND, None, 1, tp, LOCATION_DECK as i32);
    true
}
fn fthop(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_ATOHAND as u64);
    let g = duel::select_matching_card(d, tp, Some(&fthfilter), tp, LOCATION_DECK, 0, 1, 1, false, NO_EX).nil();
    if !g.is_empty() {
        duel::send_to_hand(d, &g, None, REASON_EFFECT, None);
        duel::confirm_cards(d, 1 - tp, &g);
    }
}
