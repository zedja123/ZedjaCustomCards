//! Ashens Ruler - Sulyvahn
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000207;
const SET_ASHENS: u32 = 0xe02;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[ID], listed_series: &[SET_ASHENS], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // "Ashens" cards you control cannot be destroyed by card effects
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_FIELD);
    effect::set_code(d, e1, EFFECT_INDESTRUCTABLE_EFFECT);
    effect::set_range(d, e1, LOCATION_MZONE);
    effect::set_target_range(d, e1, LOCATION_ONFIELD, 0);
    effect::set_target(d, e1, Some(effect_card_fn(|d, _e, c| card::is_set_card(d, c, &[SET_ASHENS as u16]))));
    effect::set_value(d, e1, 1);
    card::register_effect(d, c, e1, false);
    // If you control no monsters, or only Zombie monsters: You can discard this card; Special Summon 1 "Ashens" monster from your Deck or GY, except "Ashens Ruler - Sulyvahn", and if you do, you cannot Special Summon for the rest of this turn, except Zombie monsters
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 0));
    effect::set_category(d, e2, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e2, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e2, LOCATION_HAND);
    effect::set_count_limit(d, e2, 1, ID, 0, 0);
    effect::set_condition(d, e2, Some(condition(spcon)));
    effect::set_cost(d, e2, Some(cost::self_discard()));
    effect::set_target(d, e2, Some(cost_target(sptg)));
    effect::set_operation(d, e2, Some(operation(spop)));
    card::register_effect(d, c, e2, false);
    // If a Zombie monster or "Ashens" card you control would be sent to the GY or banished by an opponent's card effect, you can send this card to the GY instead
    let e3 = effect::create_effect(d, c);
    effect::set_type(d, e3, EFFECT_TYPE_CONTINUOUS + EFFECT_TYPE_FIELD);
    effect::set_code(d, e3, EFFECT_SEND_REPLACE);
    effect::set_range(d, e3, LOCATION_MZONE);
    effect::set_count_limit(d, e3, 1, ID, 1, 0);
    effect::set_target(d, e3, Some(cost_target(reptg)));
    effect::set_value_fn(d, e3, effect_card_fn(repval));
    effect::set_operation(d, e3, Some(operation(repop)));
    card::register_effect(d, c, e3, false);
}
fn nonzombiefilter(d: &mut Duel, c: CardId) -> bool {
    card::is_facedown(d, c) || !card::is_race(d, c, RACE_ZOMBIE)
}
fn spcon(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    !duel::is_existing_matching_card(d, Some(&nonzombiefilter), tp, LOCATION_MZONE, 0, 1, NO_EX)
}
fn spfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8) -> bool {
    card::is_set_card(d, c, &[SET_ASHENS as u16]) && !card::is_code(d, c, &[ID]) && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None)
}
fn sptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && duel::is_existing_matching_card(d, Some(&|d, c| spfilter(d, c, e, tp)), tp, LOCATION_DECK | LOCATION_GRAVE, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, (LOCATION_DECK | LOCATION_GRAVE) as i32);
    true
}
fn spop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    if duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 <= 0 {
        return;
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let g = duel::select_matching_card(d, tp, Some(&aux::necro_valley_filter(|d, c| spfilter(d, c, e, tp))), tp, LOCATION_DECK | LOCATION_GRAVE, 0, 1, 1, false, NO_EX).nil();
    if !g.is_empty() && duel::special_summon(d, &g, 0, tp, tp, false, false, POS_FACEUP as u8, None) > 0 {
        // And if you do, you cannot Special Summon for the rest of this turn, except Zombie monsters
        let v1 = effect::get_handler(d, e);
        let e1 = effect::create_effect(d, v1.nil());
        effect::set_description(d, e1, aux::stringid(ID, 2));
        effect::set_type(d, e1, EFFECT_TYPE_FIELD);
        effect::set_property(d, e1, EFFECT_FLAG_PLAYER_TARGET + EFFECT_FLAG_CLIENT_HINT, 0);
        effect::set_code(d, e1, EFFECT_CANNOT_SPECIAL_SUMMON);
        effect::set_target_range(d, e1, 1, 0);
        effect::set_target(d, e1, Some(effect_card_fn(|d, _e, c| !card::is_race(d, c, RACE_ZOMBIE))));
        effect::set_reset(d, e1, RESET_PHASE | PHASE_END, 1);
        duel::register_effect(d, e1, tp);
        // Clock Lizard check
        let v2 = effect::get_handler(d, e);
        aux::add_temp_lizard_check(d, v2.nil(), tp, Some(effect_card_fn(|d, _e, c| !card::is_original_race(d, c, RACE_ZOMBIE))), None, None, None, None);
    }
}
fn repfilter(d: &mut Duel, c: CardId, tp: u8, rc: CardId) -> bool {
    c != rc && card::is_controler(d, c, tp) && card::is_on_field(d, c) && card::is_faceup(d, c) && ((card::is_monster(d, c) && card::is_race(d, c, RACE_ZOMBIE)) || card::is_set_card(d, c, &[SET_ASHENS as u16])) && card::is_reason(d, c, REASON_EFFECT) && card::get_reason_player(d, c) == (1 - tp) && !card::is_reason(d, c, REASON_REPLACE) && ((card::get_destination(d, c) & ((LOCATION_GRAVE | LOCATION_REMOVED)))) != 0
}
fn reptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let eg = a.eg.clone();
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return card::is_able_to_grave(d, c, None) && !card::is_status(d, c, STATUS_DESTROY_CONFIRMED) && group::is_exists(d, eg.as_ref().nil(), &|d, x| repfilter(d, x, tp, c), 1, NO_EX);
    }
    duel::select_effect_yes_no(d, tp, c, Some(aux::stringid(ID, 1)))
}
fn repval(d: &mut Duel, e: EffectId, c: CardId) -> bool {
    let v1 = effect::get_handler_player(d, e);
    let v2 = effect::get_handler(d, e);
    repfilter(d, c, v1, v2.nil())
}
fn repop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    duel::hint(d, HINT_CARD as u8, 0, ID as u64);
    let v1 = effect::get_handler(d, e);
    duel::send_to_grave(d, v1.nil(), REASON_EFFECT | REASON_REPLACE, None, None);
}
