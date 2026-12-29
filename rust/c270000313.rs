//! Lavoisier Amazing Draco - YOUCAN
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000313;
const SET_LAVOISIER: u32 = 0xe03;
const CARD_LAVOISIER_PROUST: u32 = 270000301;
const CARD_LAVOISIER_BERTHA: u32 = 270000303;
const CARD_LAVOISIER_ISAAC: u32 = 270000304;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[CARD_LAVOISIER_PROUST, CARD_LAVOISIER_BERTHA, CARD_LAVOISIER_ISAAC], listed_series: &[SET_LAVOISIER], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    // Fusion Materials: "Lavoisier Proust" + "Lavoisier Isaac" + "Lavoisier Bertha"
    fusion::add_proc_mix(d, c, true, true, vec![fusion::Mat::Code(CARD_LAVOISIER_PROUST), fusion::Mat::Code(CARD_LAVOISIER_ISAAC), fusion::Mat::Code(CARD_LAVOISIER_BERTHA)]);
    // Pendulum Summon procedure
    pendulum::add_procedure(d, c, Some(false), None);
    // You cannot Pendulum Summon, except "Lavoisier" monsters
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_FIELD);
    effect::set_property(d, e1, EFFECT_FLAG_PLAYER_TARGET, 0);
    effect::set_code(d, e1, EFFECT_CANNOT_SPECIAL_SUMMON);
    effect::set_range(d, e1, LOCATION_PZONE);
    effect::set_target_range(d, e1, 1, 0);
    effect::set_target(d, e1, Some(lua_fn(pendlimit)));
    card::register_effect(d, c, e1, false);
    // When your opponent activates a card or effect in response to the activation of your "Lavoisier" card or effect: You can destroy 2 cards on the field, including a monster you control; negate the activation, and if you do, Special Summon this card
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 0));
    effect::set_category(d, e2, CATEGORY_NEGATE + CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e2, EFFECT_TYPE_QUICK_O);
    effect::set_property(d, e2, EFFECT_FLAG_DAMAGE_STEP + EFFECT_FLAG_DAMAGE_CAL, 0);
    effect::set_code(d, e2, EVENT_CHAINING);
    effect::set_range(d, e2, LOCATION_PZONE);
    effect::set_count_limit(d, e2, 1, ID, 0, 0);
    effect::set_condition(d, e2, Some(condition(pnegcon)));
    effect::set_cost(d, e2, Some(cost_target(pnegcost)));
    effect::set_target(d, e2, Some(cost_target(pnegtg)));
    effect::set_operation(d, e2, Some(operation(pnegop)));
    card::register_effect(d, c, e2, false);
    // Cannot be destroyed by battle
    let e3 = effect::create_effect(d, c);
    effect::set_type(d, e3, EFFECT_TYPE_SINGLE);
    effect::set_code(d, e3, EFFECT_INDESTRUCTABLE_BATTLE);
    effect::set_value(d, e3, 1);
    card::register_effect(d, c, e3, false);
    // If this card in the Monster Zone leaves the field, place it in your Pendulum Zone
    let e4 = effect::create_effect(d, c);
    effect::set_type(d, e4, EFFECT_TYPE_SINGLE + EFFECT_TYPE_CONTINUOUS);
    effect::set_code(d, e4, EVENT_LEAVE_FIELD);
    effect::set_condition(d, e4, Some(condition(pzcon)));
    effect::set_operation(d, e4, Some(operation(pzop)));
    card::register_effect(d, c, e4, false);
    // (Quick Effect): You can destroy 1 card you control; return cards on the field to the hand, equal to the number of "Lavoisier" monsters with different names in your face-up Extra Deck
    let e5 = effect::create_effect(d, c);
    effect::set_description(d, e5, aux::stringid(ID, 1));
    effect::set_category(d, e5, CATEGORY_TOHAND);
    effect::set_type(d, e5, EFFECT_TYPE_QUICK_O);
    effect::set_code(d, e5, EVENT_FREE_CHAIN);
    effect::set_range(d, e5, LOCATION_MZONE);
    effect::set_hint_timing(d, e5, 0, Some(TIMINGS_CHECK_MONSTER_E));
    effect::set_count_limit(d, e5, 1, ID, 1, 0);
    effect::set_cost(d, e5, Some(cost_target(thcost)));
    effect::set_target(d, e5, Some(cost_target(thtg)));
    effect::set_operation(d, e5, Some(operation(thop)));
    card::register_effect(d, c, e5, false);
    // When a card or effect is activated that targets a face-up card on the field (Quick Effect): You can destroy 1 card in your hand; negate the activation, and if you do, banish that card
    let e6 = effect::create_effect(d, c);
    effect::set_description(d, e6, aux::stringid(ID, 2));
    effect::set_category(d, e6, CATEGORY_NEGATE + CATEGORY_REMOVE);
    effect::set_type(d, e6, EFFECT_TYPE_QUICK_O);
    effect::set_property(d, e6, EFFECT_FLAG_DAMAGE_STEP + EFFECT_FLAG_DAMAGE_CAL, 0);
    effect::set_code(d, e6, EVENT_CHAINING);
    effect::set_range(d, e6, LOCATION_MZONE);
    effect::set_count_limit(d, e6, 1, ID, 2, 0);
    effect::set_condition(d, e6, Some(condition(negcon)));
    effect::set_cost(d, e6, Some(cost_target(negcost)));
    effect::set_target(d, e6, Some(cost_target(negtg)));
    effect::set_operation(d, e6, Some(operation(negop)));
    card::register_effect(d, c, e6, false);
    // While a Link Monster points to this card, that Link Monster gains this effect: Once per turn (Quick Effect): You can pay 3000 LP; banish 1 monster from either GY
    let e7 = effect::create_effect(d, c);
    effect::set_description(d, e7, aux::stringid(ID, 3));
    effect::set_category(d, e7, CATEGORY_REMOVE);
    effect::set_type(d, e7, EFFECT_TYPE_QUICK_O);
    effect::set_code(d, e7, EVENT_FREE_CHAIN);
    effect::set_range(d, e7, LOCATION_MZONE);
    effect::set_hint_timing(d, e7, 0, Some(TIMINGS_CHECK_MONSTER_E));
    effect::set_count_limit(d, e7, 1, 0, 0, 0);
    effect::set_cost(d, e7, Some(cost::pay_lp(cost::PayLp::Amount(3000))));
    effect::set_target(d, e7, Some(cost_target(rmtg)));
    effect::set_operation(d, e7, Some(operation(rmop)));
    let e7a = effect::create_effect(d, c);
    effect::set_type(d, e7a, EFFECT_TYPE_FIELD + EFFECT_TYPE_GRANT);
    effect::set_range(d, e7a, LOCATION_MZONE);
    effect::set_target_range(d, e7a, LOCATION_MZONE, LOCATION_MZONE);
    effect::set_target(d, e7a, Some(effect_card_fn(granttg)));
    effect::set_label_object(d, e7a, Value::Effect(e7));
    card::register_effect(d, c, e7a, false);
}
fn pendlimit(d: &mut Duel, a: Args) -> bool {
    let c = a.c(1);
    let sumtype = a.int(3);
    (((sumtype as u32) & SUMMON_TYPE_PENDULUM)) == SUMMON_TYPE_PENDULUM && !card::is_set_card(d, c, &[SET_LAVOISIER as u16])
}
fn pnegcon(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    let ev = a.ev;
    let rp = a.rp;
    if !(rp == (1 - tp) && ev > 1 && duel::is_chain_negatable(d, ev as u8)) {
        return false;
    }
    let info = duel::get_chain_info(d, (((ev as i64)) - 1) as u8, &[CHAININFO_TRIGGERING_EFFECT, CHAININFO_TRIGGERING_PLAYER]);
    let te = info[0].as_effect();
    let p = match info[1] { Value::Int(p) => Some(p), _ => None };
    p == Some(tp as i64) && { let v1 = effect::get_handler(d, te.nil()).nil(); card::is_set_card(d, v1, &[SET_LAVOISIER as u16]) }
}
fn pnegcostfilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    card::is_monster(d, c) && card::is_controler(d, c, tp) && card::is_location(d, c, LOCATION_MZONE)
}
fn pnegrescon(d: &mut Duel, sg: &CardSet, _e: EffectId, tp: u8, _mg: &CardSet) -> bool {
    group::is_exists(d, sg, &|d, c| pnegcostfilter(d, c, tp), 1, NO_EX)
}
fn pnegcost(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    let g = duel::get_matching_group(d, Some(&|d, c| card::is_destructable(d, c, None)), tp, LOCATION_ONFIELD, LOCATION_ONFIELD, c.into());
    if a.chk == Some(0) {
        return matches!(aux::select_unselect_group(d, &g, Some(e), tp, Some(2), Some(2), Some(&|d, sg, e, tp, mg, _| (pnegrescon(d, sg, e.nil(), tp, mg), false)), 0, 0, None, None, None, false), Err(true));
    }
    let sg = aux::select_unselect_group(d, &g, Some(e), tp, Some(2), Some(2), Some(&|d, sg, e, tp, mg, _| (pnegrescon(d, sg, e.nil(), tp, mg), false)), 1, tp, Some(HINTMSG_DESTROY as u64), None, None, false).unwrap_or_default();
    duel::destroy(d, &sg, REASON_COST, None, None);
    true
}
fn pnegtg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let eg = a.eg.clone();
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None);
    }
    duel::set_operation_info(d, 0, CATEGORY_NEGATE, eg.clone(), 1, 0, 0);
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, Some(c.into()), 1, 0, 0);
    true
}
fn pnegop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let ev = a.ev;
    let c = effect::get_handler(d, e).nil();
    if duel::negate_activation(d, ev as u8) && card::is_relate_to_effect(d, c, e) && duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 {
        duel::special_summon(d, c, 0, tp, tp, false, false, POS_FACEUP as u8, None);
    }
}
fn pzcon(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let c = effect::get_handler(d, e).nil();
    card::is_previous_location(d, c, LOCATION_MZONE) && card::is_previous_position(d, c, POS_FACEUP) && (card::is_location(d, c, LOCATION_GRAVE) || (card::is_location(d, c, LOCATION_REMOVED | LOCATION_EXTRA) && card::is_faceup(d, c)))
}
fn pzop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let c = effect::get_handler(d, e).nil();
    let p = card::get_owner(d, c);
    if duel::check_pendulum_zones(d, p) && !card::is_forbidden(d, c) {
        duel::hint(d, HINT_CARD as u8, 0, ID as u64);
        duel::move_to_field(d, c, p, p, LOCATION_PZONE as u16, POS_FACEUP as u8, true, None);
    }
}
fn thcost(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&|d, c| card::is_destructable(d, c, None)), tp, LOCATION_ONFIELD, 0, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_DESTROY as u64);
    let g = duel::select_matching_card(d, tp, Some(&|d, c| card::is_destructable(d, c, None)), tp, LOCATION_ONFIELD, 0, 1, 1, false, NO_EX).nil();
    duel::destroy(d, &g, REASON_COST, None, None);
    true
}
fn namecount(d: &mut Duel, tp: u8) -> i64 {
    let g = duel::get_matching_group(d, Some(&aux::faceup_filter(|d, c| card::is_set_card(d, c, &[SET_LAVOISIER as u16]))), tp, LOCATION_EXTRA, 0, NO_EX);
    group::get_class_count(d, &g, &|d, c| (card::get_code(d, c)[0]) as i64) as i64
}
fn thtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return namecount(d, tp) > 0 && duel::is_existing_matching_card(d, Some(&|d, c| card::is_able_to_hand(d, c, None)), tp, LOCATION_ONFIELD, LOCATION_ONFIELD, 1, NO_EX);
    }
    let v1 = namecount(d, tp);
    duel::set_operation_info(d, 0, CATEGORY_TOHAND, None, v1 as u8, PLAYER_EITHER as u8, LOCATION_ONFIELD as i32);
    true
}
fn thop(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    let mut ct = namecount(d, tp);
    let g = duel::get_matching_group(d, Some(&|d, c| card::is_able_to_hand(d, c, None)), tp, LOCATION_ONFIELD, LOCATION_ONFIELD, NO_EX);
    ct = ct.min((g.len() as i64));
    if ct == 0 {
        return;
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_RTOHAND as u64);
    let sg = group::select(d, &g, tp, ct as u16, ct as u16, false, NO_EX).nil();
    duel::hint_selection(d, &sg, true);
    duel::send_to_hand(d, &sg, None, REASON_EFFECT, None);
}
fn negcon(d: &mut Duel, a: &EffArgs) -> bool {
    let ev = a.ev;
    let re = a.re;
    if !(effect::is_has_property(d, re.nil(), EFFECT_FLAG_CARD_TARGET, 0) && duel::is_chain_negatable(d, ev as u8)) {
        return false;
    }
    let tg = duel::get_chain_info(d, ev as u8, &[CHAININFO_TARGET_CARDS])[0].as_group().cloned();
    tg.is_some() && group::is_exists(d, tg.as_ref().nil(), &aux::faceup_filter(|d, c| card::is_on_field(d, c)), 1, NO_EX)
}
fn negcost(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&|d, c| card::is_destructable(d, c, None)), tp, LOCATION_HAND, 0, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_DESTROY as u64);
    let g = duel::select_matching_card(d, tp, Some(&|d, c| card::is_destructable(d, c, None)), tp, LOCATION_HAND, 0, 1, 1, false, NO_EX).nil();
    duel::destroy(d, &g, REASON_COST, None, None);
    true
}
fn negtg(d: &mut Duel, a: &EffArgs) -> bool {
    let eg = a.eg.clone();
    let re = a.re;
    if a.chk == Some(0) {
        return true;
    }
    let rc = effect::get_handler(d, re.nil()).nil();
    duel::set_operation_info(d, 0, CATEGORY_NEGATE, eg.clone(), 1, 0, 0);
    if card::is_relate_to_effect(d, rc, re.nil()) && card::is_able_to_remove(d, rc, None, None, None) {
        duel::set_operation_info(d, 0, CATEGORY_REMOVE, eg.clone(), 1, 0, 0);
    }
    true
}
fn negop(d: &mut Duel, a: &EffArgs) {
    let eg = a.eg.clone();
    let ev = a.ev;
    let re = a.re;
    if duel::negate_activation(d, ev as u8) && { let v1 = effect::get_handler(d, re.nil()).nil(); card::is_relate_to_effect(d, v1, re.nil()) } {
        duel::remove(d, eg.clone().nil(), POS_FACEUP as u8, REASON_EFFECT, None, None);
    }
}
fn granttg(d: &mut Duel, e: EffectId, c: CardId) -> bool {
    card::is_link_monster(d, c) && { let v1 = card::get_linked_group(d, c); let v2 = effect::get_handler(d, e); group::is_contains(&v1, v2.nil()) }
}
fn rmfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_monster(d, c) && card::is_able_to_remove(d, c, None, None, None)
}
fn rmtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&rmfilter), tp, LOCATION_GRAVE, LOCATION_GRAVE, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_REMOVE, None, 1, PLAYER_EITHER as u8, LOCATION_GRAVE as i32);
    true
}
fn rmop(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_REMOVE as u64);
    let g = duel::select_matching_card(d, tp, Some(&aux::necro_valley_filter(|d, c| rmfilter(d, c))), tp, LOCATION_GRAVE, LOCATION_GRAVE, 1, 1, false, NO_EX).nil();
    if !g.is_empty() {
        duel::hint_selection(d, &g, true);
        duel::remove(d, &g, POS_FACEUP as u8, REASON_EFFECT, None, None);
    }
}
