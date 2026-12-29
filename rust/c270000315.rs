//! Lavoisier Buster Draco
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000315;
const SET_LAVOISIER: u32 = 0xe03;
const CARD_LAVOISIER_YOUCAN: u32 = 270000313;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[CARD_LAVOISIER_YOUCAN], listed_series: &[SET_LAVOISIER], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    // Synchro Summon procedure: 1 Tuner + 1+ non-Tuner monsters
    synchro::add_procedure(d, c, None, 1, 1, Some(synchro::non_tuner(None)), 1, 99, None, None, None, None, None);
    // Pendulum Summon procedure
    pendulum::add_procedure(d, c, Some(false), None);
    // You cannot Pendulum Summon, except "Lavoisier" monsters. This effect cannot be negated
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_FIELD);
    effect::set_property(d, e1, (EFFECT_FLAG_PLAYER_TARGET + EFFECT_FLAG_CANNOT_DISABLE) + EFFECT_FLAG_CANNOT_NEGATE, 0);
    effect::set_code(d, e1, EFFECT_CANNOT_SPECIAL_SUMMON);
    effect::set_range(d, e1, LOCATION_PZONE);
    effect::set_target_range(d, e1, 1, 0);
    effect::set_target(d, e1, Some(lua_fn(pendlimit)));
    card::register_effect(d, c, e1, false);
    // Once per turn: You can Fusion Summon 1 "Lavoisier Amazing Draco - YOUCAN" from your Extra Deck, by shuffling its materials from your field, GY, and/or face-up Extra Deck into the Deck
    let params = fusion::SummonEff {
        fusfilter: Some(fusion::fus_filter(|d, c, _tp| card::is_code(d, c, &[CARD_LAVOISIER_YOUCAN]))),
        matfilter: Some(fusion::on_field_mat_with(std::sync::Arc::new(|d, c, _e, _tp, _chk| card::is_able_to_deck(d, c)))),
        extrafil: Some(std::sync::Arc::new(|d, e, tp, mg| (Some(fextra(d, e, tp, mg)), None))),
        extraop: Some(fusion::shuffle_material()),
        extratg: Some(cost_target(fextratg)),
        ..Default::default()
    };
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 0));
    effect::set_category(d, e2, (CATEGORY_SPECIAL_SUMMON + CATEGORY_FUSION_SUMMON) + CATEGORY_TODECK);
    effect::set_type(d, e2, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e2, LOCATION_PZONE);
    effect::set_count_limit(d, e2, 1, 0, 0, 0);
    let tg = fusion::summon_eff_tg(d, params.clone());
    effect::set_target(d, e2, Some(tg));
    let op = fusion::summon_eff_op(d, params);
    effect::set_operation(d, e2, Some(op));
    card::register_effect(d, c, e2, false);
    // If this card is Summoned: You can destroy 1 other card you control; add up to 2 "Lavoisier" monsters from your face-up Extra Deck to your hand
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 1));
    effect::set_category(d, e3, CATEGORY_TOHAND);
    effect::set_type(d, e3, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e3, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e3, EVENT_SPSUMMON_SUCCESS);
    effect::set_count_limit(d, e3, 1, ID, 0, 0);
    effect::set_cost(d, e3, Some(cost_target(thcost)));
    effect::set_target(d, e3, Some(cost_target(thtg)));
    effect::set_operation(d, e3, Some(operation(thop)));
    card::register_effect(d, c, e3, false);
    // You can place this card in your Pendulum Zone; during your Main Phase this turn, you can conduct 1 Pendulum Summon of a monster(s) in addition to your Pendulum Summon
    let e4 = effect::create_effect(d, c);
    effect::set_description(d, e4, aux::stringid(ID, 2));
    effect::set_type(d, e4, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e4, LOCATION_MZONE);
    effect::set_count_limit(d, e4, 1, ID, 1, 0);
    effect::set_cost(d, e4, Some(cost_target(pzcost)));
    effect::set_target(d, e4, Some(cost_target(exptg)));
    effect::set_operation(d, e4, Some(operation(expop)));
    card::register_effect(d, c, e4, false);
}
fn pendlimit(d: &mut Duel, a: Args) -> bool {
    let c = a.c(1);
    let sumtype = a.int(3);
    (((sumtype as u32) & SUMMON_TYPE_PENDULUM)) == SUMMON_TYPE_PENDULUM && !card::is_set_card(d, c, &[SET_LAVOISIER as u16])
}
fn fexfilter(d: &mut Duel, c: CardId) -> bool {
    (card::is_location(d, c, LOCATION_GRAVE) || card::is_faceup(d, c)) && card::is_able_to_deck(d, c)
}
fn fextra(d: &mut Duel, _e: EffectId, tp: u8, _mg: &CardSet) -> CardSet {
    duel::get_matching_group(d, Some(&aux::necro_valley_filter(|d, c| fexfilter(d, c))), tp, LOCATION_GRAVE | LOCATION_EXTRA, 0, NO_EX)
}
fn fextratg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return true;
    }
    duel::set_operation_info(d, 0, CATEGORY_TODECK, None, 1, tp, ((LOCATION_ONFIELD | LOCATION_GRAVE) | LOCATION_EXTRA) as i32);
    true
}
fn thcost(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&|d, c| card::is_destructable(d, c, None)), tp, LOCATION_ONFIELD, 0, 1, c.into());
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_DESTROY as u64);
    let g = duel::select_matching_card(d, tp, Some(&|d, c| card::is_destructable(d, c, None)), tp, LOCATION_ONFIELD, 0, 1, 1, false, c.into()).nil();
    duel::destroy(d, &g, REASON_COST, None, None);
    true
}
fn thfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_LAVOISIER as u16]) && card::is_monster(d, c) && card::is_able_to_hand(d, c, None)
}
fn thtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&thfilter), tp, LOCATION_EXTRA, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_TOHAND, None, 1, tp, LOCATION_EXTRA as i32);
    true
}
fn thop(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_ATOHAND as u64);
    let g = duel::select_matching_card(d, tp, Some(&thfilter), tp, LOCATION_EXTRA, 0, 1, 2, false, NO_EX).nil();
    if !g.is_empty() {
        duel::send_to_hand(d, &g, None, REASON_EFFECT, None);
        duel::confirm_cards(d, 1 - tp, &g);
    }
}
fn pzcost(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return duel::check_pendulum_zones(d, tp) && !card::is_forbidden(d, c);
    }
    duel::move_to_field(d, c, tp, tp, LOCATION_PZONE as u16, POS_FACEUP as u8, true, None);
    true
}
fn exptg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return pendulum::player_can_gain_additional_pendulum_summon(d, tp, ID);
    }
    true
}
fn expop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    // During your Main Phase this turn, you can conduct 1 Pendulum Summon of a monster(s) in addition to your Pendulum Summon
    let v1 = effect::get_handler(d, e);
    pendulum::grant_additional_pendulum_summon(d, v1.nil(), None, tp, LOCATION_HAND | LOCATION_EXTRA, Some(aux::stringid(ID, 3)), Some(aux::stringid(ID, 4)), ID, None, None);
}
