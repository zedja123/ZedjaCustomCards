//! Zerg Nydus Network
//! Port of the Lua script by Zedja. The Lua script is the source: change it first.
use super::prelude::*;

pub const ID: u32 = 270000611;
const SET_ZERG: u32 = 0xe06;

pub const INFO: ScriptInfo = ScriptInfo {
    listed_series: &[SET_ZERG],
    ..ScriptInfo::DEFAULT
};

pub fn initial_effect(d: &mut Duel, c: CardId) {
    // Activate 1 of these effects
    let e1 = effect::create_effect(d, c);
    effect::set_description(d, e1, aux::stringid(ID, 0));
    effect::set_type(d, e1, EFFECT_TYPE_ACTIVATE);
    effect::set_code(d, e1, EVENT_FREE_CHAIN);
    effect::set_count_limit(d, e1, 1, ID, 0, 0);
    effect::set_hint_timing(d, e1, 0, Some(TIMING_MAIN_END | TIMINGS_CHECK_MONSTER));
    effect::set_condition(d, e1, Some(condition(|d, _a| duel::is_main_phase(d, None))));
    effect::set_target(d, e1, Some(cost_target(target)));
    effect::set_operation(d, e1, Some(operation(op)));
    card::register_effect(d, c, e1, false);

    // Set this card from your GY, but banish it when it leaves the field
    let e2 = effect::create_effect(d, c);
    effect::set_description(d, e2, aux::stringid(ID, 1));
    effect::set_category(d, e2, CATEGORY_LEAVE_GRAVE + CATEGORY_SET);
    effect::set_type(d, e2, EFFECT_TYPE_IGNITION);
    effect::set_range(d, e2, LOCATION_GRAVE);
    effect::set_count_limit(d, e2, 1, ID, 1, 0);
    effect::set_condition(d, e2, Some(aux::exccon()));
    effect::set_cost(d, e2, Some(cost_target(setcost)));
    effect::set_target(d, e2, Some(cost_target(settg)));
    effect::set_operation(d, e2, Some(operation(setop)));
    card::register_effect(d, c, e2, false);
}

fn structfilter(d: &mut Duel, c: CardId, fc: CardId) -> bool {
    card::is_faceup(d, c)
        && card::is_set_card(d, c, &[SET_ZERG as u16])
        && card::is_continuous_trap(d, c)
        && {
            let code = card::get_code(d, c)[0];
            card::lists_code(d, fc, &[code])
        }
}

fn fusfilter(d: &mut Duel, c: CardId, tp: u8) -> bool {
    duel::is_existing_matching_card(
        d,
        Some(&|d, x| structfilter(d, x, c)),
        tp,
        LOCATION_ONFIELD,
        0,
        1,
        NO_EX,
    )
}

// Lua: c:IsLocation(LOCATION_MZONE) and c:IsControler(tp) and c:IsAbleToGrave().
// This engine revision expects matfilter(d, c, e, tp, extra), with
// e: EffectId, tp: u8, and an unused trailing i64 argument.
fn fusmat(d: &mut Duel, c: CardId, _e: ygo_core::types::EffectId, tp: u8, _extra: i64) -> bool {
    card::is_location(d, c, LOCATION_MZONE)
        && card::is_controler(d, c, tp)
        && card::is_able_to_grave(d, c, None)
}

fn fusionparams() -> fusion::SummonEff {
    fusion::SummonEff {
        fusfilter: Some(std::sync::Arc::new(fusfilter)),
        matfilter: Some(std::sync::Arc::new(fusmat)),
        ..Default::default()
    }
}

// nil is must_use; mg is the allowed material group.
fn linkfilter(d: &mut Duel, c: CardId, mg: &CardSet) -> bool {
    card::is_set_card(d, c, &[SET_ZERG as u16])
        && card::is_link_summonable(d, c, None, Some(mg.clone()), 0, 0)
}

fn linkmat(d: &mut Duel, tp: u8) -> CardSet {
    duel::get_matching_group(d, Some(&|d, c| card::is_faceup(d, c)), tp, LOCATION_MZONE, 0, NO_EX)
}

fn target(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let mut a0 = a.clone();
    a0.chk = Some(0);

    let b1 = fusion::summon_eff_tg_call(d, &fusionparams(), &a0);
    let mg = linkmat(d, tp);
    let b2 = duel::is_existing_matching_card(
        d,
        Some(&|d, c| linkfilter(d, c, &mg)),
        tp,
        LOCATION_EXTRA,
        0,
        1,
        NO_EX,
    );

    if a.chk == Some(0) {
        return b1 || b2;
    }

    // Match Lua's behavior: prompt only when both options are available.
    let op = if b1 && b2 {
        duel::select_effect(
            d,
            tp,
            &[
                (true, aux::stringid(ID, 2)),
                (true, aux::stringid(ID, 3)),
            ],
        )
    } else if b1 {
        Some(1)
    } else if b2 {
        Some(2)
    } else {
        None
    };

    let Some(op) = op else {
        return false;
    };

    if op == 1 {
        // Fusion Summon 1 Fusion Monster that mentions a Zerg Continuous Trap you control,
        // using only your own Monster Zone monsters that can be sent to the GY.
        effect::set_category(d, e, CATEGORY_SPECIAL_SUMMON + CATEGORY_FUSION_SUMMON);
        a0.chk = Some(1);
        fusion::summon_eff_tg_call(d, &fusionparams(), &a0);
    } else {
        // Immediately after this effect resolves, Link Summon 1 Zerg Link Monster.
        effect::set_category(d, e, CATEGORY_SPECIAL_SUMMON);
        duel::set_operation_info(d, 0, CATEGORY_SPECIAL_SUMMON, None, 1, tp, LOCATION_EXTRA as i32);
    }

    // Set the label after the Fusion helper's target function, as the Lua script does.
    effect::set_label(d, e, &[op as i64]);
    true
}

fn op(d: &mut Duel, a: &EffArgs) {
    let tp = a.tp;
    if effect::get_label(d, a.e) == 1 {
        fusion::summon_eff_op_call(d, &fusionparams(), a);
    } else {
        // Rebuild the allowed materials and Link candidates at resolution.
        let mg = linkmat(d, tp);
        duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_SPSUMMON as u64);
        let g = duel::select_matching_card(
            d,
            tp,
            Some(&|d, c| linkfilter(d, c, &mg)),
            tp,
            LOCATION_EXTRA,
            0,
            1,
            1,
            false,
            NO_EX,
        )
        .nil();
        if let Some(sc) = group::get_first(d, &g) {
            duel::link_summon(d, tp, sc, None, Some(mg), 0, 0);
        }
    }
}

fn costfilter(d: &mut Duel, c: CardId) -> bool {
    card::is_faceup(d, c)
        && card::is_set_card(d, c, &[SET_ZERG as u16])
        && (card::is_fusion_monster(d, c) || card::is_link_monster(d, c))
        && card::is_able_to_extra_as_cost(d, c)
}

fn setcost(d: &mut Duel, a: &EffArgs) -> bool {
    let tp = a.tp;
    if a.chk == Some(0) {
        return duel::is_existing_matching_card(d, Some(&costfilter), tp, LOCATION_MZONE, 0, 1, NO_EX);
    }
    duel::hint(d, HINT_SELECTMSG as u8, tp, HINTMSG_TODECK as u64);
    let g = duel::select_matching_card(d, tp, Some(&costfilter), tp, LOCATION_MZONE, 0, 1, 1, false, NO_EX).nil();
    duel::hint_selection(d, &g, true);
    duel::send_to_deck(d, &g, None, SEQ_DECKSHUFFLE as i32, REASON_COST, None);
    true
}

fn settg(d: &mut Duel, a: &EffArgs) -> bool {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if a.chk == Some(0) {
        return card::is_s_setable(d, c, false, None);
    }
    duel::set_operation_info(d, 0, CATEGORY_LEAVE_GRAVE, Some(c.into()), 1, tp, 0);
    true
}

fn setop(d: &mut Duel, a: &EffArgs) {
    let e = a.e;
    let tp = a.tp;
    let c = effect::get_handler(d, e).nil();
    if card::is_relate_to_effect(d, c, e) && duel::s_set(d, tp, c, None, true) > 0 {
        // Banish this card when it leaves the field.
        let e1 = effect::create_effect(d, c);
        effect::set_description(d, e1, 3300);
        effect::set_type(d, e1, EFFECT_TYPE_SINGLE);
        effect::set_property(d, e1, EFFECT_FLAG_CANNOT_DISABLE + EFFECT_FLAG_CLIENT_HINT, 0);
        effect::set_code(d, e1, EFFECT_LEAVE_FIELD_REDIRECT);
        effect::set_value(d, e1, LOCATION_REMOVED as i64);
        effect::set_reset(d, e1, RESET_EVENT | RESETS_REDIRECT, 1);
        card::register_effect(d, c, e1, false);
    }
}
