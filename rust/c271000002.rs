//! Fire King High Avatar Yaksha
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 271000002;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_FIRE_KING], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    // Link Summon procedure: 2 "Fire King" monsters
    link::add_procedure(d, c, Some(mat_filter(|d, c, sc, st, tp| card::is_set_card_ctx(d, c, &[SET_FIRE_KING as u16], sc, st, Some(tp)))), 2, Some(2), None, None, None);
    // If this card is Link Summoned: You can target up to 2 "Fire King" monsters in your GY; Special Summon them to your zones this card points to, and if you do, you cannot activate monster effects for the rest of this turn, except FIRE monsters
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_category(d, e1, CATEGORY_SPECIAL_SUMMON);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e1, EFFECT_FLAG_CARD_TARGET + EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e1, EVENT_SPSUMMON_SUCCESS);
    effect::set_count_limit(d, e1, 1, ID, 0, EFFECT_COUNT_CODE_DUEL as u8);
    effect::set_condition(d, e1, Some(condition(|d, a| {
        let e = a.e;
        { let v1 = effect::get_handler(d, e).nil(); card::is_link_summoned(d, v1) }
    })));
    effect::set_target(d, e1, Some(cost_target(sptg)));
    effect::set_operation(d, e1, Some(operation(spop)));
    card::register_effect(d, c, e1, false);
    // If this Link Summoned card is destroyed: You can destroy 1 FIRE monster in your Deck
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_DESTROY);
    effect::set_type(d, e2, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e2, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e2, EVENT_DESTROYED);
    effect::set_count_limit(d, e2, 1, ID, 1, EFFECT_COUNT_CODE_DUEL as u8);
    effect::set_condition(d, e2, Some(condition(descon)));
    effect::set_target(d, e2, Some(cost_target(destg)));
    effect::set_operation(d, e2, Some(operation(desop)));
    card::register_effect(d, c, e2, false);
}
fn spfilter(d: &mut Duel, c: CardId, e: EffectId, tp: u8, zone: u32) -> bool {
    card::is_set_card(d, c, &[SET_FIRE_KING as u16]) && card::is_can_be_special_summoned(d, c, e, 0, tp, false, false, Some(POS_FACEUP as u8), Some(tp), Some(zone))
}
fn sptg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let v1 = effect::get_handler(d, e).nil();
    let zone = card::get_linked_zone(d, v1, Some(tp));
    if let Some(chkc) = a.chkc() {
        return card::is_controler(d, chkc, tp) && card::is_location(d, chkc, LOCATION_GRAVE) && spfilter(d, chkc, e, tp, zone);
    }
    let mut ft = duel::get_location_count(d, tp, LOCATION_MZONE as u8, Some(tp), Some(LOCATION_REASON_TOFIELD), Some(zone)).0;
    if a.chk == Some(0) {
        return ft > 0 && duel::is_existing_target(d, Some(&|d, c| spfilter(d, c, e, tp, zone)), tp, LOCATION_GRAVE, 0, 1, NO_EX);
    }
    ft = ft.min(2);
    if duel::is_player_affected_by_effect(d, tp, CARD_BLUEEYES_SPIRIT).is_some() {
        ft = 1;
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
    let g = duel::select_target(d, tp, Some(&|d, c| spfilter(d, c, e, tp, zone)), tp, LOCATION_GRAVE, 0, 1, ft as u16, false, NO_EX);
    duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, g.clone(), g.as_ref().nil().len() as u8, 0, 0);
    true
}
fn spop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let re = a.re;
    let c = effect::get_handler(d, e).nil();
    if !card::is_relate_to_effect(d, c, e) {
        return;
    }
    let zone = card::get_linked_zone(d, c, Some(tp));
    let ft = duel::get_location_count(d, tp, LOCATION_MZONE as u8, Some(tp), Some(LOCATION_REASON_TOFIELD), Some(zone)).0;
    let v1 = duel::get_target_cards(d, e).nil();
    let mut tg = group::filter(d, &v1, &|d, c| spfilter(d, c, e, tp, zone), NO_EX);
    if ft <= 0 || tg.is_empty() || (tg.len() > 1 && duel::is_player_affected_by_effect(d, tp, CARD_BLUEEYES_SPIRIT).is_some()) {
        return;
    }
    if (tg.len() as i64) > (ft as i64) {
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
        tg = group::select(d, &tg, tp, ft as u16, ft as u16, false, NO_EX).nil();
    }
    if duel::special_summon(d, &tg, 0, tp, tp, false, false, POS_FACEUP as u8, Some(zone)) > 0 {
        // You cannot activate monster effects for the rest of this turn, except FIRE monsters
        let e1 = effect::create_effect(d, c);
        effect::set_description(d, e1, aux::stringid(ID, 2));
        effect::set_type(d, e1, EFFECT_TYPE_FIELD);
        effect::set_property(d, e1, EFFECT_FLAG_PLAYER_TARGET + EFFECT_FLAG_CLIENT_HINT, 0);
        effect::set_code(d, e1, EFFECT_CANNOT_ACTIVATE);
        effect::set_target_range(d, e1, 1, 0);
        effect::set_value_fn(d, e1, lua_fn(|d, a| {
            let re = a.v(1).as_effect();
            effect::is_monster_effect(d, re.nil()) && { let v1 = effect::get_handler(d, re.nil()).nil(); !card::is_attribute(d, v1, ATTRIBUTE_FIRE) }
        }));
        effect::set_reset(d, e1, RESET_PHASE | PHASE_END, 1);
        duel::register_effect(d, e1, tp);
    }
}
fn descon(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let c = effect::get_handler(d, e).nil();
    card::is_previous_location(d, c, LOCATION_MZONE) && card::is_link_summoned(d, c)
}
fn desfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_monster(d, c) && card::is_attribute(d, c, ATTRIBUTE_FIRE)
}
fn destg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&desfilter), tp, LOCATION_DECK, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_DESTROY, None, 1, tp, LOCATION_DECK as i32);
    true
}
fn desop(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_DESTROY as u64);
    let g = duel::select_matching_card(d, tp, Some(&desfilter), tp, LOCATION_DECK, 0, 1, 1, false, NO_EX).nil();
    if !g.is_empty() {
        duel::destroy(d, &g, REASON_EFFECT, None, None);
    }
}
