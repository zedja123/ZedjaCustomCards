//! Milacresy Destrollunism - Parsephin
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000502;
const SET_MILACRESY: u32 = 0xe05;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[ID], listed_series: &[SET_MILACRESY], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // You can send this card and 1 other card from your hand to the GY, then Special Summon this card from your GY
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_TOGRAVE + CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e1, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e1, LOCATION_HAND);
    effect::set_count_limit(d, e1, 1, ID, 0, 0);
    effect::set_target(d, e1, Some(cost_target(selfsptg)));
    effect::set_operation(d, e1, Some(operation(selfspop)));
    card::register_effect(d, c, e1, false);
    // If this card is Normal or Special Summoned: You can banish the top 4 cards of your Deck, then you can Special Summon 1 "Milacresy" monster from your GY or banishment, except "Milacresy Destrollunism - Parsephin"
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_REMOVE + CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e2, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e2, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e2, EVENT_SUMMON_SUCCESS);
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_target(d, e2, Some(cost_target(rmtg)));
    effect::set_operation(d, e2, Some(operation(rmop)));
    card::register_effect(d, c, e2, false);
    let e3 = effect::clone(d, e2);
    effect::set_code(d, e3, EVENT_SPSUMMON_SUCCESS);
    card::register_effect(d, c, e3, false);
    // When your opponent activates a card or effect (Quick Effect): You can banish this card from your GY; "Milacresy" monsters you control cannot be Tributed until the end of this Chain
    let e4 = effect::create_effect(d, c);
    effect::set_description(d, e4, aux::stringid(ID, 3));
    effect::set_type(d, e4, EFFECT_TYPE_QUICK_O);
    effect::set_code(d, e4, EVENT_CHAINING);
    effect::set_range(d, e4, LOCATION_GRAVE);
    effect::set_count_limit(d, e4, 1, ID, 2, 0);
    effect::set_condition(d, e4, Some(condition(|d, a| {
        let tp = a.tp;
        let rp = a.rp;
        rp == (1 - tp)
    })));
    effect::set_cost(d, e4, Some(cost::self_banish()));
    effect::set_operation(d, e4, Some(operation(relop)));
    card::register_effect(d, c, e4, false);
}
fn selfsptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return card::is_able_to_grave(d, c, None) && duel::is_existing_matching_card(d, Some(&|d, c| card::is_able_to_grave(d, c, None)), tp, LOCATION_HAND, 0, 1, c.into()) && duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None);
    }
    duel::set_operation_info(d, 0, CATEGORY_TOGRAVE, None, 2, tp, LOCATION_HAND as i32);
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, Some(c.into()), 1, tp, 0);
    true
}
fn selfspop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if !card::is_relate_to_effect(d, c, e) {
        return;
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TOGRAVE as u64);
    let mut g = duel::select_matching_card(d, tp, Some(&|d, c| card::is_able_to_grave(d, c, None)), tp, LOCATION_HAND, 0, 1, 1, false, c.into()).nil();
    if g.is_empty() {
        return;
    }
    group::add_card(&mut g, &CardSet::from_card(c));
    if duel::send_to_grave(d, &g, REASON_EFFECT, None, None) == 2 && card::is_location(d, c, LOCATION_GRAVE) && duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 {
        duel::break_effect(d);
        duel::special_summon(d, c, 0, tp, tp, false, false, POS_FACEUP as u8, None);
    }
}
fn rmtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        let v1 = duel::get_decktop_group(d, tp, 4);
        return group::filter_count(d, &v1, &|d, c| card::is_able_to_remove(d, c, None, None, None), NO_EX) == 4;
    }
    duel::set_operation_info(d, 0, CATEGORY_REMOVE, None, 4, tp, LOCATION_DECK as i32);
    duel::set_possible_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, (LOCATION_GRAVE | LOCATION_REMOVED) as i32);
    true
}
fn spfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8) -> bool {
    card::is_set_card(d, c, &[SET_MILACRESY as u16]) && card::is_monster(d, c) && card::is_faceup(d, c) && !card::is_code(d, c, &[ID]) && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None)
}
fn rmop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let g = duel::get_decktop_group(d, tp, 4);
    if g.len() < 4 {
        return;
    }
    duel::disable_shuffle_check(d, true);
    if duel::remove(d, &g, POS_FACEUP as u8, REASON_EFFECT, None, None) > 0 && duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && duel::is_existing_matching_card(d, Some(&aux::necro_valley_filter(|d, c| spfilter(d, c, e, tp))), tp, LOCATION_GRAVE | LOCATION_REMOVED, 0, 1, NO_EX) && duel::select_yes_no(d, tp, aux::stringid(ID, 2)) {
        duel::break_effect(d);
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
        let sg = duel::select_matching_card(d, tp, Some(&aux::necro_valley_filter(|d, c| spfilter(d, c, e, tp))), tp, LOCATION_GRAVE | LOCATION_REMOVED, 0, 1, 1, false, NO_EX).nil();
        if !sg.is_empty() {
            duel::special_summon(d, &sg, 0, tp, tp, false, false, POS_FACEUP as u8, None);
        }
    }
}
fn relop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    // "Milacresy" monsters you control cannot be Tributed until the end of this Chain
    let v1 = effect::get_handler(d, e);
    let e1 = effect::create_effect(d, v1.nil());
    effect::set_type(d, e1, EFFECT_TYPE_FIELD);
    effect::set_code(d, e1, EFFECT_UNRELEASABLE_SUM);
    effect::set_target_range(d, e1, LOCATION_MZONE, 0);
    effect::set_target(d, e1, Some(effect_card_fn(|d, _e, c| card::is_set_card(d, c, &[SET_MILACRESY as u16]))));
    effect::set_value(d, e1, 1);
    effect::set_reset(d, e1, RESET_CHAIN, 1);
    duel::register_effect(d, e1, tp);
    let e2 = effect::clone(d, e1);
    effect::set_code(d, e2, EFFECT_UNRELEASABLE_NONSUM);
    duel::register_effect(d, e2, tp);
}
