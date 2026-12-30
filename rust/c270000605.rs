//! Zerg Ultralisk
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000605;
const SET_ZERG: u32 = 0xe06;
const TOKEN_LARVA: u32 = 270000699;
const CARD_ULTRALISK_CAVERN: u32 = 270000610;
const CARD_NYDUS_NETWORK: u32 = 270000611;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[ID, TOKEN_LARVA, CARD_ULTRALISK_CAVERN, CARD_NYDUS_NETWORK], listed_series: &[SET_ZERG], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    card::set_spsummon_once(d, c, ID);
    // Fusion Materials: 3 "Larva Tokens"
    fusion::add_proc_code_rep(d, c, TOKEN_LARVA, 3, true, true);
    // Must be either Fusion Summoned with "Zerg Nydus Network", or Special Summoned (from your Extra Deck) by Tributing the above cards while you control "Zerg Ultralisk Cavern"
    fusion::add_contact_proc(
        d,
        c,
        fusion::Contact {
            material_filter: Some(std::sync::Arc::new(contactfil)),
            material_operation: Some(std::sync::Arc::new(|d: &mut Duel, g: &CardSet, _tp: u8, _c: CardId| contactop(d, g))),
            sumcon: Some(Some(lua_fn(splimit))),
            condition: Some(std::sync::Arc::new(contactcon)),
            ..Default::default()
        },
    );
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
    // Destroy cards your opponent controls, up to the number of "Zerg" Continuous Spells you control
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 0));
    effect::set_category(d, e2, CATEGORY_DESTROY);
    effect::set_type(d, e2, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e2, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e2, EVENT_SPSUMMON_SUCCESS);
    effect::set_target(d, e2, Some(cost_target(target)));
    effect::set_operation(d, e2, Some(operation(op)));
    card::register_effect(d, c, e2, false);
}
fn contactfil(d: &mut Duel, tp: u8) -> CardSet {
    duel::get_release_group(d, tp, false, false, None)
}
fn contactop(d: &mut Duel, g: &CardSet) {
    duel::release(d, g, REASON_COST | REASON_MATERIAL, None);
}
fn splimit(d: &mut Duel, a: Args) -> bool {
    let st = a.int(3) as u32;
    if (st & SUMMON_TYPE_FUSION) != SUMMON_TYPE_FUSION {
        return false;
    }
    let Some(se) = a.v(1).as_effect() else { return false };
    let h = effect::get_handler(d, se).nil();
    card::is_code(d, h, &[CARD_NYDUS_NETWORK])
}
fn contactcon(d: &mut Duel, tp: u8) -> bool {
    duel::is_existing_matching_card(d, Some(&aux::faceup_filter(|d, c| card::is_code(d, c, &[CARD_ULTRALISK_CAVERN]))), tp, LOCATION_ONFIELD, 0, 1, NO_EX)
}
fn ctfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_ZERG as u16]) && card::is_continuous_spell(d, c)
}
fn target(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    let g = duel::get_field_group(d, tp, 0, LOCATION_ONFIELD);
    if a.chk == Some(0) {
        return !g.is_empty() && duel::is_existing_matching_card(d, Some(&ctfilter), tp, LOCATION_ONFIELD, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_DESTROY, Some(g.clone()), 1, 1 - tp, 0);
    true
}
fn op(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    let ct = duel::get_matching_group_count(d, Some(&ctfilter), tp, LOCATION_ONFIELD, 0, NO_EX);
    if ct == 0 {
        return;
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_DESTROY as u64);
    let g = duel::select_matching_card(d, tp, None, tp, 0, LOCATION_ONFIELD, 1, ct as u16, false, NO_EX).nil();
    if !g.is_empty() {
        duel::hint_selection(d, &g, true);
        duel::destroy(d, &g, REASON_EFFECT, None, None);
    }
}
