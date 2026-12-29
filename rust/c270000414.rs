//! Build Rider - Sclash Cross-Z
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000414;
const SET_BUILD_RIDER: u32 = 0x1e04;

pub const INFO: ScriptInfo = ScriptInfo { listed_series: &[SET_BUILD_RIDER], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    card::add_must_be_link_summoned(d, c);
    // Link Summon procedure: 1+ "Build Rider" monsters
    link::add_procedure(d, c, Some(mat_filter(|d, c, sc, st, tp| card::is_set_card_ctx(d, c, &[SET_BUILD_RIDER as u16], sc, st, Some(tp)))), 1, None, None, None, None);
    // This card is also DARK-Attribute
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
    effect::set_property(d, e1, EFFECT_FLAG_SINGLE_RANGE, 0);
    effect::set_code(d, e1, EFFECT_ADD_ATTRIBUTE);
    effect::set_range(d, e1, LOCATION_MZONE);
    effect::set_value(d, e1, ATTRIBUTE_DARK as i64);
    card::register_effect(d, c, e1, false);
    // Cannot be destroyed by card effects
    let e2 = effect::create_effect(d, c);
    effect::set_type(d, e2, EFFECT_TYPE_SINGLE);
    effect::set_property(d, e2, EFFECT_FLAG_SINGLE_RANGE, 0);
    effect::set_code(d, e2, EFFECT_INDESTRUCTABLE_EFFECT);
    effect::set_range(d, e2, LOCATION_MZONE);
    effect::set_value(d, e2, 1);
    card::register_effect(d, c, e2, false);
    // When a card or effect is activated while you control another face-up "Build Rider" monster (Quick Effect): You can negate that effect, and if you do, banish that card
    let e3 = effect::create_effect(d, c);
    effect::set_description(d, e3, aux::stringid(ID, 0));
    effect::set_category(d, e3, CATEGORY_DISABLE + CATEGORY_REMOVE);
    effect::set_type(d, e3, EFFECT_TYPE_QUICK_O);
    effect::set_property(d, e3, EFFECT_FLAG_DAMAGE_STEP + EFFECT_FLAG_DAMAGE_CAL, 0);
    effect::set_code(d, e3, EVENT_CHAINING);
    effect::set_range(d, e3, LOCATION_MZONE);
    effect::set_count_limit(d, e3, 1, ID, 0, 0);
    effect::set_condition(d, e3, Some(condition(discon)));
    effect::set_target(d, e3, Some(cost_target(distg)));
    effect::set_operation(d, e3, Some(operation(disop)));
    card::register_effect(d, c, e3, false);
    // If a card(s) is banished: This card gains 1000 ATK until the end of this turn
    let e4 = effect::create_effect(d, c);
    effect::set_description(d, e4, aux::stringid(ID, 1));
    effect::set_category(d, e4, CATEGORY_ATKCHANGE);
    effect::set_type(d, e4, EFFECT_TYPE_FIELD + EFFECT_TYPE_TRIGGER_F);
    effect::set_property(d, e4, EFFECT_FLAG_DAMAGE_STEP, 0);
    effect::set_code(d, e4, EVENT_REMOVE);
    effect::set_range(d, e4, LOCATION_MZONE);
    effect::set_count_limit(d, e4, 1, ID, 1, 0);
    effect::set_operation(d, e4, Some(operation(atkop)));
    card::register_effect(d, c, e4, false);
}
fn discon(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let ev = a.ev;
    let c = effect::get_handler(d, e).nil();
    !card::is_status(d, c, STATUS_BATTLE_DESTROYED) && duel::is_chain_disablable(d, ev as u8) && duel::is_existing_matching_card(d, Some(&aux::faceup_filter(|d, c| card::is_set_card(d, c, &[SET_BUILD_RIDER as u16]))), tp, LOCATION_MZONE, 0, 1, c.into())
}
fn distg(d: &mut Duel, a: &EffArgs) -> bool {
    let eg = a.eg.clone();
    let re = a.re;
    if a.chk == Some(0) {
        return true;
    }
    let rc = effect::get_handler(d, re.nil()).nil();
    duel::set_operation_info(d, 0, CATEGORY_DISABLE, eg.clone(), 1, 0, 0);
    if card::is_relate_to_effect(d, rc, re.nil()) && card::is_able_to_remove(d, rc, None, None, None) {
        duel::set_operation_info(d, 0, CATEGORY_REMOVE, eg.clone(), 1, 0, 0);
    }
    true
}
fn disop(d: &mut Duel, a: &EffArgs) {
    let eg = a.eg.clone();
    let ev = a.ev;
    let re = a.re;
    if duel::negate_effect(d, ev as u8) && { let v1 = effect::get_handler(d, re.nil()).nil(); card::is_relate_to_effect(d, v1, re.nil()) } {
        duel::remove(d, eg.clone().nil(), POS_FACEUP as u8, REASON_EFFECT, None, None);
    }
}
fn atkop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let c = effect::get_handler(d, e).nil();
    if card::is_relate_to_effect(d, c, e) && card::is_faceup(d, c) {
        let e1 = effect::create_effect(d, c);
        effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
        effect::set_code(d, e1, EFFECT_UPDATE_ATTACK);
        effect::set_value(d, e1, 1000);
        effect::set_reset(d, e1, ((RESET_EVENT | RESETS_STANDARD_DISABLE) | RESET_PHASE) | PHASE_END, 1);
        card::register_effect(d, c, e1, false);
    }
}
