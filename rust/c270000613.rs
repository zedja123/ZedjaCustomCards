//! Zerg Overlord
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000613;
const SET_ZERG: u32 = 0xe06;
const CARD_HATCHERY: u32 = 270000606;
const TOKEN_LARVA: u32 = 270000699;

pub const INFO: ScriptInfo = ScriptInfo { listed_names: &[ID, CARD_HATCHERY], listed_series: &[SET_ZERG], material_setcode: &[SET_ZERG], ..ScriptInfo::DEFAULT };

pub fn initial_effect(d: &mut Duel, c: CardId) {
    card::enable_revive_limit(d, c);
    card::set_spsummon_once(d, c, ID);
    // Link Materials: 2 EARTH Insect monsters
    link::add_procedure(d, c, Some(std::sync::Arc::new(matfilter)), 2, Some(2), Some(std::sync::Arc::new(lcheck)), None, None);
    // If this face-up card would leave the field, return it to the Extra Deck instead
    let e1 = effect::create_effect(d, c);
    effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
    effect::set_property(d, e1, EFFECT_FLAG_CANNOT_DISABLE, 0);
    effect::set_code(d, e1, EFFECT_LEAVE_FIELD_REDIRECT);
    effect::set_condition(d, e1, Some(condition(|d, a| {
        let h = effect::get_handler(d, a.e).nil();
        card::is_faceup(d, h) && card::get_destination(d, h) != LOCATION_EXTRA
    })));
    effect::set_value(d, e1, LOCATION_DECKSHF as i64);
    card::register_effect(d, c, e1, false);
    // Your opponent cannot target "Zerg" Spells/Traps you control with card effects
    let e2 = effect::create_effect(d, c);
    effect::set_type(d, e2, EFFECT_TYPE_FIELD);
    effect::set_property(d, e2, EFFECT_FLAG_IGNORE_IMMUNE, 0);
    effect::set_code(d, e2, EFFECT_CANNOT_BE_EFFECT_TARGET);
    effect::set_range(d, e2, LOCATION_MZONE);
    effect::set_target_range(d, e2, LOCATION_ONFIELD, 0);
    effect::set_target(d, e2, Some(effect_card_fn(|d, _e, c| card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_ZERG as u16]) && card::is_spell_trap(d, c))));
    effect::set_value_fn(d, e2, aux::tgoval());
    card::register_effect(d, c, e2, false);
    // Your opponent cannot target "Zerg" monsters this card points to with card effects
    let e3 = effect::clone(d, e2);
    effect::set_target_range(d, e3, LOCATION_MZONE, LOCATION_MZONE);
    effect::set_target(d, e3, Some(effect_card_fn(|d, e, c| {
        card::is_faceup(d, c) && card::is_set_card(d, c, &[SET_ZERG as u16]) && {
            let h = effect::get_handler(d, e).nil();
            card::get_linked_group(d, h).contains(c)
        }
    })));
    card::register_effect(d, c, e3, false);
    // If this card is Link Summoned: activate 1 "Zerg Hatchery" or 1 "Zerg" Continuous Trap from your hand, Deck, or GY
    let e4 = effect::create_effect(d, c);
    effect::set_description(d, e4, aux::stringid(ID, 0));
    effect::set_category(d, e4, CATEGORY_LEAVE_GRAVE + CATEGORY_TOFIELD);
    effect::set_type(d, e4, EFFECT_TYPE_SINGLE + EFFECT_TYPE_TRIGGER_O);
    effect::set_property(d, e4, EFFECT_FLAG_DELAY, 0);
    effect::set_code(d, e4, EVENT_SPSUMMON_SUCCESS);
    effect::set_count_limit(d, e4, 1, ID, 0, 0);
    effect::set_condition(d, e4, Some(condition(|d, a| {
        let h = effect::get_handler(d, a.e).nil();
        card::is_link_summoned(d, h)
    })));
    effect::set_target(d, e4, Some(cost_target(acttg)));
    effect::set_operation(d, e4, Some(operation(actop)));
    card::register_effect(d, c, e4, false);
    // (Quick Effect): Return 1 "Zerg" Fusion Monster you control to the Extra Deck.
    let e5=effect::create_effect(d,c);
    effect::set_category(d,e5,CATEGORY_TOEXTRA);
    effect::set_type(d,e5,EFFECT_TYPE_QUICK_O); effect::set_code(d,e5,EVENT_FREE_CHAIN); effect::set_range(d,e5,LOCATION_MZONE);
    effect::set_count_limit(d,e5,1,ID,0,0); effect::set_cost(d,e5,Some(cost_target(fuscost))); card::register_effect(d,c,e5,false);
    // If a "Larva Token" is Special Summoned to your field: Fusion Summon a "Zerg" Fusion Monster to a zone this card points to
    let e6=effect::create_effect(d,c);
    effect::set_category(d,e6,CATEGORY_SPECIAL_SUMMON+CATEGORY_FUSION_SUMMON); effect::set_type(d,e6,EFFECT_TYPE_FIELD+EFFECT_TYPE_TRIGGER_O); effect::set_code(d,e6,EVENT_SPSUMMON_SUCCESS); effect::set_range(d,e6,LOCATION_MZONE); effect::set_count_limit(d,e6,1,ID,1,0);
    effect::set_condition(d,e6,Some(condition(tkcon))); let tg=fusion::summon_eff_tg(d,fusionparams()); let op=fusion::summon_eff_op(d,fusionparams()); effect::set_target(d,e6,Some(tg)); effect::set_operation(d,e6,Some(op)); card::register_effect(d,c,e6,false);
}
fn matfilter(d: &mut Duel, c: CardId, lc: Option<CardId>, sumtype: u64, tp: u8) -> bool {
    card::is_attribute_ctx(d, c, ATTRIBUTE_EARTH, lc, sumtype, Some(tp)) && card::is_race_ctx(d, c, RACE_INSECT, lc, sumtype, Some(tp))
}
fn lcheck(d: &mut Duel, g: &CardSet, lc: CardId, sumtype: u64, tp: u8) -> bool {
    true
}
fn fuscostfilter(d:&mut Duel,c:CardId)->bool { card::is_faceup(d,c)&&card::is_set_card(d,c,&[SET_ZERG as u16])&&card::is_fusion_monster(d,c)&&card::is_able_to_extra_as_cost(d,c) }
fn fuscost(d:&mut Duel,a:&EffArgs)->bool { let tp=a.tp; if a.chk==Some(0){return duel::is_existing_matching_card(d,Some(&fuscostfilter),tp,LOCATION_MZONE,0,1,NO_EX)} duel::hint(d,HINT_SELECTMSG as u8,tp,HINTMSG_TODECK as u64); let g=duel::select_matching_card(d,tp,Some(&fuscostfilter),tp,LOCATION_MZONE,0,1,1,false,NO_EX).nil(); duel::send_to_extra_p(d,&g,Some(tp),REASON_COST,None); true }
fn tkcon(d:&mut Duel,a:&EffArgs)->bool { let tp=a.tp; let h=effect::get_handler(d,a.e).nil(); (card::get_linked_zone(d,h,Some(tp))&ZONES_MMZ)!=0 && group::is_exists(d,a.eg.as_ref().nil(),&|d,c| card::is_code(d,c,&[TOKEN_LARVA])&&card::is_controler(d,c,tp),1,NO_EX) }
fn fusfilter(d:&mut Duel,c:CardId,_tp:u8)->bool { card::is_set_card(d,c,&[SET_ZERG as u16])&&card::is_fusion_monster(d,c) }
fn fusmat(d:&mut Duel,c:CardId,_e:ygo_core::types::EffectId,tp:u8,_x:i64)->bool { card::is_location(d,c,LOCATION_MZONE)&&card::is_controler(d,c,tp)&&card::is_able_to_grave(d,c,None) }
fn fusionparams()->fusion::SummonEff { fusion::SummonEff{fusfilter:Some(std::sync::Arc::new(fusfilter)),matfilter:Some(std::sync::Arc::new(fusmat)),..Default::default()} }
fn fustg(d:&mut Duel,a:&EffArgs)->bool { fusion::summon_eff_tg_call(d,&fusion::SummonEff{fusfilter:Some(std::sync::Arc::new(fusfilter)),matfilter:Some(std::sync::Arc::new(fusmat)),..Default::default()},a) }
fn fusop(d:&mut Duel,a:&EffArgs){ fusion::summon_eff_op_call(d,&fusion::SummonEff{fusfilter:Some(std::sync::Arc::new(fusfilter)),matfilter:Some(std::sync::Arc::new(fusmat)),..Default::default()},a); }
fn actfilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    if card::is_forbidden(d,c) { return false; }
    card::is_code(d,c,&[CARD_HATCHERY]) || (duel::get_location_count(d,tp,LOCATION_SZONE as u8,None,None,None).0>0 && card::is_set_card(d,c,&[SET_ZERG as u16]) && card::is_continuous_trap(d,c) && card::check_unique_on_field(d,c,tp,None,None))
}
fn acttg(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&|d,c| actfilter(d,c,tp)), tp, LOCATION_HAND+LOCATION_DECK+LOCATION_GRAVE, 0, 1, NO_EX);
    }
    duel::set_operation_info(d, 0, CATEGORY_TOFIELD, None, 1, tp, (LOCATION_HAND+LOCATION_DECK+LOCATION_GRAVE) as i32);
    true
}
fn actop(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TOFIELD as u64);
    let g = duel::select_matching_card(d, tp, Some(&|d,c| actfilter(d,c,tp)), tp, LOCATION_HAND+LOCATION_DECK+LOCATION_GRAVE, 0, 1, 1, false, NO_EX).nil();
    let Some(sc) = group::get_first(d, &g) else { return };
    if card::is_field_spell(d, sc) {
        if let Some(fc) = duel::get_field_card(d, tp, LOCATION_FZONE, 0) {
            duel::send_to_grave(d, fc, REASON_RULE, None, None);
            duel::break_effect(d);
        }
        duel::move_to_field(d, sc, tp, tp, LOCATION_FZONE as u16, POS_FACEUP as u8, true, None);
    } else {
        duel::move_to_field(d, sc, tp, tp, LOCATION_SZONE as u16, POS_FACEUP as u8, true, None);
    }
}
