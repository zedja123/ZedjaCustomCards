//! Lavoisier Rutherford
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000314;
const SET_LAVOISIER: u32 = 0xe03;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_LAVOISIER], pendulum_level: Some(8), ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    // Xyz Summon procedure: 3 Level 8 monsters, or 1 "Lavoisier" Link Monster you control (once per turn)
    xyz::add_procedure(d, c, None, Some(8), 3, Some(xyz::alter_filter(ovfilter)), Some(aux::stringid(ID, 0)), Some(xyz::MaxCt::N(3)), Some(lua_fn(xyzop)), false, None);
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
    // Once per turn: You can shuffle this card into the Extra Deck, and if you do, Special Summon 1 "Lavoisier" monster from your face-up Extra Deck
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_TODECK + CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e2, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e2, LOCATION_PZONE);
    effect::set_count_limit(d, e2, 1, 0, 0, 0);
    effect::set_target(d, e2, Some(cost_target(exsptg)));
    effect::set_operation(d, e2, Some(operation(exspop)));
    card::register_effect(d, c, e2, false);
    // You can detach 1 material from this card; place 1 "Lavoisier" Pendulum Monster from your Deck in your Pendulum Zone
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 2));
    effect::set_type(d, e3, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e3, LOCATION_MZONE);
    effect::set_count_limit(d, e3, 1, ID, 0, 0);
    effect::set_cost(d, e3, Some(cost::detach_from_self(cost::Count::N(1), None, None)));
    effect::set_target(d, e3, Some(cost_target(pltg)));
    effect::set_operation(d, e3, Some(operation(plop)));
    card::register_effect(d, c, e3, false);
    // You can destroy this card, and if you do, Special Summon as many of the monsters used as material for its Xyz Summon as possible from your GY and/or banishment
    let e4 = effect::create_effect(d, c);
    effect::set_description(d, e4, aux::stringid(ID, 3));
    effect::set_category(d, e4, CATEGORY_DESTROY + CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e4, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e4, LOCATION_MZONE);
    effect::set_count_limit(d, e4, 1, ID, 1, 0);
    effect::set_target(d, e4, Some(cost_target(matsptg)));
    effect::set_operation(d, e4, Some(operation(matspop)));
    card::register_effect(d, c, e4, false);
}
fn ovfilter(d: &mut Duel, c: CardId, tp: u8, lc: CardId) -> bool {
    card::is_faceup(d, c) && card::is_link_monster(d, c) && card::is_set_card_ctx(d, c, &[SET_LAVOISIER as u16], Some(lc), SUMMON_TYPE_XYZ as u64, Some(tp))
}
fn xyzop(d: &mut Duel, a: Args) -> bool {
    let tp = a.p(1);
    let chk = a.int(2);
    if chk == 0 {
        return !duel::has_flag_effect(d, tp, ID, None);
    }
    duel::register_flag_effect(d, tp, ID, RESET_PHASE | PHASE_END, EFFECT_FLAG_OATH, 1, 0);
    true
}
fn pendlimit(d: &mut Duel, a: Args) -> bool {
    let c = a.c(1);
    let sumtype = a.int(3);
    (((sumtype as u32) & SUMMON_TYPE_PENDULUM)) == SUMMON_TYPE_PENDULUM && !card::is_set_card(d, c, &[SET_LAVOISIER as u16])
}
fn exspfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_LAVOISIER as u16]) && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None) && duel::get_location_count_from_ex(d, tp, Some(tp), NO_EX, duel::ExtraCard::Card(c), None).0 > 0
}
fn exsptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return card::is_able_to_extra(d, c) && duel::is_existing_matching_card(d, Some(&|d, c| exspfilter(d, c, e, tp)), tp, LOCATION_EXTRA, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_TODECK, Some(c.into()), 1, 0, 0);
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, LOCATION_EXTRA as i32);
    true
}
fn exspop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if !(card::is_relate_to_effect(d, c, e) && duel::send_to_deck(d, c, None, SEQ_DECKSHUFFLE as i32, REASON_EFFECT, None) > 0 && card::is_location(d, c, LOCATION_EXTRA)) {
        return;
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let g = duel::select_matching_card(d, tp, Some(&|d, c| exspfilter(d, c, e, tp)), tp, LOCATION_EXTRA, 0, 1, 1, false, NO_EX).nil();
    if !g.is_empty() {
        duel::special_summon(d, &g, 0, tp, tp, false, false, POS_FACEUP as u8, None);
    }
}
fn plfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_set_card(d, c, &[SET_LAVOISIER as u16]) && card::is_type(d, c, TYPE_PENDULUM) && !card::is_forbidden(d, c)
}
fn pltg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::check_pendulum_zones(d, tp) && duel::is_existing_matching_card(d, Some(&plfilter), tp, LOCATION_DECK, 0, 1, NO_EX);
    }
    true
}
fn plop(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    if !duel::check_pendulum_zones(d, tp) {
        return;
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TOFIELD as u64);
    let v1 = duel::select_matching_card(d, tp, Some(&plfilter), tp, LOCATION_DECK, 0, 1, 1, false, NO_EX).nil();
    let tc = group::get_first(d, &v1);
    if tc.is_some() {
        duel::move_to_field(d, tc.nil(), tp, tp, LOCATION_PZONE as u16, POS_FACEUP as u8, true, None);
    }
}
fn matspfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8, mg: &CardSet) -> bool {
    group::is_contains(mg, c) && (card::is_location(d, c, LOCATION_GRAVE) || card::is_faceup(d, c)) && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, None, None, None)
}
fn matsptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    let mg = card::get_material(d, c);
    if a.chk == Some(0) {
        return card::is_xyz_summoned(d, c) && !mg.is_empty() && duel::is_existing_matching_card(d, Some(&|d, c| matspfilter(d, c, e, tp, &mg)), tp, LOCATION_GRAVE | LOCATION_REMOVED, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_DESTROY, Some(c.into()), 1, 0, 0);
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, (LOCATION_GRAVE | LOCATION_REMOVED) as i32);
    true
}
fn matspop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if !card::is_relate_to_effect(d, c, e) {
        return;
    }
    let mg = card::get_material(d, c);
    if duel::destroy(d, c, REASON_EFFECT, None, None) == 0 {
        return;
    }
    let mut ft = duel::get_location_count(d, tp, LOCATION_MZONE as u8, None, None, None).0;
    if ft <= 0 {
        return;
    }
    if duel::is_player_affected_by_effect(d, tp, CARD_BLUEEYES_SPIRIT).is_some() {
        ft = 1;
    }
    let g = duel::get_matching_group(d, Some(&aux::necro_valley_filter(|d, c| matspfilter(d, c, e, tp, &mg))), tp, LOCATION_GRAVE | LOCATION_REMOVED, 0, NO_EX);
    if g.is_empty() {
        return;
    }
    let ct = ((ft as i64)).min((g.len() as i64));
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let sg = group::select(d, &g, tp, ct as u16, ct as u16, false, NO_EX).nil();
    duel::special_summon(d, &sg, 0, tp, tp, false, false, POS_FACEUP as u8, None);
}
