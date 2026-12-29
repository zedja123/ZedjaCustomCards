//! Albaz, the Fallen
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000099;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[CARD_ALBAZ], material: &[CARD_ALBAZ], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    // Fusion Materials: "Fallen of Albaz" or 1 Fusion Monster + 1+ monsters on the field
    fusion::add_proc_mix_rep(d, c, true, true, fusion::Mat::F(fusion::fus_mat(ffilter)), 1, 99, vec![fusion::Mat::F(fusion::fus_mat(matfilter))]);
    // You can also Special Summon this card (from your Extra Deck) by Tributing 1 Fusion Monster you control
    let e0 = effect::create_effect(d, c);
    effect::set_description(d, e0, aux::stringid(ID, 0));
    effect::set_type(d, e0, EFFECT_TYPE_FIELD);
    effect::set_property(d, e0, EFFECT_FLAG_UNCOPYABLE, 0);
    effect::set_code(d, e0, EFFECT_SPSUMMON_PROC);
    effect::set_range(d, e0, LOCATION_EXTRA);
    effect::set_condition(d, e0, Some(lua_fn(hspcon)));
    effect::set_target(d, e0, Some(lua_fn(hsptg)));
    effect::set_operation(d, e0, Some(lua_fn(hspop)));
    card::register_effect(d, c, e0, false);
    // This card's name becomes "Fallen of Albaz" while on the field or in the GY
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
    effect::set_property(d, e1, EFFECT_FLAG_SINGLE_RANGE, 0);
    effect::set_code(d, e1, EFFECT_CHANGE_CODE);
    effect::set_range(d, e1, LOCATION_MZONE | LOCATION_GRAVE);
    effect::set_value(d, e1, CARD_ALBAZ as i64);
    card::register_effect(d, c, e1, false);
    // You can Tribute this card; Special Summon 1 Fusion Monster that mentions "Fallen of Albaz" as material from your Extra Deck (this is treated as a Fusion Summon)
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e2, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e2, LOCATION_MZONE);
    effect::set_count_limit(d, e2, 1, ID, 0, 0);
    effect::set_cost(d, e2, Some(cost::self_tribute()));
    effect::set_target(d, e2, Some(cost_target(sptg)));
    effect::set_operation(d, e2, Some(operation(spop)));
    card::register_effect(d, c, e2, false);
    // Register that this card was sent to the GY this turn
    let e3 = effect::create_effect(d, c);
    effect::set_type(d, e3, EFFECT_TYPE_SINGLE + EFFECT_TYPE_CONTINUOUS);
    effect::set_property(d, e3, EFFECT_FLAG_CANNOT_DISABLE, 0);
    effect::set_code(d, e3, EVENT_TO_GRAVE);
    effect::set_operation(d, e3, Some(operation(regop)));
    card::register_effect(d, c, e3, false);
}
fn matfilter(d: &mut Duel, c: CardId, fc: CardId, sumtype: u64, tp: u8) -> bool {
    card::is_summon_code(d, c, Some(fc), sumtype, tp, &[CARD_ALBAZ]) || card::is_type_ctx(d, c, TYPE_FUSION, Some(fc), sumtype, Some(tp))
}
fn ffilter(d: &mut Duel, c: CardId, _fc: CardId, _sumtype: u64, _tp: u8) -> bool {
    card::is_on_field(d, c)
}
fn hspfilter(d: &mut Duel, c: CardId, tp: u8, sc: Option<CardId>) -> bool {
    card::is_faceup(d, c) && card::is_type(d, c, TYPE_FUSION) && card::is_releasable(d, c, None, None) && duel::get_location_count_from_ex(d, tp, Some(tp), c.into(), sc.map_or(duel::ExtraCard::None, duel::ExtraCard::Card), None).0 > 0
}
fn hspcon(d: &mut Duel, a: Args) -> bool {
    let c = a.card(1);
    if c.is_none() {
        return true;
    }
    let tp = card::get_controler(d, c.nil());
    duel::is_existing_matching_card(d, Some(&|d, x| hspfilter(d, x, tp, c)), tp, LOCATION_MZONE, 0, 1, NO_EX)
}
fn hsptg(d: &mut Duel, a: Args) -> bool {
    let e = a.e(0);
    let tp = a.p(1);
    let c = a.c(9);
    let g = duel::get_matching_group(d, Some(&|d, x| hspfilter(d, x, tp, Some(c))), tp, LOCATION_MZONE, 0, NO_EX);
    let sg = aux::select_unselect_group(d, &g, Some(e), tp, Some(1), Some(1), None, 1, tp, Some(HINTMSG_RELEASE as u64), None, None, true).unwrap_or_default();
    if !sg.is_empty() {
        effect::set_label_object(d, e, Value::Group(sg.clone()));
        return true;
    }
    false
}
fn hspop(d: &mut Duel, a: Args) {
    let e = a.e(0);
    let g = effect::get_label_object(d, e).as_group().cloned();
    if g.is_none() {
        return;
    }
    duel::release(d, g.clone().nil(), REASON_COST, None);
}
fn spfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8, mc: Option<CardId>) -> bool {
    card::is_type(d, c, TYPE_FUSION) && card::lists_code_as_material(d, c, &[CARD_ALBAZ]) && card::is_can_be_special_summoned(d, c, e, SUMMON_TYPE_FUSION, tp, false, false, None, None, None) && duel::get_location_count_from_ex(d, tp, Some(tp), mc.into(), duel::ExtraCard::Card(c), None).0 > 0
}
fn sptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if a.chk == Some(0) {
        let v1 = effect::get_handler(d, e);
        return duel::is_existing_matching_card(d, Some(&|d, c| spfilter(d, c, e, tp, v1)), tp, LOCATION_EXTRA, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, LOCATION_EXTRA as i32);
    true
}
fn spop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let v1 = duel::select_matching_card(d, tp, Some(&|d, c| spfilter(d, c, e, tp, None)), tp, LOCATION_EXTRA, 0, 1, 1, false, NO_EX).nil();
    let sc = group::get_first(d, &v1);
    if sc.is_none() {
        return;
    }
    card::set_material(d, sc.nil(), CardSet::new());
    if duel::special_summon(d, sc.nil(), SUMMON_TYPE_FUSION, tp, tp, false, false, POS_FACEUP as u8, None) > 0 {
        card::complete_procedure(d, sc.nil());
    }
}
fn regop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let c = effect::get_handler(d, e).nil();
    // During the End Phase, if this card is in the GY because it was sent there this turn: You can send 1 Fusion Monster that mentions "Fallen of Albaz" as material from your Extra Deck to the GY; add to your hand or Special Summon 1 "Fallen of Albaz", or 1 monster that mentions it, from your Deck
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 2));
    effect::set_category(d, e1, (CATEGORY_TOHAND + CATEGORY_SEARCH) + CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e1, EFFECT_TYPE_FIELD + EFFECT_TYPE_TRIGGER_O);
    effect::set_code(d, e1, EVENT_PHASE + PHASE_END);
    effect::set_range(d, e1, LOCATION_GRAVE);
    effect::set_count_limit(d, e1, 1, ID, 1, 0);
    effect::set_cost(d, e1, Some(cost_target(thcost)));
    effect::set_target(d, e1, Some(cost_target(thtg)));
    effect::set_operation(d, e1, Some(operation(thop)));
    effect::set_reset(d, e1, RESETS_STANDARD_PHASE_END, 1);
    card::register_effect(d, c, e1, false);
}
fn costfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_type(d, c, TYPE_FUSION) && card::lists_code_as_material(d, c, &[CARD_ALBAZ]) && card::is_able_to_grave_as_cost(d, c)
}
fn thcost(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&costfilter), tp, LOCATION_EXTRA, 0, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TOGRAVE as u64);
    let g = duel::select_matching_card(d, tp, Some(&costfilter), tp, LOCATION_EXTRA, 0, 1, 1, false, NO_EX).nil();
    duel::send_to_grave(d, &g, REASON_COST, None, None);
    true
}
fn thfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8, ft: i32) -> bool {
    card::is_monster(d, c) && (card::is_code(d, c, &[CARD_ALBAZ]) || card::lists_code(d, c, &[CARD_ALBAZ])) && (card::is_able_to_hand(d, c, None) || (ft > 0 && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None)))
}
fn thtg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let ft = duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&|d, c| thfilter(d, c, e, tp, ft)), tp, LOCATION_DECK, 0, 1, NO_EX);
    }
    duel::set_possible_operation_info(d, 0, CATEGORY_TOHAND, None, 1, tp, LOCATION_DECK as i32);
    duel::set_possible_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, LOCATION_DECK as i32);
    true
}
fn thop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let ft = duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SELECT as u64);
    let v1 = duel::select_matching_card(d, tp, Some(&|d, c| thfilter(d, c, e, tp, ft)), tp, LOCATION_DECK, 0, 1, 1, false, NO_EX).nil();
    let tc = group::get_first(d, &v1);
    if tc.is_none() {
        return;
    }
    aux::to_hand_or_else(d, tc.nil(), tp, Some(&|d, c| ft > 0 && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None)), Some(&|d, c| {
        duel::special_summon(d, c, 0, tp, tp, false, false, POS_FACEUP as u8, None);
        0
    }), Some(aux::stringid(ID, 3)));
}
