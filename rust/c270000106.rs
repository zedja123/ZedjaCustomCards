//! Wiccanthrope Reason
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000106;
const SET_WICCANTHROPE: u32 = 0xe01;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[ID], listed_series: &[SET_WICCANTHROPE], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // Target up to 2 monsters you control; immediately after this effect resolves, Xyz Summon 1 "Wiccanthrope" Xyz Monster using only those monsters as material
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e1, EFFECT_TYPE_ACTIVATE);
    effect::set_property(d, e1, EFFECT_FLAG_CARD_TARGET, 0);
    effect::set_code(d, e1, EVENT_FREE_CHAIN);
    effect::set_hint_timing(d, e1, 0, Some(TIMINGS_CHECK_MONSTER_E));
    effect::set_count_limit(d, e1, 1, ID, 0, 0);
    effect::set_target(d, e1, Some(cost_target(target)));
    effect::set_operation(d, e1, Some(operation(activate)));
    card::register_effect(d, c, e1, false);
    // If this card is banished: You can add 1 "Wiccanthrope" Spell from your Deck to your hand, except "Wiccanthrope Reason"
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_TOHAND + CATEGORY_SEARCH);
    effect::set_type(d, e2, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e2, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e2, EVENT_REMOVE);
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_target(d, e2, Some(cost_target(thtg)));
    effect::set_operation(d, e2, Some(operation(thop)));
    card::register_effect(d, c, e2, false);
}
fn matfilter(d: &mut Duel, c: CardId, e: EffectId) -> bool {
    card::is_faceup(d, c) && card::is_can_be_effect_target(d, c, Some(e))
}
fn xyzfilter(d: &mut Duel, c: CardId, tp: u8, mg: &CardSet) -> bool {
    card::is_set_card(d, c, &[SET_WICCANTHROPE as u16]) && card::is_type(d, c, TYPE_XYZ) && card::is_xyz_summonable(d, c, None, Some(mg.clone()), mg.len() as u16, mg.len() as u16) && duel::get_location_count_from_ex(d, tp, Some(tp), mg.into(), duel::ExtraCard::Card(c), None).0 > 0
}
fn rescon(d: &mut Duel, sg: &CardSet, _e: EffectId, tp: u8, _mg: &CardSet) -> bool {
    duel::is_existing_matching_card(d, Some(&|d, c| xyzfilter(d, c, tp, sg)), tp, LOCATION_EXTRA, 0, 1, NO_EX)
}
fn target(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    if a.chkc().is_some() {
        return false;
    }
    let mg = duel::get_matching_group(d, Some(&|d, c| matfilter(d, c, e)), tp, LOCATION_MZONE, 0, NO_EX);
    if a.chk == Some(0) {
        return matches!(aux::select_unselect_group(d, &mg, Some(e), tp, Some(1), Some(2), Some(&|d, sg, e, tp, mg, _| (rescon(d, sg, e.nil(), tp, mg), false)), 0, 0, None, None, None, false), Err(true));
    }
    let tg = aux::select_unselect_group(d, &mg, Some(e), tp, Some(1), Some(2), Some(&|d, sg, e, tp, mg, _| (rescon(d, sg, e.nil(), tp, mg), false)), 1, tp, Some(HINTMSG_XMATERIAL as u64), Some(&|d, sg, e, tp, mg, _| (rescon(d, sg, e.nil(), tp, mg), false)), None, false).unwrap_or_default();
    duel::set_target_card(d, &tg);
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, LOCATION_EXTRA as i32);
    true
}
fn activate(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let v1 = duel::get_target_cards(d, e).nil();
    let mg = group::filter(d, &v1, &|d, c| card::is_faceup(d, c) && card::is_controler(d, c, tp), NO_EX);
    if mg.is_empty() {
        return;
    }
    let xg = duel::get_matching_group(d, Some(&|d, c| xyzfilter(d, c, tp, &mg)), tp, LOCATION_EXTRA, 0, NO_EX);
    if xg.is_empty() {
        return;
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let v2 = group::select(d, &xg, tp, 1, 1, false, NO_EX).nil();
    let sc = group::get_first(d, &v2);
    duel::xyz_summon(d, tp, sc.nil(), None, Some(mg.clone()), mg.len() as u16, mg.len() as u16);
}
fn thfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_WICCANTHROPE as u16]) && card::is_spell(d, c) && !card::is_code(d, c, &[ID]) && card::is_able_to_hand(d, c, None)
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
