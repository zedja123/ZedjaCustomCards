//! Build Rider - Misora
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000404;
const SET_BUILD_RIDER: u32 = 0x1e04;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_BUILD_RIDER], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // If you control only "Build Rider" monsters, you can Special Summon this card (from your hand)
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_type(d, e1, EFFECT_TYPE_FIELD);
    effect::set_property(d, e1, EFFECT_FLAG_UNCOPYABLE, 0);
    effect::set_code(d, e1, EFFECT_SPSUMMON_PROC);
    effect::set_range(d, e1, LOCATION_HAND);
    effect::set_count_limit(d, e1, 1, ID, 0, EFFECT_COUNT_CODE_OATH as u8);
    effect::set_condition(d, e1, Some(lua_fn(spproccon)));
    card::register_effect(d, c, e1, false);
    // You can target 1 of your banished "Build Rider" monsters and 1 card in your opponent's GY; banish this card from your GY and that card in your opponent's GY, and if you do, Special Summon that "Build Rider" monster, but negate its effects
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_REMOVE + CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e2, EFFECT_TYPE_IGNITION);
    effect::set_property(d, e2, EFFECT_FLAG_CARD_TARGET, 0);
    effect::set_range(d, e2, LOCATION_GRAVE);
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_target(d, e2, Some(cost_target(sptg)));
    effect::set_operation(d, e2, Some(operation(spop)));
    card::register_effect(d, c, e2, false);
}
fn nonriderfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_facedown(d, c) || !card::is_set_card(d, c, &[SET_BUILD_RIDER as u16])
}
fn spproccon(d: &mut Duel, a: Args) -> bool {
    let c = a.card(1);
    if c.is_none() {
        return true;
    }
    let tp = card::get_controler(d, c.nil());
    duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && duel::get_field_group_count(d, tp, LOCATION_MZONE, 0) > 0 && !duel::is_existing_matching_card(d, Some(&nonriderfilter), tp, LOCATION_MZONE, 0, 1, NO_EX)
}
fn spfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_BUILD_RIDER as u16]) && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None)
}
fn sptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if a.chkc().is_some() {
        return false;
    }
    if a.chk == Some(0) {
        return card::is_able_to_remove(d, c, None, None, None) && duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && duel::is_existing_target(d, Some(&|d, c| spfilter(d, c, e, tp)), tp, LOCATION_REMOVED, 0, 1, NO_EX) && duel::is_existing_target(d, Some(&|d, c| card::is_able_to_remove(d, c, None, None, None)), tp, 0, LOCATION_GRAVE, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let v1 = duel::select_target(d, tp, Some(&|d, c| spfilter(d, c, e, tp)), tp, LOCATION_REMOVED, 0, 1, 1, false, NO_EX).nil();
    let sc = group::get_first(d, &v1);
    effect::set_label_object(d, e, sc.into());
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_REMOVE as u64);
    let v2 = duel::select_target(d, tp, Some(&|d, c| card::is_able_to_remove(d, c, None, None, None)), tp, 0, LOCATION_GRAVE, 1, 1, false, NO_EX).nil();
    let rc = group::get_first(d, &v2);
    duel::set_operation_info(d, 0, CATEGORY_REMOVE, Some(CardSet::from_iter([c, rc.nil()])), 2, 0, 0);
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, sc.map(CardSet::from_card), 1, 0, 0);
    true
}
fn spop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let c = effect::get_handler(d, e).nil();
    let sc = effect::get_label_object(d, e).as_card();
    let tg = duel::get_target_cards(d, e);
    let tp = a.tp;
    let rest = group::difference(&tg.nil(), &CardSet::from_card(sc.nil()));
    let rc = group::get_first(d, &rest);
    let Some(rc) = rc else {
        return;
    };
    if !(card::is_relate_to_effect(d, c, e) && card::is_relate_to_effect(d, rc, e)) {
        return;
    }
    if duel::remove(d, CardSet::from_iter([c, rc]), POS_FACEUP as u8, REASON_EFFECT, None, None) == 2 {
        if let Some(sc) = sc {
            if card::is_relate_to_effect(d, sc, e) && duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0 > 0 && duel::special_summon_step(d, sc, 0, tp, tp, false, false, POS_FACEUP as u8, None) {
                // Negate its effects
                card::negate_effects(d, sc, c, None, false, None);
            }
        }
    }
    duel::special_summon_complete(d);
}
