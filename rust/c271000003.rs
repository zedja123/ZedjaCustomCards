//! Sanctfire Garunix, Tayan of the Fire Kings
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 271000003;
const CARD_GARUNIX_ETERNITY: u32 = 64182380;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[CARD_GARUNIX_ETERNITY], listed_series: &[SET_FIRE_KING], material_setcode: &[SET_FIRE_KING], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    // Synchro Summon procedure: 1 "Fire King" Tuner + 1+ non-Tuner "Fire King" monsters
    synchro::add_procedure(d, c, Some(mat_filter(|d, c, sc, st, tp| card::is_set_card_ctx(d, c, &[SET_FIRE_KING as u16], sc, st, Some(tp)))), 1, 1, Some(synchro::non_tuner_ex(|d, c, sc, st, tp| card::is_set_card_ctx(d, c, &[SET_FIRE_KING as u16], sc, st, Some(tp)))), 1, 99, None, None, None, None, None);
    // If this card is Synchro Summoned: You can destroy all face-up cards your opponent controls
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_DESTROY);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e1, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e1, EVENT_SPSUMMON_SUCCESS);
    effect::set_condition(d, e1, Some(condition(|d, a| {
        let e = a.e;
        { let v1 = effect::get_handler(d, e).nil(); card::is_synchro_summoned(d, v1) }
    })));
    effect::set_target(d, e1, Some(cost_target(destg)));
    effect::set_operation(d, e1, Some(operation(desop)));
    card::register_effect(d, c, e1, false);
    // Once per turn, when your opponent activates a card or effect (Quick Effect): You can negate that effect, and if you do, apply 1 of these effects
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, (CATEGORY_DISABLE + CATEGORY_DESTROY) + CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e2, EFFECT_TYPE_QUICK_O);
    effect::set_property(d, e2, EFFECT_FLAG_DAMAGE_STEP + EFFECT_FLAG_DAMAGE_CAL, 0);
    effect::set_code(d, e2, EVENT_CHAINING);
    effect::set_range(d, e2, LOCATION_MZONE);
    effect::set_count_limit(d, e2, 1, 0, 0, 0);
    effect::set_condition(d, e2, Some(condition(discon)));
    effect::set_target(d, e2, Some(cost_target(distg)));
    effect::set_operation(d, e2, Some(operation(disop)));
    card::register_effect(d, c, e2, false);
    // If this Synchro Summoned card is destroyed: You can Special Summon 1 "Garunix Eternity, Hyang of the Fire Kings" from your Extra Deck, ignoring its Summoning conditions, and if you do, attach this card from your GY to it as material
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 4));
    effect::set_category(d, e3, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e3, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e3, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e3, EVENT_DESTROYED);
    effect::set_condition(d, e3, Some(condition(spcon)));
    effect::set_target(d, e3, Some(cost_target(exsptg)));
    effect::set_operation(d, e3, Some(operation(exspop)));
    card::register_effect(d, c, e3, false);
}
fn destg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&|d, c| card::is_faceup(d, c)), tp, 0, LOCATION_ONFIELD, 1, NO_EX);
    }
    let g = duel::get_matching_group(d, Some(&|d, c| card::is_faceup(d, c)), tp, 0, LOCATION_ONFIELD, NO_EX);
    duel::set_operation_info(d, 0, CATEGORY_DESTROY, Some(g.clone()), g.len() as u8, 0, 0);
    true
}
fn desop(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    let g = duel::get_matching_group(d, Some(&|d, c| card::is_faceup(d, c)), tp, 0, LOCATION_ONFIELD, NO_EX);
    if !g.is_empty() {
        duel::destroy(d, &g, REASON_EFFECT, None, None);
    }
}
fn discon(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let ev = a.ev;
    let rp = a.rp;
    rp == (1 - tp) && { let v1 = effect::get_handler(d, e).nil(); !card::is_status(d, v1, STATUS_BATTLE_DESTROYED) } && duel::is_chain_disablable(d, ev as u8)
}
fn distg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    let eg = a.eg.clone();
    if a.chk == Some(0) {
        return true;
    }
    duel::set_operation_info(d, 0, CATEGORY_DISABLE, eg.clone(), 1, 0, 0);
    duel::set_possible_operation_info(d, 0, CATEGORY_DESTROY, None, 1, tp, ((LOCATION_HAND | LOCATION_DECK) | LOCATION_MZONE) as i32);
    duel::set_possible_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, (LOCATION_DECK | LOCATION_GRAVE) as i32);
    true
}
fn desfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_monster(d, c) && card::is_attribute(d, c, ATTRIBUTE_FIRE) && (card::is_faceup(d, c) || !card::is_location(d, c, LOCATION_MZONE))
}
fn spfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8) -> bool {
    card::is_set_card(d, c, &[SET_FIRE_KING as u16]) && card::is_monster(d, c) && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None) && { let v1 = card::get_race(d, c); !(duel::is_existing_matching_card(d, Some(&aux::faceup_filter(|d, x| card::is_race(d, x, v1))), tp, LOCATION_MZONE, 0, 1, NO_EX)) }
}
fn disop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let ev = a.ev;
    if !duel::negate_effect(d, ev as u8) {
        return;
    }
    let b1 = duel::is_existing_matching_card(d, Some(&desfilter), tp, (LOCATION_HAND | LOCATION_DECK) | LOCATION_MZONE, 0, 1, NO_EX);
    let b2 = duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && duel::is_existing_matching_card(d, Some(&aux::necro_valley_filter(|d, c| spfilter(d, c, e, tp))), tp, LOCATION_DECK | LOCATION_GRAVE, 0, 1, NO_EX);
    if !(b1 || b2) {
        return;
    }
    let op = duel::select_effect(d, tp, &[(b1, aux::stringid(ID, 2)), (b2, aux::stringid(ID, 3))]);
    if op == Some(1) {
        // Destroy 1 FIRE monster in your hand, Deck, or field
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_DESTROY as u64);
        let g = duel::select_matching_card(d, tp, Some(&desfilter), tp, (LOCATION_HAND | LOCATION_DECK) | LOCATION_MZONE, 0, 1, 1, false, NO_EX).nil();
        if !g.is_empty() {
            let v1 = group::get_first(d, &g).nil();
            if card::is_on_field(d, v1) {
                duel::hint_selection(d, &g, true);
            }
            duel::destroy(d, &g, REASON_EFFECT, None, None);
        }
    } else {
        // Special Summon 1 "Fire King" monster from your Deck or GY, with a different Type from the monsters you control
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
        let g = duel::select_matching_card(d, tp, Some(&aux::necro_valley_filter(|d, c| spfilter(d, c, e, tp))), tp, LOCATION_DECK | LOCATION_GRAVE, 0, 1, 1, false, NO_EX).nil();
        if !g.is_empty() {
            duel::special_summon(d, &g, 0, tp, tp, false, false, POS_FACEUP as u8, None);
        }
    }
}
fn spcon(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let c = effect::get_handler(d, e).nil();
    card::is_previous_location(d, c, LOCATION_MZONE) && card::is_synchro_summoned(d, c)
}
fn exspfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8) -> bool {
    card::is_code(d, c, &[CARD_GARUNIX_ETERNITY]) && card::is_can_be_special_summoned(d, c, e, 0, tp, true, false, None, None, None) && duel::get_location_count_from_ex(d, tp, Some(tp), NO_EX, duel::ExtraCard::Card(c), None).0 > 0
}
fn exsptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&|d, c| exspfilter(d, c, e, tp)), tp, LOCATION_EXTRA, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, LOCATION_EXTRA as i32);
    true
}
fn exspop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let v1 = duel::select_matching_card(d, tp, Some(&|d, c| exspfilter(d, c, e, tp)), tp, LOCATION_EXTRA, 0, 1, 1, false, NO_EX).nil();
    let sc = group::get_first(d, &v1);
    if sc.is_some() && duel::special_summon(d, sc.nil(), 0, tp, tp, true, false, POS_FACEUP as u8, None) > 0 && card::is_relate_to_effect(d, c, e) && card::is_location(d, c, LOCATION_GRAVE) {
        duel::overlay(d, sc.nil(), c, false);
    }
}
