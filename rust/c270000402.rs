//! Build Rider - Kiryu
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000402;
const SET_BUILD_RIDER: u32 = 0x1e04;
const SET_BUILD_DRIVER: u32 = 0x2e04;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_BUILD_RIDER, SET_BUILD_DRIVER], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // If you control no other monsters, this card can be treated as 2 materials for the Link Summon of a "Build Rider" monster
    let e0 = effect::create_effect(d, c);
    effect::set_description(d, e0, aux::stringid(ID, 0));
    effect::set_type(d, e0, EFFECT_TYPE_FIELD);
    effect::set_property(d, e0, EFFECT_FLAG_UNCOPYABLE + EFFECT_FLAG_IGNORE_IMMUNE, 0);
    effect::set_code(d, e0, EFFECT_SPSUMMON_PROC);
    effect::set_range(d, e0, LOCATION_EXTRA);
    effect::set_condition(d, e0, Some(lua_fn(linkcon)));
    effect::set_target(d, e0, Some(lua_fn(linktg)));
    effect::set_operation(d, e0, Some(lua_fn(linkop)));
    effect::set_value(d, e0, SUMMON_TYPE_LINK as i64);
    let e0a = effect::create_effect(d, c);
    effect::set_type(d, e0a, EFFECT_TYPE_FIELD + EFFECT_TYPE_GRANT);
    effect::set_range(d, e0a, LOCATION_MZONE);
    effect::set_target_range(d, e0a, LOCATION_EXTRA, 0);
    effect::set_target(d, e0a, Some(effect_card_fn(|d, _e, c| card::is_set_card(d, c, &[SET_BUILD_RIDER as u16]) && card::is_link_monster(d, c) && card::is_link(d, c, &[2]))));
    effect::set_label_object(d, e0a, Value::Effect(e0));
    card::register_effect(d, c, e0a, false);
    // If this card is Normal or Special Summoned: You can add 1 "Build Driver" Spell/Trap from your Deck to your hand
    let e1a = effect::create_effect(d, c);
    effect::set_description(d, e1a, aux::stringid(ID, 1));
    effect::set_category(d, e1a, CATEGORY_TOHAND + CATEGORY_SEARCH);
    effect::set_type(d, e1a, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e1a, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e1a, EVENT_SUMMON_SUCCESS);
    effect::set_count_limit(d, e1a, 1, ID, 0, 0);
    effect::set_target(d, e1a, Some(cost_target(thtg)));
    effect::set_operation(d, e1a, Some(operation(thop)));
    card::register_effect(d, c, e1a, false);
    let e1b = effect::clone(d, e1a);
    effect::set_code(d, e1b, EVENT_SPSUMMON_SUCCESS);
    card::register_effect(d, c, e1b, false);
    // If a "Build Rider" Link Monster you control leaves the field by battle or card effect: You can Special Summon this card from your GY, but banish it when it leaves the field
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 2));
    effect::set_category(d, e2, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e2, EFFECT_TYPE_FIELD + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e2, EFFECT_FLAG_DAMAGE_STEP + EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e2, EVENT_LEAVE_FIELD);
    effect::set_range(d, e2, LOCATION_GRAVE);
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_condition(d, e2, Some(condition(selfspcon)));
    effect::set_target(d, e2, Some(cost_target(selfsptg)));
    effect::set_operation(d, e2, Some(operation(selfspop)));
    card::register_effect(d, c, e2, false);
}
fn solokiryu(d: &mut Duel, tp: u8) -> Option<CardId> {
    let g = duel::get_field_group(d, tp, LOCATION_MZONE, 0);
    let mc = group::get_first(d, &g);
    if g.len() == 1 && card::is_faceup(d, mc.nil()) && card::is_code(d, mc.nil(), &[ID]) {
        return mc;
    }
    None
}
fn linkcon(d: &mut Duel, a: Args) -> bool {
    let c = a.card(1);
    let must = a.v(2).as_group().cloned();
    let g = a.v(3).as_group().cloned();
    if c.is_none() {
        return true;
    }
    let tp = card::get_controler(d, c.nil());
    let mc = solokiryu(d, tp);
    if mc.is_none() {
        return false;
    }
    if let Some(must) = must {
        if must.len() > 1 || !group::is_contains(&must, mc.nil()) {
            return false;
        }
    }
    if let Some(g) = g {
        if !group::is_contains(&g, mc.nil()) {
            return false;
        }
    }
    card::is_can_be_link_material(d, mc.nil(), c, Some(tp)) && card::is_set_card_ctx(d, mc.nil(), &[SET_BUILD_RIDER as u16], c, SUMMON_TYPE_LINK as u64, Some(tp)) && duel::get_location_count_from_ex(d, tp, Some(tp), mc.into(), c.map_or(duel::ExtraCard::None, duel::ExtraCard::Card), None).0 > 0
}
fn linktg(d: &mut Duel, a: Args) -> bool {
    let e = a.e(0);
    let tp = a.p(1);
    let mc = solokiryu(d, tp);
    if mc.is_none() {
        return false;
    }
    let mg = CardSet::from_card(mc.nil());
    effect::set_label_object(d, e, Value::Group(mg.clone()));
    true
}
fn linkop(d: &mut Duel, a: Args) {
    let e = a.e(0);
    let c = a.c(8);
    let mg = effect::get_label_object(d, e).as_group().cloned();
    card::set_material(d, c, mg.clone().nil());
    duel::send_to_grave(d, mg.clone().nil(), REASON_MATERIAL | REASON_LINK, None, None);
}
fn thfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_BUILD_DRIVER as u16]) && card::is_spell_trap(d, c) && card::is_able_to_hand(d, c, None)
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
fn cfilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    card::is_previous_controler(d, c, tp) && card::is_previous_location(d, c, LOCATION_MZONE) && card::is_previous_position(d, c, POS_FACEUP) && card::is_previous_set_card(d, c, &[SET_BUILD_RIDER as u16]) && ((card::get_previous_type_on_field(d, c) & TYPE_LINK)) != 0 && card::is_reason(d, c, REASON_BATTLE | REASON_EFFECT)
}
fn selfspcon(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let eg = a.eg.clone();
    let v1 = effect::get_handler(d, e);
    !group::is_contains(eg.as_ref().nil(), v1.nil()) && group::is_exists(d, eg.as_ref().nil(), &|d, c| cfilter(d, c, tp), 1, NO_EX)
}
fn selfsptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None);
    }
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, Some(c.into()), 1, 0, 0);
    true
}
fn selfspop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if card::is_relate_to_effect(d, c, e) && duel::special_summon(d, c, 0, tp, tp, false, false, POS_FACEUP as u8, None) > 0 {
        // Banish it when it leaves the field
        let e1 = effect::create_effect(d, c);
        effect::set_description(d, e1, 3300);
        effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
        effect::set_property(d, e1, EFFECT_FLAG_CANNOT_DISABLE + EFFECT_FLAG_CLIENT_HINT, 0);
        effect::set_code(d, e1, EFFECT_LEAVE_FIELD_REDIRECT);
        effect::set_value(d, e1, LOCATION_REMOVED as i64);
        effect::set_reset(d, e1, RESET_EVENT | RESETS_REDIRECT, 1);
        card::register_effect(d, c, e1, true);
    }
}
