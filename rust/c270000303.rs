//! Lavoisier Bertha
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000303;
const SET_LAVOISIER: u32 = 0xe03;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_LAVOISIER], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // Pendulum Summon procedure
    pendulum::add_procedure(d, c, None, None);
    // You cannot Pendulum Summon, except "Lavoisier" monsters. This effect cannot be negated
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_FIELD);
    effect::set_property(d, e1, (EFFECT_FLAG_PLAYER_TARGET + EFFECT_FLAG_CANNOT_DISABLE) + EFFECT_FLAG_CANNOT_NEGATE, 0);
    effect::set_code(d, e1, EFFECT_CANNOT_SPECIAL_SUMMON);
    effect::set_range(d, e1, LOCATION_PZONE);
    effect::set_target_range(d, e1, 1, 0);
    effect::set_target(d, e1, Some(lua_fn(pendlimit)));
    card::register_effect(d, c, e1, false);
    // You can target 1 "Lavoisier" card in your GY; destroy this card, and if you do, add that target to your hand
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 0));
    effect::set_category(d, e2, CATEGORY_DESTROY + CATEGORY_TOHAND);
    effect::set_type(d, e2, EFFECT_TYPE_IGNITION);
    effect::set_property(d, e2, EFFECT_FLAG_CARD_TARGET, 0);
    effect::set_range(d, e2, LOCATION_PZONE);
    effect::set_count_limit(d, e2, 1, ID, 0, 0);
    effect::set_target(d, e2, Some(cost_target(gythtg)));
    effect::set_operation(d, e2, Some(operation(gythop)));
    card::register_effect(d, c, e2, false);
    // If this card is Summoned: You can destroy 1 card in your hand, and if you do, add 1 "Lavoisier" Spell/Trap from your Deck to your hand
    let e3a = effect::create_effect(d, c);
    effect::set_description(d, e3a, aux::stringid(ID, 1));
    effect::set_category(d, e3a, (CATEGORY_DESTROY + CATEGORY_TOHAND) + CATEGORY_SEARCH);
    effect::set_type(d, e3a, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e3a, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e3a, EVENT_SUMMON_SUCCESS);
    effect::set_count_limit(d, e3a, 1, ID, 1, 0);
    effect::set_target(d, e3a, Some(cost_target(thtg)));
    effect::set_operation(d, e3a, Some(operation(thop)));
    card::register_effect(d, c, e3a, false);
    let e3b = effect::clone(d, e3a);
    effect::set_code(d, e3b, EVENT_FLIP_SUMMON_SUCCESS);
    card::register_effect(d, c, e3b, false);
    let e3c = effect::clone(d, e3a);
    effect::set_code(d, e3c, EVENT_SPSUMMON_SUCCESS);
    card::register_effect(d, c, e3c, false);
    // You can shuffle any number of "Lavoisier" monsters from your face-up Extra Deck and/or GY into the Deck; Special Summon 1 "Lavoisier" Link Monster from your Extra Deck whose Link Rating equals the number of monsters shuffled
    let e4 = effect::create_effect(d, c);
    effect::set_description(d, e4, aux::stringid(ID, 2));
    effect::set_category(d, e4, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e4, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e4, LOCATION_MZONE);
    effect::set_count_limit(d, e4, 1, ID, 2, 0);
    effect::set_cost(d, e4, Some(cost_target(linkspcost)));
    effect::set_target(d, e4, Some(cost_target(linksptg)));
    effect::set_operation(d, e4, Some(operation(linkspop)));
    card::register_effect(d, c, e4, false);
    // While a Link Monster points to this card, that Link Monster gains this effect: Once per turn: You can Special Summon 1 "Lavoisier" Pendulum Monster from your GY or face-up Extra Deck, but negate its effects
    let e5 = effect::create_effect(d, c);
    effect::set_description(d, e5, aux::stringid(ID, 3));
    effect::set_category(d, e5, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e5, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e5, LOCATION_MZONE);
    effect::set_count_limit(d, e5, 1, 0, 0, 0);
    effect::set_target(d, e5, Some(cost_target(pensptg)));
    effect::set_operation(d, e5, Some(operation(penspop)));
    let e5a = effect::create_effect(d, c);
    effect::set_type(d, e5a, EFFECT_TYPE_FIELD + EFFECT_TYPE_GRANT);
    effect::set_range(d, e5a, LOCATION_MZONE);
    effect::set_target_range(d, e5a, LOCATION_MZONE, LOCATION_MZONE);
    effect::set_target(d, e5a, Some(effect_card_fn(granttg)));
    effect::set_label_object(d, e5a, Value::Effect(e5));
    card::register_effect(d, c, e5a, false);
}
fn pendlimit(d: &mut Duel, a: Args) -> bool {
    let c = a.c(1);
    let sumtype = a.int(3);
    (((sumtype as u32) & SUMMON_TYPE_PENDULUM)) == SUMMON_TYPE_PENDULUM && !card::is_set_card(d, c, &[SET_LAVOISIER as u16])
}
fn gythfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_LAVOISIER as u16]) && card::is_able_to_hand(d, c, None)
}
fn gythtg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if let Some(chkc) = a.chkc() {
        return card::is_controler(d, chkc, tp) && card::is_location(d, chkc, LOCATION_GRAVE) && gythfilter(d, chkc);
    }
    if a.chk == Some(0) {
        return duel::is_existing_target(d, Some(&gythfilter), tp, LOCATION_GRAVE, 0, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_ATOHAND as u64);
    let g = duel::select_target(d, tp, Some(&gythfilter), tp, LOCATION_GRAVE, 0, 1, 1, false, NO_EX);
    duel::set_operation_info(d, 0, CATEGORY_DESTROY, Some(c.into()), 1, 0, 0);
    duel::set_operation_info(d, 0, CATEGORY_TOHAND, g.clone(), 1, 0, 0);
    true
}
fn gythop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    let tc = duel::first_target(d);
    if card::is_relate_to_effect(d, c, e) && duel::destroy(d, c, REASON_EFFECT, None, None) > 0 && card::is_relate_to_effect(d, tc.nil(), e) {
        duel::send_to_hand(d, tc.nil(), None, REASON_EFFECT, None);
        duel::confirm_cards(d, 1 - tp, tc.nil());
    }
}
fn thfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_LAVOISIER as u16]) && card::is_spell_trap(d, c) && card::is_able_to_hand(d, c, None)
}
fn thtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, None, tp, LOCATION_HAND, 0, 1, NO_EX) && duel::is_existing_matching_card(d, Some(&thfilter), tp, LOCATION_DECK, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_DESTROY, None, 1, tp, LOCATION_HAND as i32);
    duel::set_operation_info(d, 0, CATEGORY_TOHAND, None, 1, tp, LOCATION_DECK as i32);
    true
}
fn thop(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_DESTROY as u64);
    let dg = duel::select_matching_card(d, tp, None, tp, LOCATION_HAND, 0, 1, 1, false, NO_EX).nil();
    if dg.is_empty() || duel::destroy(d, &dg, REASON_EFFECT, None, None) == 0 {
        return;
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_ATOHAND as u64);
    let g = duel::select_matching_card(d, tp, Some(&thfilter), tp, LOCATION_DECK, 0, 1, 1, false, NO_EX).nil();
    if !g.is_empty() {
        duel::send_to_hand(d, &g, None, REASON_EFFECT, None);
        duel::confirm_cards(d, 1 - tp, &g);
    }
}
fn tdfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_LAVOISIER as u16]) && card::is_monster(d, c) && card::is_faceup(d, c) && card::is_able_to_deck_or_extra_as_cost(d, c)
}
fn linkfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8, ct: u32) -> bool {
    card::is_set_card(d, c, &[SET_LAVOISIER as u16]) && card::is_link_monster(d, c) && card::is_link(d, c, &[ct]) && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None) && duel::get_location_count_from_ex(d, tp, Some(tp), NO_EX, duel::ExtraCard::Card(c), None).0 > 0
}
fn linkspcost(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let g = duel::get_matching_group(d, Some(&tdfilter), tp, LOCATION_EXTRA | LOCATION_GRAVE, 0, NO_EX);
    let mut nums: Vec<u64> = Vec::new();
    for ct in 1..=g.len() as u32 {
        if duel::is_existing_matching_card(d, Some(&|d, c| linkfilter(d, c, e, tp, ct)), tp, LOCATION_EXTRA, 0, 1, NO_EX) {
            nums.push(ct as u64);
        }
    }
    if a.chk == Some(0) {
        return !nums.is_empty();
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_NUMBER as u64);
    let ct = duel::announce_number(d, tp, &nums).nil().0 as u32;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TODECK as u64);
    let rg = group::select(d, &g, tp, ct as u16, ct as u16, false, NO_EX).nil();
    duel::hint_selection(d, &rg, true);
    duel::send_to_deck(d, &rg, None, SEQ_DECKSHUFFLE as i32, REASON_COST, None);
    effect::set_label(d, e, &[ct as i64]);
    true
}
fn linksptg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return true;
    }
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, LOCATION_EXTRA as i32);
    true
}
fn linkspop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let ct = effect::get_label(d, e);
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let g = duel::select_matching_card(d, tp, Some(&|d, c| linkfilter(d, c, e, tp, ct as u32)), tp, LOCATION_EXTRA, 0, 1, 1, false, NO_EX).nil();
    if !g.is_empty() {
        duel::special_summon(d, &g, 0, tp, tp, false, false, POS_FACEUP as u8, None);
    }
}
fn granttg(d: &mut Duel, e: EffectId, c: CardId) -> bool {
    card::is_link_monster(d, c) && { let v1 = card::get_linked_group(d, c); let v2 = effect::get_handler(d, e); group::is_contains(&v1, v2.nil()) }
}
fn penspfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8) -> bool {
    if !(card::is_set_card(d, c, &[SET_LAVOISIER as u16]) && card::is_type(d, c, TYPE_PENDULUM) && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None)) {
        return false;
    }
    if card::is_location(d, c, LOCATION_EXTRA) {
        return card::is_faceup(d, c) && duel::get_location_count_from_ex(d, tp, Some(tp), NO_EX, duel::ExtraCard::Card(c), None).0 > 0;
    }
    duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0
}
fn pensptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&|d, c| penspfilter(d, c, e, tp)), tp, LOCATION_GRAVE | LOCATION_EXTRA, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, (LOCATION_GRAVE | LOCATION_EXTRA) as i32);
    true
}
fn penspop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let v1 = duel::select_matching_card(d, tp, Some(&aux::necro_valley_filter(|d, c| penspfilter(d, c, e, tp))), tp, LOCATION_GRAVE | LOCATION_EXTRA, 0, 1, 1, false, NO_EX).nil();
    let tc = group::get_first(d, &v1);
    if tc.is_some() && duel::special_summon_step(d, tc.nil(), 0, tp, tp, false, false, POS_FACEUP as u8, None) {
        // Negate its effects
        let v2 = effect::get_handler(d, e);
        card::negate_effects(d, tc.nil(), v2.nil(), None, false, None);
    }
    duel::special_summon_complete(d);
}
