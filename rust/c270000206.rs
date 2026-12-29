//! Ashens Ruler - Artorias
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000206;
const SET_ASHENS: u32 = 0xe02;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_ASHENS], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // If you control no monsters, or if all monsters in your GY are Zombie monsters (min. 1), you can Special Summon this card (from your hand)
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_type(d, e1, EFFECT_TYPE_FIELD);
    effect::set_property(d, e1, EFFECT_FLAG_UNCOPYABLE, 0);
    effect::set_code(d, e1, EFFECT_SPSUMMON_PROC);
    effect::set_range(d, e1, LOCATION_HAND);
    effect::set_count_limit(d, e1, 1, ID, 0, EFFECT_COUNT_CODE_OATH as u8);
    effect::set_condition(d, e1, Some(lua_fn(spproccon)));
    card::register_effect(d, c, e1, false);
    // If this card is Summoned: You can send 1 Zombie monster from your Deck to the GY, and if you do, you can place 1 "Ashens" monster from your Deck face-up in your Spell & Trap Zone as a Continuous Spell
    let e2a = effect::create_effect(d, c);
    effect::set_description(d, e2a, aux::stringid(ID, 1));
    effect::set_category(d, e2a, CATEGORY_TOGRAVE);
    effect::set_type(d, e2a, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e2a, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e2a, EVENT_SUMMON_SUCCESS);
    effect::set_count_limit(d, e2a, 1, ID, 1, 0);
    effect::set_target(d, e2a, Some(cost_target(tgtg)));
    effect::set_operation(d, e2a, Some(operation(tgop)));
    card::register_effect(d, c, e2a, false);
    let e2b = effect::clone(d, e2a);
    effect::set_code(d, e2b, EVENT_FLIP_SUMMON_SUCCESS);
    card::register_effect(d, c, e2b, false);
    let e2c = effect::clone(d, e2a);
    effect::set_code(d, e2c, EVENT_SPSUMMON_SUCCESS);
    card::register_effect(d, c, e2c, false);
}
fn spproccon(d: &mut Duel, a: Args) -> bool {
    let c = a.card(1);
    if c.is_none() {
        return true;
    }
    let tp = card::get_controler(d, c.nil());
    if duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 <= 0 {
        return false;
    }
    if duel::get_field_group_count(d, tp, LOCATION_MZONE, 0) == 0 {
        return true;
    }
    let g = duel::get_matching_group(d, Some(&|d, c| card::is_monster(d, c)), tp, LOCATION_GRAVE, 0, NO_EX);
    !g.is_empty() && group::filter_count(d, &g, &|d, c| card::is_race(d, c, RACE_ZOMBIE), NO_EX) == g.len()
}
fn tgfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_race(d, c, RACE_ZOMBIE) && card::is_able_to_grave(d, c, None)
}
fn plfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_ASHENS as u16]) && card::is_monster(d, c) && !card::is_forbidden(d, c)
}
fn tgtg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&tgfilter), tp, LOCATION_DECK, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_TOGRAVE, None, 1, tp, LOCATION_DECK as i32);
    true
}
fn tgop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TOGRAVE as u64);
    let g = duel::select_matching_card(d, tp, Some(&tgfilter), tp, LOCATION_DECK, 0, 1, 1, false, NO_EX).nil();
    if !(!g.is_empty() && duel::send_to_grave(d, &g, REASON_EFFECT, None, None) > 0 && { let v1 = group::get_first(d, &g).nil(); card::is_location(d, v1, LOCATION_GRAVE) }) {
        return;
    }
    // And if you do, you can place 1 "Ashens" monster from your Deck face-up in your Spell & Trap Zone as a Continuous Spell
    if duel::get_location_count(d, tp, LOCATION_SZONE as u8, None, None, None).0 > 0 && duel::is_existing_matching_card(d, Some(&plfilter), tp, LOCATION_DECK, 0, 1, NO_EX) && duel::select_yes_no(d, tp, aux::stringid(ID, 2)) {
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TOFIELD as u64);
        let v2 = duel::select_matching_card(d, tp, Some(&plfilter), tp, LOCATION_DECK, 0, 1, 1, false, NO_EX).nil();
        let tc = group::get_first(d, &v2);
        if tc.is_some() && duel::move_to_field(d, tc.nil(), tp, tp, LOCATION_SZONE as u16, POS_FACEUP as u8, true, None) {
            let v3 = effect::get_handler(d, e);
            let e1 = effect::create_effect(d, v3.nil());
            effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
            effect::set_property(d, e1, EFFECT_FLAG_CANNOT_DISABLE, 0);
            effect::set_code(d, e1, EFFECT_CHANGE_TYPE);
            effect::set_value(d, e1, (TYPE_SPELL | TYPE_CONTINUOUS) as i64);
            effect::set_reset(d, e1, ((RESET_EVENT | RESETS_STANDARD)) & !RESET_TURN_SET, 1);
            card::register_effect(d, tc.nil(), e1, false);
        }
    }
}
