//! Zerg Overlord
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000613;
const SET_ZERG: u32 = 0xe06;
const CARD_HATCHERY: u32 = 270000606;
const TOKEN_LARVA: u32 = 270000699;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[ID, CARD_HATCHERY], listed_series: &[SET_ZERG], material_setcode: &[SET_ZERG], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    card::set_spsummon_once(d, c, ID);
    // Link Materials: 2 EARTH Insect monsters, including a "Zerg" monster
    link::add_procedure(d, c, Some(mat_filter(matfilter)), 2, Some(2), Some(group_check(lcheck)), None, None);
    // If this face-up card would leave the field, return it to the Extra Deck instead
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
    effect::set_property(d, e1, EFFECT_FLAG_CANNOT_DISABLE, 0);
    effect::set_code(d, e1, EFFECT_LEAVE_FIELD_REDIRECT);
    effect::set_condition(d, e1, Some(condition(|d, a| {
        let e = a.e;
        { let v1 = effect::get_handler(d, e).nil(); card::is_faceup(d, v1) && { let v2 = effect::get_handler(d, e).nil(); card::get_destination(d, v2) != LOCATION_EXTRA } }
    })));
    effect::set_value(d, e1, LOCATION_DECKSHF as i64);
    card::register_effect(d, c, e1, false);
    // Your opponent cannot target "Zerg" Spells/Traps you control with card effects
    let e2 = effect::create_effect(d, c);
    effect::set_type(d, e2, EFFECT_TYPE_FIELD);
    effect::set_property(d, e2, EFFECT_FLAG_IGNORE_IMMUNE, 0);
    effect::set_code(d, e2, EFFECT_CANNOT_BE_EFFECT_TARGET);
    effect::set_range(d, e2, LOCATION_MZONE);
    effect::set_target_range(d, e2, LOCATION_ONFIELD, 0);
    effect::set_target(d, e2, Some(effect_card_fn(|d, _e, c| card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_ZERG as u16]) && card::is_spell_trap(d, c))));
    effect::set_value_fn(d, e2, aux::tgoval());
    card::register_effect(d, c, e2, false);
    // Your opponent cannot target "Zerg" monsters this card points to with card effects
    let e3 = effect::clone(d, e2);
    effect::set_target_range(d, e3, LOCATION_MZONE, LOCATION_MZONE);
    effect::set_target(d, e3, Some(effect_card_fn(|d, e, c| card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_ZERG as u16]) && { let v1 = effect::get_handler(d, e).nil(); let v2 = card::get_linked_group(d, v1); group::is_contains(&v2, c) })));
    card::register_effect(d, c, e3, false);
    // If this card is Link Summoned: Activate 1 "Zerg Hatchery" or 1 "Zerg" Continuous Trap from your hand, Deck, or GY
    let e4 = effect::create_effect(d, c);
    effect::set_description(d, e4, aux::stringid(ID, 0));
    effect::set_category(d, e4, CATEGORY_LEAVE_GRAVE);
    effect::set_type(d, e4, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e4, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e4, EVENT_SPSUMMON_SUCCESS);
    effect::set_count_limit(d, e4, 1, ID, 0, 0);
    effect::set_condition(d, e4, Some(condition(|d, a| {
        let e = a.e;
        { let v1 = effect::get_handler(d, e).nil(); card::is_link_summoned(d, v1) }
    })));
    effect::set_target(d, e4, Some(cost_target(acttg)));
    effect::set_operation(d, e4, Some(operation(actop)));
    card::register_effect(d, c, e4, false);
    // (Quick Effect): Return 1 "Zerg" Fusion Monster you control to the Extra Deck.
    let e5 = effect::create_effect(d, c);
    effect::set_category(d, e5, CATEGORY_TOEXTRA);
    effect::set_type(d, e5, EFFECT_TYPE_QUICK_O);
    effect::set_code(d, e5, EVENT_FREE_CHAIN);
    effect::set_range(d, e5, LOCATION_MZONE);
    effect::set_count_limit(d, e5, 1, ID, 0, 0);
    effect::set_target(d, e5, Some(cost_target(returntg)));
    effect::set_operation(d, e5, Some(operation(returnop)));
    card::register_effect(d, c, e5, false);
    // If a "Larva Token" is Special Summoned to your field: Fusion Summon a "Zerg" Fusion Monster to a zone this card points to
    let e6 = effect::create_effect(d, c);
    effect::set_category(d, e6, CATEGORY_SPECIAL_SUMMON + CATEGORY_FUSION_SUMMON);
    effect::set_type(d, e6, EFFECT_TYPE_FIELD + EFFECT_TYPE_QUICK_O);
    effect::set_code(d, e6, EVENT_SPSUMMON_SUCCESS);
    effect::set_range(d, e6, LOCATION_MZONE);
    effect::set_count_limit(d, e6, 1, ID, 1, 0);
    effect::set_condition(d, e6, Some(condition(tkcon)));
    effect::set_target(d, e6, Some(cost_target(fustg)));
    effect::set_operation(d, e6, Some(operation(fusop)));
    card::register_effect(d, c, e6, false);
}
fn matfilter(d: &mut Duel, c: CardId, lc: Option<CardId>, sumtype: u64, tp: u8) -> bool {
    card::is_attribute_ctx(d, c, ATTRIBUTE_EARTH, lc, sumtype, Some(tp)) && card::is_race_ctx(d, c, RACE_INSECT, lc, sumtype, Some(tp))
}
fn lcheck(d: &mut Duel, g: &CardSet, _lc: CardId, _sumtype: u64, _tp: u8) -> bool {
    group::is_exists(d, g, &|d, c| card::is_set_card(d, c, &[SET_ZERG as u16]), 1, NO_EX)
}
fn returnfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_ZERG as u16]) && card::is_fusion_monster(d, c) && card::is_able_to_extra(d, c)
}
fn returntg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&returnfilter), tp, LOCATION_MZONE, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_TOEXTRA, None, 1, tp, LOCATION_MZONE as i32);
    true
}
fn returnop(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TODECK as u64);
    let g = duel::select_matching_card(d, tp, Some(&returnfilter), tp, LOCATION_MZONE, 0, 1, 1, false, NO_EX).nil();
    duel::send_to_deck(d, &g, None, SEQ_DECKSHUFFLE as i32, REASON_EFFECT, None);
}
fn zonemat(d: &mut Duel, mc: CardId, fc: CardId, mg: &CardSet, tp: u8, zone: u32) -> bool {
    duel::get_location_count_from_ex(d, tp, Some(tp), mc.into(), duel::ExtraCard::Card(fc), Some(zone)).0 > 0 && card::check_fusion_material(d, fc, Some(mg), Some(&CardSet::from_card(mc)), Some(tp as u64))
}
fn fusfilter(d: &mut Duel, fc: CardId, e: EffectId, tp: u8, mg: &CardSet, zone: u32) -> bool {
    if !(card::is_set_card(d, fc, &[SET_ZERG as u16]) && card::is_fusion_monster(d, fc) && card::is_can_be_special_summoned(d, fc, e, SUMMON_TYPE_FUSION, tp, false, false, None, None, None)) {
        return false;
    }
    if duel::get_location_count_from_ex(d, tp, Some(tp), NO_EX, duel::ExtraCard::Card(fc), Some(zone)).0 > 0 {
        return card::check_fusion_material(d, fc, Some(mg), None, Some(tp as u64));
    }
    group::is_exists(d, mg, &|d, c| zonemat(d, c, fc, mg, tp, zone), 1, NO_EX)
}
fn tkfilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    card::is_code(d, c, &[TOKEN_LARVA]) && card::is_controler(d, c, tp)
}
fn tkcon(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    let eg = a.eg.clone();
    group::is_exists(d, eg.as_ref().nil(), &|d, c| tkfilter(d, c, tp), 1, NO_EX)
}
fn fusmat(d: &mut Duel, c: CardId, e: EffectId) -> bool {
    card::is_location(d, c, LOCATION_MZONE) && !card::is_immune_to_effect(d, c, e)
}
fn fustg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let v1 = effect::get_handler(d, e).nil();
    let zone = card::get_linked_zone(d, v1, Some(tp)) & ZONES_MMZ;
    let v2 = duel::get_fusion_material(d, tp);
    let mg = group::filter(d, &v2, &|d, c| fusmat(d, c, e), NO_EX);
    if a.chk == Some(0) {
        return zone != 0 && duel::is_existing_matching_card(d, Some(&|d, c| fusfilter(d, c, e, tp, &mg, zone)), tp, LOCATION_EXTRA, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, LOCATION_EXTRA as i32);
    true
}
fn fusop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if !card::is_relate_to_effect(d, c, e) || !card::is_faceup(d, c) {
        return;
    }
    let zone = card::get_linked_zone(d, c, Some(tp)) & ZONES_MMZ;
    if zone == 0 {
        return;
    }
    let v1 = duel::get_fusion_material(d, tp);
    let mg = group::filter(d, &v1, &|d, c| fusmat(d, c, e), NO_EX);
    let fg = duel::get_matching_group(d, Some(&|d, c| fusfilter(d, c, e, tp, &mg, zone)), tp, LOCATION_EXTRA, 0, NO_EX);
    if fg.is_empty() {
        return;
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let v2 = group::select(d, &fg, tp, 1, 1, false, NO_EX).nil();
    let fc = group::get_first(d, &v2);
    let mut must = CardSet::new();
    if duel::get_location_count_from_ex(d, tp, Some(tp), NO_EX, fc.map_or(duel::ExtraCard::None, duel::ExtraCard::Card), Some(zone)).0 <= 0 {
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_FMATERIAL as u64);
        must = group::filter_select(d, &mg, tp, &|d, c| zonemat(d, c, fc.nil(), &mg, tp, zone), 1, 1, false, NO_EX).nil();
    }
    let mat = duel::select_fusion_material(d, tp, fc.nil(), &mg, Some(must.clone()), Some(tp as u64));
    card::set_material(d, fc.nil(), mat.clone());
    duel::send_to_grave(d, &mat, (REASON_EFFECT | REASON_MATERIAL) | REASON_FUSION, None, None);
    duel::break_effect(d);
    if duel::special_summon(d, fc.nil(), SUMMON_TYPE_FUSION, tp, tp, false, false, POS_FACEUP as u8, Some(zone)) > 0 {
        card::complete_procedure(d, fc.nil());
    }
}
fn actfilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    if !(card::is_code(d, c, &[CARD_HATCHERY]) || (card::is_set_card(d, c, &[SET_ZERG as u16]) && card::is_continuous_trap(d, c))) {
        return false;
    }
    let te = card::get_activate_effect(d, c).first().copied();
    if card::is_forbidden(d, c) || te.is_none() || !effect::is_activatable(d, te.nil(), tp, true, true) {
        return false;
    }
    if card::is_code(d, c, &[CARD_HATCHERY]) {
        return true;
    }
    duel::get_location_count(d, tp, LOCATION_SZONE as u8, None, None, None).0 > 0 && card::is_set_card(d, c, &[SET_ZERG as u16]) && card::is_continuous_trap(d, c) && card::check_unique_on_field(d, c, tp, None, None)
}
fn acttg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&|d, c| actfilter(d, c, tp)), tp, (LOCATION_HAND + LOCATION_DECK) + LOCATION_GRAVE, 0, 1, NO_EX);
    }
    duel::set_possible_operation_info(d, 0, CATEGORY_LEAVE_GRAVE, None, 1, tp, LOCATION_GRAVE as i32);
    true
}
fn actop(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TOFIELD as u64);
    let v1 = duel::select_matching_card(d, tp, Some(&|d, c| actfilter(d, c, tp)), tp, (LOCATION_HAND + LOCATION_DECK) + LOCATION_GRAVE, 0, 1, 1, false, NO_EX).nil();
    let sc = group::get_first(d, &v1);
    if sc.is_none() {
        return;
    }
    if card::is_field_spell(d, sc.nil()) {
        duel::activate_field_spell(d, sc, a, None);
    } else {
        if duel::move_to_field(d, sc.nil(), tp, tp, LOCATION_SZONE as u16, POS_FACEUP as u8, true, None) {
            let v2 = card::get_activate_effect(d, sc.nil()).first().copied().nil();
            effect::use_count_limit(d, v2, tp, 1, false);
        }
    }
}
