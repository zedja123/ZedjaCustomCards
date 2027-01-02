"""Drafts the Rust translation of Lua card scripts: port_translate.py <folder for the drafts> <script.lua>...

$CORE is the folder of the Rust engine. What it can't translate is printed, and is a compile_error! in the draft.
"""
import re, sys, os
from collections import namedtuple
import port_lua
from port_api import mods, snake, R
class E(namedtuple('E', 'code ty d')): pass
def mk(code, ty, d=False): return E(code, ty, d)
CONST = {}
for f in ('ygo-core/src/constants.rs', 'ygo-cards/src/constants.rs'):
    for m in re.finditer(r'^pub const (\w+): (\w+) =', open(R + f).read(), re.M): CONST[m.group(1)] = m.group(2)
CONST_ALIASES = {}
INTS = ('u8', 'u16', 'u32', 'u64', 'i32', 'i64', 'usize', 'lit', 'f64')
KEY = {'type', 'ref', 'loc_', 'move', 'match', 'fn', 'd', 'a', 'mod', 'use', 'box', 'group', 'card', 'effect', 'cost', 'aux', 'chain', 'duel', 'link', 'xyz', 'condition', 'operation'}
FNAMES = {'condition': 'cond', 'operation': 'op', 'cost': 'cost_fn', 'drop': 'drop_op'}
STD = ['e', 'tp', 'eg', 'ep', 'ev', 're', 'r', 'rp', 'chk', 'chkc']
STDT = {'e': ('e', 'a.e', 'effect'), 'tp': ('tp', 'a.tp', 'u8'), 'eg': ('eg', 'a.eg.clone()', 'ogroup'), 'ep': ('ep', 'a.ep', 'u8'), 'ev': ('ev', 'a.ev', 'u32'), 're': ('re', 'a.re', 'oeffect'), 'r': ('r', 'a.r', 'u32'), 'rp': ('rp', 'a.rp', 'u8'), 'chkc': ('chkc', 'a.chkc()', 'ocard')}
PT = {'card': 'CardId', 'ocard': 'Option<CardId>', 'effect': 'EffectId', 'oeffect': 'Option<EffectId>', 'gref': '&CardSet', 'bool': 'bool'}
DEF = {('add_procedure', 'mustbemat'): 'false', ('set_property', 'v2'): '0', ('set_reset', 'c'): '1', ('register_effect', 'forced'): 'false', ('cancel_to_grave', 'cancel'): 'true', ('damage', 'is_step'): 'false', ('recover', 'is_step'): 'false',
       ('disable_shuffle_check', 'disable'): 'true', ('hint_selection', 'selection'): 'true', ('overlay', 'send_to_grave'): 'false', ('register_flag_effect', 'label'): '0', ('is_player_can_draw', 'count'): '0',
       ('s_set', 'confirm'): 'true', ('is_s_setable', 'ign'): 'false', ('negate_effects', 'negates_cards'): 'false', ('is_has_property', 'f2'): '0', ('is_can_be_disabled_by_effect', 'is_monster_effect'): 'true',
       ('select_unselect_group', 'seltp'): '0', ('select_unselect_group', 'cancelable'): 'false', ('is_player_can_special_summon_monster', 'sumtype'): '0', ('discard', 'other'): 'false', ('set_target_range', 'o'): '0', ('get_field_group', 'location2'): '0', ('add_counter', 'singly'): 'false', ('get_release_group', 'hand'): 'false', ('get_release_group', 'oppo'): 'false', ('use_count_limit', 'count'): '1', ('use_count_limit', 'oath_only'): 'false'}
for f in ('link_summon', 'synchro_summon', 'xyz_summon', 'is_link_summonable', 'is_synchro_summonable', 'is_xyz_summonable'): DEF[f, 'minc'] = DEF[f, 'maxc'] = '0'
NAMEMAP = {'SendtoGrave': 'send_to_grave', 'SendtoHand': 'send_to_hand', 'SendtoDeck': 'send_to_deck', 'SendtoExtraP': 'send_to_extra_p', 'SetSPSummonOnce': 'set_spsummon_once', 'NonTunerEx2': 'non_tuner_ex'}
FIRST = {'get_code', 'get_original_code_rule', 'get_location_count', 'get_location_count_from_ex', 'get_m_zone_count'}
class Skip(Exception): pass
def names_in(n, acc):
    if isinstance(n, tuple):
        if n and n[0] == 'name': acc.add(n[1])
        for x in n: names_in(x, acc)
    elif isinstance(n, list):
        for x in n: names_in(x, acc)
    return acc
def walk(n):
    if isinstance(n, (tuple, list)):
        if isinstance(n, tuple): yield n
        for x in n: yield from walk(x)
def atom(c): return c if re.fullmatch(r'[\w.:]+(\(.*\))?(\.\w+(\(.*\))?)*', c, re.S) and balanced(c) else f'({c})'
def balanced(c):
    k = 0; depth0 = False
    for i, ch in enumerate(c):
        if ch in '([{': k += 1
        elif ch in ')]}': k -= 1
        elif k == 0 and ch in ' ,|&!': return False
    return True
isname = re.compile(r'[a-z_]\w*').fullmatch
class Fn:
    """The state while one Rust function is written."""
    def __init__(s, g, env, ret, eff=False):
        s.g = g; s.env = env; s.ret = ret; s.pre = []; s.n = 0; s.eff = eff; s.mut = set(); s.rt = None; s.uninit = {}
class Gen:
    def __init__(s, path):
        s.src = open(path).read(); s.code = int(re.search(r'c(\d+)\.lua', path).group(1)); s.ast = port_lua.parse(s.src)
        s.funcs = {}; s.done = {}; s.out = []; s.consts = {}; s.info = {}; s.todo = 0; s.roles = {}
        for n in s.ast:
            if n[0] == 'funcdef': s.funcs[n[1].removeprefix('s.')] = n[2]
            elif n[0] == 'local' and n[1] != ['s', 'id']: s.consts[n[1][0]] = n[2][0]
            elif n[0] == 'assign': s.info[n[1][0][2][1]] = n[2][0]
        eff_code = {}
        for n in walk(s.ast):
            if n[0] == 'method' and n[2] == 'SetCode' and n[1][0] == 'name' and n[3][0][0] == 'name': eff_code.setdefault(n[1][1], n[3][0][1])
    # ---- types
    def conv(s, x, want, fn):
        c, t = x.code, x.ty
        if t == want: return c
        if t == 'lit':
            return c + ('.0' if want == 'f64' else '')
        if t in INTS and want in INTS:
            if want == 'i64' and t == 'f64': return f'lua_int({c})'
            if want != 'f64' and t == 'f64': return f'lua_int({c}) as {want}'
            return f'{atom(c)} as {want}'
        if t == 'ousize' or t == 'bool' or t not in INTS: raise Skip(f'{t} -> {want}: {c}')
        return c
    def truth(s, x):
        if x.ty == 'bool': return x.code
        if x.ty in ('ocard', 'ogroup', 'oeffect', 'ousize'): return atom(x.code) + '.is_some()'
        if x.ty in INTS and x.d: return f'{{ {x.code}; true }}'
        if x.ty in INTS or x.ty in ('card', 'group', 'gref', 'effect'): return 'true'
        if x.ty == 'nil': return 'false'
        raise Skip(f'truth of {x}')
    def fit(s, x, want, fn):
        """x (E) as a Rust argument of type want."""
        w = want.replace('super::', '').replace('crate::lua::', '').replace('&mut ', '').strip(); c, t = x.code, x.ty
        w = {'Group': 'CardSet', '&Group': '&CardSet', 'Option<&Group>': 'Option<&CardSet>', 'impl Into<super::CardOrGroup>': 'impl Into<CardOrGroup>'}.get(w, w)
        place = bool(isname(c))
        m = re.fullmatch(r'Option<(\w+)>', w)
        if w == 'SummonEff' and t == 'fusion::SummonEff': return c + '.clone()'
        if w in INTS: return s.conv(x, w, fn)
        if m and m.group(1) in INTS: return 'None' if t == 'nil' else f'Some({s.conv(x, m.group(1), fn)})'
        if w == 'bool': return 'false' if t == 'nil' else s.truth(x)
        if w == 'Option<bool>': return 'None' if t == 'nil' else f'Some({s.truth(x)})'
        if w == 'CardId': return {'card': c, 'ocard': atom(c) + '.nil()'}[t]
        if w == 'Option<CardId>': return {'card': f'Some({c})', 'ocard': c, 'nil': 'None'}[t]
        if w == 'EffectId': return {'effect': c, 'oeffect': atom(c) + '.nil()'}[t]
        if w == 'Option<EffectId>': return {'effect': f'Some({c})', 'oeffect': c, 'nil': 'None'}[t]
        if w == 'CardSet':
            return {'card': f'{c}.into()', 'group': c + '.clone()' * place, 'gref': c + '.clone()', 'nil': 'CardSet::new()', 'ogroup': c + '.clone()' * place + '.nil()'}[t]
        if w == '&CardSet': return {'group': '&' + c, 'gref': c, 'ogroup': '&' + c + '.clone()' * place + '.nil()', 'card': f'&CardSet::from_card({c})'}[t]
        if w == 'Option<&CardSet>': return {'card': f'Some(&CardSet::from_card({c}))', 'ocard': f'Some(&CardSet::from_card({c}.nil()))', 'group': f'Some(&{c})', 'gref': f'Some({c})', 'ogroup': f'{c}.as_ref()', 'nil': 'None'}[t]
        if w in ('impl Into<CardSet>', 'impl Into<CardOrGroup>'):
            return {'card': c, 'ocard': atom(c) + '.nil()', 'group': '&' * place + c, 'gref': c, 'ogroup': c + '.clone()' * place + '.nil()'}[t]
        if w == 'Option<CardSet>':
            if t in ('nil', 'lit'): return 'None'
            return {'card': f'Some({c}.into())', 'ocard': f'{c}.map(CardSet::from_card)', 'group': f"Some({c}{'.clone()' * place})", 'gref': f'Some({c}.clone())', 'ogroup': c + '.clone()' * place}[t]
        if w == 'Exclude': return {'nil': 'NO_EX', 'card': f'{c}.into()', 'ocard': f'{c}.into()', 'group': f'(&{c}).into()', 'gref': f'{c}.into()', 'ogroup': f'{c}.as_ref().into()'}[t]
        if w == 'ExtraCard': return {'nil': 'duel::ExtraCard::None', 'card': f'duel::ExtraCard::Card({c})', 'ocard': f'{c}.map_or(duel::ExtraCard::None, duel::ExtraCard::Card)'}.get(t) or f'duel::ExtraCard::Type({s.conv(x, "u32", fn)})'
        if w == 'Value':
            return {'card': f'Value::Card({c})', 'effect': f'Value::Effect({c})', 'group': f"Value::Group({c}{'.clone()' * place})", 'nil': 'Value::Nil', 'ocard': f'{c}.into()'}[t]
        raise Skip(f'fit {t} -> {want}: {c}')
    # ---- hoisting
    def hoist(s, x, fn, name=None):
        if not x.d: return x
        fn.n += 1; v = f'v{fn.n}'; fn.pre.append(f'let {v} = {x.code};'); return E(v, x.ty, False)
    def scoped(s, f, fn):
        old = fn.pre; fn.pre = []; x = f(); p = fn.pre; fn.pre = old
        return E('{ ' + ' '.join(p) + ' ' + x.code + ' }', x.ty, True) if p else x
    # ---- calls
    def call(s, mod, name, first, args, fn):
        """mod::name(d, first.., args..) with the Lua arguments fitted to the signature."""
        sig = mods[mod].get(name)
        if not sig: raise Skip(f'no {mod}::{name}')
        if mod == 'card' and name in ('is_set_card', 'is_type', 'is_race', 'is_attribute') and len(args) > 1:
            t = s.ex(args[1], fn).ty
            if t in ('card', 'ocard'): name += '_ctx'; sig = mods[mod][name]
        ps = [(n.strip().removeprefix('mut '), t.strip()) for n, t in sig[0]]; ret = sig[1]; out = []; usesd = False
        if ps and ps[0][0] in ('d', '_d'): out.append('d'); ps = ps[1:]; usesd = True
        vals = list(first) + list(args); i = 0
        for pn, pt in ps:
            ptt = pt.replace('super::', '').replace('crate::lua::', '')
            if pn == 'cancelable' and name in ('select_matching_card', 'select_target', 'select', 'filter_select'):
                if i < len(vals) and isinstance(vals[i], tuple) and vals[i][0] in ('true', 'false') and not isinstance(vals[i], E): out.append(vals[i][0]); i += 1
                else: out.append('false')
                continue
            if ptt in ('Option<Filter>', 'Filter', 'ValueFn'):
                fa = vals[i] if i < len(vals) else ('nil',); i += 1
                extra = None
                for k, (pn2, pt2) in enumerate(ps):
                    if 'Exclude' in pt2: extra = k
                has_optional_cancelable = name in ('select_matching_card', 'select_target', 'select', 'filter_select')
                cancelable_i = next((k for k, (pn2, _) in enumerate(ps) if pn2 == 'cancelable'), None) if has_optional_cancelable else None
                cancelable_given = (
                    cancelable_i is not None
                    and cancelable_i < len(vals)
                    and isinstance(vals[cancelable_i], tuple)
                    and not isinstance(vals[cancelable_i], E)
                    and vals[cancelable_i][0] in ('true', 'false')
                )
                used = len(ps) - int(cancelable_i is not None and not cancelable_given)
                ex = vals[used:] if extra is not None or ptt == 'ValueFn' else []
                if ptt == 'ValueFn':
                    out.append(s.filt(fa, ex, fn, 'i64')); continue
                f = s.filt(fa, ex, fn)
                out.append(f if ptt == 'Filter' and f != 'None' else '&|_, _| true' if ptt == 'Filter' else 'None' if f == 'None' else f'Some({f})'); continue
            m = re.fullmatch(r'&\[(\w+)\]', ptt)
            if m:
                rest = vals[i:]; i = len(vals)
                if pn == 'setcodes' and name.endswith('_ctx'): i = i - len(rest) + 1; rest = rest[:1]
                elif name.endswith('_ctx'): pass
                xs = [s.ex(v, fn) if not isinstance(v, E) else v for v in rest]
                if len(xs) == 1 and xs[0].ty == 'table': out.append('&' + xs[0].code); continue
                xs = [s.hoist(x, fn) for x in xs]; out.append('&[' + ', '.join(s.conv(x, m.group(1), fn) for x in xs) + ']'); continue
            if i < len(vals):
                v = vals[i]; i += 1
                if ptt in ('Option<LuaFn>', 'LuaFn'):
                    f = s.luafn(v, fn, pn); out.append(f if f == 'None' or ptt == 'LuaFn' else f'Some({f})'); continue
                if ptt in ('Option<MatFilter>', 'Option<GroupCheck>', 'Option<AlterFilter>', 'Option<ExChk>', 'Option<ReqFn>', 'MaxCt', 'Option<MaxCt>', 'Vec<Mat>', 'Mat', 'Count', 'Option<Count>', 'PayLp', 'UniqueCode', 'Option<CostFilter>', 'Option<CardFilter>', 'Option<DelayedFn>', 'Option<PendFilter>'):
                    out.append(s.special(v, ptt, fn)); continue
                if pt.startswith('impl Fn') and name == 'non_tuner_ex': out.append(s.special(v, 'raw', fn)[len('mat_filter('):-1] if v[0] != 'index' or v[1][1] != 's' else s.user(v[2][1], 'mat')); continue
                x = v if isinstance(v, E) else s.ex(v, fn)
                x = s.hoist(x, fn)
                out.append(s.fit(x, pt, fn)); continue
            if ptt.startswith('Option<'): out.append('None')
            elif ptt == 'Exclude': out.append('NO_EX')
            elif (name, pn) in DEF: out.append(DEF[name, pn])
            else: raise Skip(f'no default for {mod}::{name} {pn}')
        # a value computed with d after an argument was written is hoisted: the text above has no d left
        r = E(f"{mod}::{name}({', '.join(out)})", s.rtype(ret), usesd)
        if mod == 'group' and name == 'get_max_group':
            r = E(r.code + '.map(|(g, _)| g)', 'ogroup', usesd)
        if name in FIRST and (mod == 'card' or ret.startswith('(')): r = E(r.code + ('.0' if 'location' in name or 'zone' in name else '[0]'), 'i32' if ret.startswith('(') else 'u32', True)
        if mod == 'card' and name == 'get_activate_effect': r = E(r.code + '.first().copied()', 'oeffect', usesd)
        if name in ('announce_number', 'announce_number_range'): r = E(r.code + '.nil().0', 'u64', True)
        if name in ('select_matching_card', 'select', 'filter_select'): r = E(r.code + '.nil()', 'group', True)
        return r
    def rtype(s, r):
        r = r.replace('super::', '')
        return {'CardId': 'card', 'Option<CardId>': 'ocard', 'EffectId': 'effect', 'Option<EffectId>': 'oeffect', 'Group': 'group', 'CardSet': 'group', 'Option<Group>': 'ogroup', 'Option<CardSet>': 'ogroup', '': 'unit', 'Option<usize>': 'ousize', 'LuaFn': 'luafn'}.get(r, r)
    def fusion_params(s, n, fn):
        fields = {}
        for key, value in n[1]:
            if key is None or key in fields:
                raise Skip('Fusion params must use unique named fields')
            fields[key] = value
        # Lua's FunctionWithNamedArgs signature omits these table keys.
        unsupported = set(fields) - {'fusfilter', 'matfilter', 'handler'}
        if unsupported:
            raise Skip('Fusion params fields ' + ', '.join(sorted(unsupported)))
        out = []
        if 'fusfilter' in fields and fields['fusfilter'] != ('nil',):
            value = fields['fusfilter']
            if value[0] != 'index' or value[1] != ('name', 's') or value[2][0] != 'str':
                raise Skip('Fusion fusfilter must reference an s function')
            name = value[2][1]
            if name not in s.funcs or s.funcs[name][1] != ['c', 'tp']:
                raise Skip('Fusion fusfilter must accept (c, tp)')
            rust_name, _, ret = s.func(name, types=['card', 'u8'])
            if ret != 'bool':
                raise Skip('Fusion fusfilter must return bool')
            out.append(f'fusfilter: Some(std::sync::Arc::new({rust_name}))')
        if 'matfilter' in fields and fields['matfilter'] != ('nil',):
            value = fields['matfilter']
            if value == ('index', ('name', 'Fusion'), ('str', 'OnFieldMat')):
                out.append('matfilter: Some(fusion::on_field_mat())')
                return E('fusion::SummonEff { ' + ', '.join(out + ['..Default::default()']) + ' }', 'fusion::SummonEff', False)
            if value[0] != 'index' or value[1] != ('name', 's') or value[2][0] != 'str':
                raise Skip('Fusion matfilter must reference an s function')
            name = value[2][1]
            params = s.funcs.get(name, (None, []))[1]
            if params not in (['c', 'e', 'tp'], ['c', 'e', 'tp', 'chk']):
                raise Skip('Fusion matfilter must accept (c, e, tp[, chk])')
            rust_name, _, ret = s.func(name, types=['card', 'effect', 'u8', 'i64'])
            if ret != 'bool':
                raise Skip('Fusion matfilter must return bool')
            call_args = ', '.join(['d', 'c', 'e', 'tp', 'extra'][:len(params) + 1])
            out.append(f'matfilter: Some(std::sync::Arc::new(|d, c, e, tp, extra| {rust_name}({call_args})))')
        return E('fusion::SummonEff { ' + ', '.join(out + ['..Default::default()']) + ' }', 'fusion::SummonEff', False)
    def ritual_params(s, n, fn):
        if n[0] != 'table':
            raise Skip('Ritual.CreateProc expects named params')
        fields = {}
        for key, value in n[1]:
            if key is None or key in fields:
                raise Skip('Ritual params must use unique named fields')
            fields[key] = value
        if 'handler' not in fields:
            raise Skip('Ritual params require handler')
        handler = fields.pop('handler')
        unsupported = set(fields) - {'lvtype', 'filter', 'desc', 'location'}
        if unsupported:
            raise Skip('Ritual params fields ' + ', '.join(sorted(unsupported)))
        out = []
        if 'lvtype' in fields:
            value = s.hoist(s.ex(fields['lvtype'], fn), fn)
            out.append(f'lvtype: {s.conv(value, "u32", fn)}')
        if 'filter' in fields and fields['filter'] != ('nil',):
            filt = s.filt(fields['filter'], [], fn)
            if filt != 'None':
                out.append(f'filter: Some(std::sync::Arc::new({filt.removeprefix("&")}))')
        for field, ty in (('desc', 'u64'), ('location', 'u32')):
            if field in fields and fields[field] != ('nil',):
                value = s.hoist(s.ex(fields[field], fn), fn)
                out.append(f'{field}: Some({s.conv(value, ty, fn)})')
        params = E('ritual::RitualProc { ' + ', '.join(out + ['..Default::default()']) + ' }', 'RitualProc', False)
        return handler, params
    # ---- functions as values
    def filt(s, f, extras, fn, ret='bool'):
        """A closure |d, c| for a Lua filter; 'None' for nil. The parameter is x where c would hide a captured card."""
        s.par_c = 'c'; k = (len(fn.pre), fn.n); r = s.filt0(f, extras, fn, ret)
        if '|d, c|' in r and any(isname(fn.env[n][0]) and fn.env[n][0] == 'c' for n in names_in([f, list(extras)], set()) if n in fn.env and not (f[0] == 'function' and n in f[1])):
            del fn.pre[k[0]:]; fn.n = k[1]; s.par_c = 'x'; r = s.filt0(f, extras, fn, ret); s.par_c = 'c'
        return r
    def filt0(s, f, extras, fn, ret):
        if f[0] == 'nil' or f == ('index', ('name', 'aux'), ('str', 'TRUE')): return 'None'
        ex = []
        for x in extras:
            v = s.hoist(s.ex(x, fn), fn)
            if v.ty in ('ogroup',) and isname(v.code): v = E(v.code + '.clone().nil()', 'group', False)
            ex.append(v)
        if f[0] == 'call' and f[1][0] == 'index' and f[1][1] == ('name', 'aux'):
            n = f[1][2][1]
            if n in ('NecroValleyFilter', 'FaceupFilter'):
                pc = s.par_c; b = s.fbody(f[2][0], ([s.hoist(s.ex(x, fn), fn) for x in f[2][1:]] if n == 'FaceupFilter' else []) + ex, fn, ret)
                return f'&aux::{snake(n)}(|d, {pc}| {b})'
            if n == 'FilterBoolFunction': return f'&|d, {s.par_c}| {s.fbody(f[2][0], [s.hoist(s.ex(x, fn), fn) for x in f[2][1:]], fn, ret)}'
            if n in ('AND', 'OR', 'NOT'):
                if ret != 'bool' or not f[2] or (n == 'NOT' and len(f[2]) != 1):
                    raise Skip('aux.' + n + ' filter shape')
                pc = s.par_c
                bodies = [s.fbody(x, ex, fn, ret) for x in f[2]]
                if n == 'NOT': return f'&|d, {pc}| !({bodies[0]})'
                op = ' && ' if n == 'AND' else ' || '
                return f'&|d, {pc}| ' + op.join(f'({body})' for body in bodies)
            raise Skip('filter aux.' + n)
        if f[0] == 'index' and f[1] == ('name', 's') and not ex and ret == 'bool':
            n, ps, rt = s.func(f[2][1]); 
            if len(ps) == 1: return '&' + n
        return f'&|d, {s.par_c}| {s.fbody(f, ex, fn, ret)}'
    def fbody(s, f, ex, fn, ret='bool'):
        c = E(s.par_c, 'card', False); s.par_c = 'c'
        def f1():
            if f[0] == 'nil': return E('true', 'bool', False)
            if f[0] == 'index' and f[1] == ('name', 's'): return s.ucall(f[2][1], [c] + ex, fn)
            if f[0] == 'index' and f[1] == ('name', 'Card'): return s.method(c, f[2][1], ex, fn)
            if f[0] == 'function':
                env = dict(fn.env); g = Fn(s, env, ret, fn.eff)
                for p, v in zip(f[1], [c] + ex): env[p] = (v.code, v.ty)
                return E(s.body_expr(f[2], g), ret, True)
            raise Skip(f'filter {f[:2]}')
        x = s.scoped(f1, fn)
        return s.truth(x) if ret == 'bool' else s.conv(x, ret, fn)
    def body_expr(s, body, g):
        if len(body) == 1 and body[0][0] == 'return' and body[0][1]:
            x = s.scoped(lambda: s.ex(body[0][1][0], g), g)
            return s.truth(x) if g.ret == 'bool' else s.conv(x, g.ret, g)
        return '{\n' + '\n'.join(s.block(body, g)) + '\n}'
    def luafn(s, v, fn, pn=''):
        if v[0] == 'nil': return 'None'
        if v[0] == 'index' and v[1] == ('name', 's'):
            n, ps, rt = s.func(v[2][1], role=pn if pn in ('f', 'v') else 'h')
            kind = s.done[v[2][1]][3]
            return f'{kind}({n})'
        if v[0] == 'index' and v[1] == ('name', 'Cost'): return f'cost::{snake(v[2][1])}()'
        if v[0] == 'index' and v[1] == ('name', 'aux'):
            if v[2][1] == 'StatChangeDamageStepCondition': return 'condition(|d, _a| aux::stat_change_damage_step_condition(d))'
            if v[2][1] == 'TRUE': return 'lua_fn(|_d, _a| true)'
            return f'aux::{snake(v[2][1])}()'
        if v[0] == 'call': return s.hoist(s.ex(v, fn), fn).code
        if v[0] == 'function':
            kind, params, env, ret, eff, pro = s.shape(v, pn, dict(fn.env))
            g = Fn(s, env, ret, eff)
            free = names_in(v[2], set()) & {k for k in fn.env if k not in v[1]}
            b = s.body_expr(v[2], g)
            if pro: b = '{\n' + '\n'.join(pro) + '\n' + (b[2:-2] if b.startswith('{\n') else b) + '\n}'
            return f"{kind}({'move ' if free else ''}|{params}| {b})"
        raise Skip(f'luafn {v}')
    def retkind(s, body):
        """The kind of value a function returns: 'bool', 'num', 'unit' or 'other'."""
        rs = []
        def go(b):
            for n in b:
                if n[0] == 'return': rs.append(n[1])
                elif n[0] == 'if':
                    for a in n[1]: go(a[1])
                    if n[2]: go(n[2])
                elif n[0] in ('while', 'do', 'fornum', 'forin'): go(n[-1])
        go(body); rs = [r[0] for r in rs if r]
        if not rs: return 'unit'
        for r in rs:
            while r[0] == 'paren': r = r[1]
            if r[0] in ('true', 'false') or r[0] == 'un' and r[1] == 'not' or r[0] == 'bin' and r[1] in ('and', '==', '~=', '<', '>', '<=', '>='): return 'bool'
            if r[0] == 'bin' and r[1] == 'or':
                if r[3][0] == 'num': return 'i64'
                return 'bool'
            if r[0] == 'method' and re.match(r'Is|Has|Lists|Check', r[2]): return 'bool'
            if r[0] == 'call' and r[1][0] == 'index' and re.match(r'Is|Check|.*Condition', r[1][2][1]): return 'bool'
            if r[0] == 'call' and r[1][0] == 'index' and r[1][1] == ('name', 's'): return s.retkind(s.funcs[r[1][2][1]][2])
            if r[0] in ('num',) or r[0] == 'un' and r[1] in '-#' or r[0] == 'bin': return 'i64'
        return 'other'
    def shape(s, f, pn, env):
        """How a Lua function given to an effect becomes a Rust one: (wrapper, parameters, env, return type, EffArgs?, prologue)."""
        ps = f[1]; used = names_in(f[2], set()); rk = s.retkind(f[2]); pro = []
        if ps == STD[:len(ps)] and pn not in ('v',) and not (pn == 'f' and ps == ['e', 'c']):
            for p in ps:
                if p == 'chkc': env[p] = ('a.chkc()', 'ocard')
                elif p in used and p != 'chk':
                    n, c, t = STDT[p]; pro.append(f'let {n} = {c};'); env[p] = (n, t)
            if 'chk' in ps: env['chk'] = ('chk', 'chk')
            kind = 'cost_target' if 'chk' in ps else 'operation' if rk == 'unit' else 'condition'
            return kind, ('d' if s.needd(f) else '_d') + ', ' + ('a' if pro or 'chk' in used else '_a'), env, 'bool' if kind != 'operation' else 'unit', True, pro
        if ps == ['e', 'c'] and rk in ('bool', 'i64', 'other') and not s.nilp(f, 'c'):
            for p, t in zip(ps, ('effect', 'card')): env[p] = (p, t)
            ret = 'bool' if rk == 'bool' else 'i64'
            return ('effect_card_fn' if ret == 'bool' else 'effect_card_value'), 'd, ' + ', '.join(p if p in used else '_' + p for p in ps), env, ret, False, pro
        for i, p in enumerate(ps):
            if p not in used: continue
            n = p + '_' if p in KEY else p
            if p in ('e',): c, t = f'a.e({i})', 'effect'
            elif p in ('te', 're', 'se'): c, t = f'a.v({i}).as_effect()', 'oeffect'
            elif s.isc(p): c, t = (f'a.card({i})', 'ocard') if s.nilp(f, p) else (f'a.c({i})', 'card')
            elif p in ('tp', 'p', 'rp', 'ep', 'sump', 'targetp'): c, t = f'a.p({i})', 'u8'
            elif p in ('eg', 'g', 'sg'): c, t = f'a.g({i})', 'group'
            else: c, t = f'a.int({i})', 'i64'
            pro.append(f'let {n} = {c};'); env[p] = (n, t)
        return 'lua_fn', 'd, a' + ': Args' * 0, env, {'bool': 'bool', 'i64': 'i64', 'unit': 'unit', 'other': 'i64'}[rk], False, pro
    def needd(s, f): return True
    def isc(s, p): return p in ('c', 'tc', 'sc', 'mc', 'xc', 'rc', 'lc', 'fc', 'xyz', 'xyzc', 'ex', 'scard', 'ec', 'oc', 'bc', 'ac', 'dc', 'pc', 'cc', 'nc')
    def nilp(s, f, p):
        for n in walk(f[2]):
            if n[0] == 'bin' and n[1] in ('==', '~=') and ('nil',) in n and ('name', p) in n: return True
            if n[0] == 'bin' and n[1] in ('and', 'or') and ('name', p) in n[2:]: return True
            if n[0] == 'un' and n[1] == 'not' and n[2] == ('name', p): return True
        return False
    # ---- the script's own functions
    def func(s, name, role='', types=None):
        """Writes s.name once; returns (Rust name, parameter types, return type)."""
        if name in s.done: return s.done[name][:3]
        f = s.funcs[name]; ps = f[1]; rn = FNAMES.get(snake(name), snake(name)); env = {}; used = names_in(f[2], set())
        if role in ('f', 'v', 'h') or (ps[:2] == ['e', 'tp'] and len(ps) > 2 and ps == STD[:len(ps)]):
            kind, params, env, ret, eff, pro = s.shape(f, role, env)
            pl = params.split(', ')
            if kind in ('condition', 'operation', 'cost_target'): sig = f'{pl[0]}: &mut Duel, {pl[1]}: &EffArgs'
            elif kind.startswith('effect_card'): sig = f'd: &mut Duel, {pl[1]}: EffectId, {pl[2]}: CardId'
            else: sig = 'd: &mut Duel, a: Args'
            tys = [kind]
        else:
            kind = 'plain'; pro = []; eff = False; sig = 'd: &mut Duel'; tys = []
            rk = s.retkind(f[2])
            for i, p in enumerate(ps):
                if types and types[i]: t = types[i]
                elif s.isc(p): t = 'card'
                elif p in ('e', 'te', 're'): t = 'effect'
                elif p == 'se': t = 'oeffect'
                elif p in ('tp', 'p', 'cp', 'rp', 'ep'): t = 'u8'
                elif re.fullmatch(r'\w*g\d?', p): t = 'gref'
                elif p == 'sumtype' or p == 'st': t = 'u64'
                else: t = 'u32'
                if t == 'card' and (s.nilp(f, p) or p == 'ex'): t = 'ocard'
                if ps[2:4] == ['sumtype', 'tp'] and i == 1 and ps[0] != 'g' and not (types and types[i]): t = 'ocard'
                n = p + '_' if p in KEY - {'c'} else p; env[p] = (n, t); tys.append(t)
                mu = 'mut ' if any(z[0] == 'assign' and ('name', p) in z[1] for z in walk(f[2])) else ''
                sig += f", {mu}{n if p in used else '_' + n}: {PT.get(t, t)}"
            ret = {'num': 'i64'}.get(rk, rk)
            if name == 'ffilter': pass
        g = Fn(s, env, ret, eff); g.name = name
        s.done[name] = [rn, tys, ret, kind]
        try:
            lines = s.block(f[2], g)
            lines = [l for l in pro if re.search(r'\b' + re.match(r'let ([\w.]+)', l).group(1) + r'\b', '\n'.join(lines))] + lines
        except (Skip, KeyError, TypeError) as e: lines = [f'compile_error!({str(e)!r}); // TODO']; s.todo += 1; print(f'c{s.code} s.{name}: {e}')
        if g.ret == 'other': g.ret = g.rt or 'i64'
        s.done[name][2] = g.ret
        last = f[2][-1] if f[2] else ('x',)
        if last[0] != 'return' and not (last[0] == 'if' and last[2] and s.allret(last)):
            if g.ret == 'bool': lines.append('true' if kind == 'cost_target' else 'false')
            elif g.ret == 'i64': lines.append('0')
        elif lines and lines[-1].startswith('return ') and lines[-1].endswith(';'): lines[-1] = lines[-1][7:-1]
        rt = {'unit': '', 'group': ' -> CardSet', 'ogroup': ' -> Option<CardSet>', 'card': ' -> CardId', 'ocard': ' -> Option<CardId>'}.get(g.ret, f' -> {g.ret}')
        if not any(re.search(r'\bd\b', re.sub('//.*', '', l)) for l in lines): sig = sig.replace('d: &mut Duel', '_d: &mut Duel', 1).replace('__d', '_d')
        s.out.append((list(s.funcs).index(name), f"{'pub ' if name == 'initial_effect' else ''}fn {rn}({sig}){rt} {{\n" + '\n'.join(lines) + '\n}'))
        return s.done[name][:3]
    def allret(s, n):
        def r(b): return b and (b[-1][0] == 'return' or b[-1][0] == 'if' and s.allret(b[-1]))
        return all(r(a[1]) for a in n[1]) and n[2] and r(n[2])
    def ucall(s, name, args, fn):
        xs = [x if isinstance(x, E) else s.ex(x, fn) for x in args]; f = s.funcs[name]
        n, tys, ret = s.func(name, types=[{'group': 'gref', 'ogroup': 'gref', 'lit': None, 'nil': None, 'usize': 'i64', 'u8': 'u8'}.get(x.ty, x.ty) if x.ty != 'card' else 'card' for x in xs] + [None] * 9)
        if tys and tys[0] in ('condition', 'operation', 'cost_target'): return E(f'{n}(d, a)', ret, True)
        out = []
        for x, t in zip(xs, tys):
            x = s.hoist(x, fn); out.append(s.fit(x, PT.get(t, t), fn))
        for t in tys[len(xs):]: out.append({'ocard': 'None'}.get(t, 'MISSING'))
        return E(f"{n}({', '.join(['d'] + out)})", ret, True)
    # ---- procedures' callbacks
    def user(s, name, how):
        f = s.funcs[name]
        T = {'mat': ['card', 'ocard', 'u64', 'u8'], 'fus': ['card', 'card', 'u64', 'u8'], 'alter': ['card', 'u8', 'card'], 'exchk': ['gref', 'u8', 'card'], 'gchk': ['gref', 'card', 'u64', 'u8'], 'req': ['gref', 'card', 'u8']}[how]
        n, tys, r = s.func(name, types=T + [None] * 9); k = len(f[1])
        if tys == T: return n
        vs = ['c', 'x', 'y', 'z'][:len(T)]
        return f"|d, {', '.join(v if i < k else '_' for i, v in enumerate(vs))}| {n}({', '.join(['d'] + vs[:k])})"
    def special(s, v, w, fn):
        if w == 'Option<DelayedFn>' and v[0] == 'function':
            g = Fn(s, dict(fn.env), 'unit'); g.env[v[1][0]] = (v[1][0], 'gref')
            return f"Some(std::sync::Arc::new(move |d, {', '.join((v[1] + ['_', '_'])[:2])}| {{\n" + '\n'.join(s.block(v[2], g)) + '\ntrue\n}))'
        w0 = w; opt = w.startswith('Option<'); w = re.sub(r'^Option<(.*)>$', r'\1', w)
        if v[0] == 'nil': return 'None'
        if v[0] == 'index' and v[1] == ('name', 's'):
            how, wrap = {'MatFilter': ('mat', 'mat_filter'), 'GroupCheck': ('gchk', 'group_check'), 'AlterFilter': ('alter', 'xyz::alter_filter'), 'ExChk': ('exchk', 'xyz::ex_chk'), 'ReqFn': ('req', 'synchro::req_fn'), 'Mat': ('fus', 'fusion::fus_mat')}[w]
            r = f'{wrap}({s.user(v[2][1], how)})'
            return f'fusion::Mat::F({r})' if w == 'Mat' else f'Some({r})'
        if w in ('MatFilter', 'raw'):
            if v[0] == 'call' and v[1][2][1] in ('FilterBoolFunctionEx',):
                a = v[2]
            elif v[0] == 'call': return f'Some({s.ex(v, fn).code})'
            else: raise Skip(f'mat filter {v}')
            g = Fn(s, dict(fn.env, sc=('sc', 'ocard'), st=('st', 'u64'), tp=('tp', 'u8')), 'bool')
            x = s.method(E('c', 'card', False), a[0][2][1], [a[1], ('name', 'sc'), ('name', 'st'), ('name', 'tp')], g)
            r = f'mat_filter(|d, c, sc, st, tp| {x.code})'
            return f'Some({r})' if opt else r
        n = lambda t: s.conv(s.ex(v, fn), t, fn)
        r = {'MaxCt': lambda: f"xyz::MaxCt::N({n('usize')})", 'Count': lambda: f"cost::Count::N({n('i64')})", 'PayLp': lambda: f"cost::PayLp::Amount({n('i64')})", 'UniqueCode': lambda: f"card::UniqueCode::Code({n('u32')})", 'Vec<Mat>': lambda: 'X', 'Mat': lambda: f"fusion::Mat::Code({n('u32')})"}[w]()
        return f'Some({r})' if opt else r
    # ---- expressions
    def num2(s, a, b, op, fn):
        """Two numbers in one type: (code, code, type)."""
        if a.ty == 'lit' and b.ty == 'lit': return a.code, b.code, 'lit'
        if a.ty == 'lit': t = b.ty
        elif b.ty == 'lit': t = a.ty
        elif a.ty == b.ty: t = a.ty
        elif 'f64' in (a.ty, b.ty): t = 'f64'
        elif op in '|&~' and 'u64' in (a.ty, b.ty): t = 'u64'
        elif op in '|&~': t = 'u32'
        else: t = 'i64'
        return s.par(s.conv(a, t, fn)), s.par(s.conv(b, t, fn)), t
    def par(s, c): return f'({c})' if ' ' in c and not re.fullmatch(r'[\w:]+\(.*\)(\.\w+(\(\))?)*', c) or c.startswith('{') else c
    def ex(s, n, fn):
        if isinstance(n, E): return n
        k = n[0]
        if k == 'num': return E(str(int(n[1], 0)) if '.' not in n[1] else n[1], 'lit', False)
        if k == 'nil': return E('None', 'nil', False)
        if k in ('true', 'false'): return E(k, 'bool', False)
        if k == 'paren':
            x = s.ex(n[1], fn); return E(f'({x.code})' if ' ' in x.code else x.code, x.ty, x.d)
        if k == 'name':
            v = n[1]
            if v in fn.env:
                if fn.env[v][1] == 'chk': raise Skip('chk')
                return E(fn.env[v][0], fn.env[v][1], False)
            if v == 'id': return E('ID', 'u32', False)
            if v in s.consts: return E(v, 'u64' if v.startswith('RACE') else 'u32', False)
            if v in CONST: return E(v, CONST[v], False)
            if v in CONST_ALIASES and CONST_ALIASES[v] in CONST:
                alias = CONST_ALIASES[v]
                return E(alias, CONST[alias], False)
            raise Skip(f'unknown name {v}')
        if k == 'un':
            if n[1] == 'not':
                x = s.ex(n[2], fn)
                if x.ty in ('ocard', 'ogroup', 'oeffect'): return E(f'{x.code}.is_none()', 'bool', x.d)
                c = s.truth(x); return E('!' + (c if isname(c) or re.fullmatch(r'[\w:]+\([^()]*(\([^()]*(\([^()]*\))*[^()]*\)[^()]*)*\)', c) or c.startswith('(') and c.endswith(')') and s.one(c) else f'({c})'), 'bool', x.d)
            if n[1] == '#':
                x = s.ex(n[2], fn)
                if x.ty == 'ogroup': return E(f'{x.code}.as_ref().nil().len()', 'usize', x.d)
                return E(f'{x.code}.len()', 'usize', x.d)
            if n[1] == '-':
                x = s.ex(n[2], fn); return E(f'-{x.code}' if x.ty == 'lit' else f"-({s.conv(x, 'i64', fn)})", 'lit' if x.ty == 'lit' else 'i64', x.d)
            if n[1] == '~':
                x = s.ex(n[2], fn); return E('!' + s.par(x.code), x.ty, x.d)
            raise Skip('un ' + n[1])
        if k == 'bin': return s.bin(n, fn)
        if k == 'method':
            if n[2] == 'GetFirst' and n[1][0] == 'method' and False: pass
            o = s.ex(n[1], fn); return s.method(o, n[2], n[3], fn)
        if k == 'table': return s.fusion_params(n, fn)
        if k == 'call': return s.fcall(n, fn)
        if k == 'index' and n[1] == ('name', 's') and n[2][1] not in s.funcs: raise Skip('s.' + str(n[2][1]))
        raise Skip(f'expr {k} {str(n)[:80]}')
    def one(s, c):
        k = 0
        for i, ch in enumerate(c):
            k += ch == '('; k -= ch == ')'
            if k == 0: return i == len(c) - 1
    def bin(s, n, fn):
        op, l, r = n[1:]
        if op in ('and', 'or'):
            if op == 'or' and l[0] == 'bin' and l[1] == 'and':
                y = s.scoped(lambda: s.ex(l[3], fn), fn)
                if y and y.ty in INTS:
                    c = s.ex(l[2], fn); z = s.ex(r, fn); a, b, t = s.num2(y, z, 'x', fn); return E(f'if {s.truth(c)} {{ {a} }} else {{ {b} }}', t, True)
            a = s.ex(l, fn); b = s.scoped(lambda: s.ex(r, fn), fn); A, B = s.truth(a), s.truth(b); o = '&&' if op == 'and' else '||'
            other = ' || ' if op == 'and' else ' && '
            def w(c): return f'({c})' if other in s.top(c) else c
            return E(f'{w(A)} {o} {w(B)}', 'bool', a.d or b.d)
        if op in ('==', '~='):
            if l == ('name', 'chk') and fn.env.get('chk') == ('chk', 'chk'): return E('a.chk ' + ('==' if op == '==' else '!=') + f' Some({r[1]})', 'bool', False)
        a = s.ex(l, fn); b = s.ex(r, fn); d = a.d or b.d; ro = {'~=': '!=', '~': '^', '//': '/'}.get(op, op)
        if op in ('==', '~='):
            if b.ty == 'nil': return E(('false' if op == '==' else 'true') if a.ty in ('card', 'effect', 'group') else f"{a.code}.{'is_none' if op == '==' else 'is_some'}()", 'bool', d)
            C = ('card', 'ocard'); G = ('effect', 'oeffect')
            for K in (C, G):
                if a.ty in K and b.ty in K:
                    x, y = a.code, b.code
                    if a.ty != b.ty: x, y = (f'Some({x})', y) if a.ty == K[0] else (x, f'Some({y})')
                    return E(f'{x} {ro} {y}', 'bool', d)
            for x, y in ((a, b), (b, a)):
                if x.ty in ('ousize', 'oi64'): return E(f"{x.code} {ro} Some({s.conv(y, x.ty[1:], fn)})", 'bool', d)
            if a.ty == b.ty == 'bool': return E(f'{a.code} {ro} {b.code}', 'bool', d)
        if a.code.endswith('.len()') and b.code == '0' and op in ('==', '>'): return E(('' if op == '==' else '!') + a.code[:-6] + '.is_empty()', 'bool', d)
        if a.ty in ('group', 'gref') and op == '+': return E(f'{{ let mut g = {s.fit(a, "CardSet", fn)}; let g2 = {s.fit(b, "CardSet", fn)}; group::add_card(&mut g, &g2); g }}', 'group', True)
        if a.ty not in INTS or b.ty not in INTS: raise Skip(f'{op}: {a} {b}')
        if op == '/': return E(f"{s.par(s.conv(a, 'f64', fn))} / {s.conv(b, 'f64', fn)}", 'f64', d)
        if op == '//': return E(f"{s.par(s.conv(a, 'i64', fn))}.div_euclid({s.conv(b, 'i64', fn)})", 'i64', d)
        if op == '-' and not (a.ty == 'lit' and b.ty == 'u8') and not a.ty == b.ty == 'lit': a, b = [E(s.par(s.conv(z, 'i64', fn)), 'i64', z.d) for z in (a, b)]
        if op == '*' and (a.ty in ('usize', 'u32') or b.code.startswith('-')): a = E(s.par(s.conv(a, 'i64', fn)), 'i64', a.d)
        x, y, t = s.num2(a, b, op, fn)
        if op == '&' and r[0] == 'un' and r[1] == '~': pass
        return E(f'{x} {ro} {y}', 'bool' if op in ('==', '~=', '<', '>', '<=', '>=') else t, d)
    def top(s, c):
        out = ''; k = 0
        for ch in c:
            if ch in '([{': k += 1
            if k == 0: out += ch
            if ch in ')]}': k -= 1
        return out
    def method(s, o, name, args, fn):
        t = o.ty
        if name in ('SetCondition', 'SetCost', 'SetTarget', 'SetOperation', 'SetValue') and t == 'effect': return s.seteff(o, name, args, fn)
        if name == 'SetCountLimit':
            c = [s.ex(args[0], fn).code, '0', '0', '0']
            if len(args) > 1:
                if args[1][0] == 'table': c[1], c[2] = [s.ex(i[1], fn).code for i in args[1][1]]
                else: c[1] = s.ex(args[1], fn).code
            if len(args) > 2: c[3] = s.conv(s.ex(args[2], fn), 'u8', fn)
            return E(f"effect::set_count_limit(d, {o.code}, {', '.join(c)})", 'unit', True)
        if name in ('KeepAlive', 'DeleteGroup'): return E('', 'unit', False)
        if t in ('ocard', 'oeffect'): o = E(atom(o.code) + '.nil()', t[1:], o.d)
        if t == 'ogroup': o = E(o.code + ('.as_ref()' if isname(o.code) else '') + '.nil()', 'gref' if isname(o.code) else 'group', o.d)
        if o.ty == 'Value' and name in ('SetLabel', 'GetLabel'): o = E(o.code + '.as_effect().nil()', 'effect', True)
        if o.ty == 'Vec<EffectId>': o = E(o.code + '.first().copied().nil()', 'effect', True)
        t = o.ty; mod = {'card': 'card', 'effect': 'effect', 'group': 'group', 'gref': 'group'}.get(t)
        if not mod: raise Skip(f'method {name} on {o}')
        if name in ('Iter',): 
            o = s.hoist(o, fn); return E(f'group::iter(d, {s.fit(o, "&CardSet", fn)})', 'cards', True)
        if name in ('AddCard', 'Merge'):
            x = s.hoist(s.ex(args[0], fn), fn); return E(f'group::add_card(&mut {o.code}, {s.fit(x, "&CardSet", fn)})', 'unit', False)
        if name == 'IsContains':
            o = s.hoist(o, fn); x = s.hoist(s.ex(args[0], fn), fn); return E(f"group::is_contains({s.fit(o, '&CardSet', fn)}, {s.fit(x, 'CardId', fn)})", 'bool', False)
        o = s.hoist(o, fn); return s.call(mod, NAMEMAP.get(name) or snake(name), [o], args, fn)
    def seteff(s, o, name, args, fn):
        v = args[0]; f = snake(name)
        if name == 'SetValue':
            if v[0] in ('function',) or v[0] == 'index' or v[0] == 'call' and v[1][1] == ('name', 'aux'): return E(f"effect::set_value_fn(d, {o.code}, {s.luafn(v, fn, 'v')})", 'unit', True)
            x = s.hoist(s.ex(v, fn), fn); return E(f"effect::set_value(d, {o.code}, {s.conv(x, 'i64', fn)})", 'unit', True)
        return E(f"effect::{f}(d, {o.code}, Some({s.luafn(v, fn, 'f' if (v[0] == 'function' or v[0] == 'index' and v[1] == ('name', 's')) and s.fparams(v)[:2] == ['e', 'c'] else name)}))", 'unit', True)
    def fparams(s, v): return v[1] if v[0] == 'function' else s.funcs[v[2][1]][1]
    def fusion_summon_call(s, helper, params_ast, args, fn):
        params = s.hoist(s.ex(params_ast, fn), fn)
        if params.ty != 'fusion::SummonEff':
            raise Skip('Fusion summon helper requires SummonEff params')
        callback_args = [('name', name) for name in STD[:8]]
        if not fn.eff:
            raise Skip('Fusion summon helper requires an effect callback')
        if helper == 'SummonEffTG':
            if len(args) != 9 or args[:8] != callback_args:
                raise Skip('Fusion.SummonEffTG callback arguments')
            check = args[8]
            if check == ('name', 'chk') and fn.env.get('chk') == ('chk', 'chk'):
                return E(f'fusion::summon_eff_tg_call(d, &{params.code}, a)', 'bool', True)
            if not isinstance(check, tuple) or len(check) != 2 or check[0] != 'num' or check[1] not in ('0', '1'):
                raise Skip('Fusion.SummonEffTG callback arguments')
            return E(f'fusion::summon_eff_tg_call(d, &{params.code}, &EffArgs {{ chk: Some({check[1]}), ..a.clone() }})', 'bool', True)
        if len(args) != 8 or args != callback_args:
            raise Skip('Fusion.SummonEffOP callback arguments')
        return E(f'fusion::summon_eff_op_call(d, &{params.code}, a)', 'unit', True)
    def fcall(s, n, fn):
        f, args = n[1], n[2]
        if f[0] == 'name': return s.ucall(f[1], args, fn)
        if f[0] == 'call':
            factory, factory_args = f[1], f[2]
            if factory[0] == 'index' and factory[1] == ('name', 'Fusion') and factory[2][1] in ('SummonEffTG', 'SummonEffOP'):
                if len(factory_args) != 1:
                    raise Skip('Fusion summon helper expects one params value')
                return s.fusion_summon_call(factory[2][1], factory_args[0], args, fn)
            raise Skip('call of an unsupported returned function')
        if f[0] != 'index' or len(f) < 3 or not isinstance(f[1], tuple) or len(f[1]) < 2 or not isinstance(f[2], tuple) or len(f[2]) < 2 or not isinstance(f[1][1], str) or not isinstance(f[2][1], str):
            raise Skip('unsupported call target ' + repr(f)[:80])
        ns, name = f[1][1], f[2][1]
        if ns == 's': return s.ucall(name, args, fn)
        if ns == 'Ritual' and name == 'CreateProc':
            if len(args) != 1:
                raise Skip('Ritual.CreateProc expects one params table')
            handler, params = s.ritual_params(args[0], fn)
            handler = s.hoist(s.ex(handler, fn), fn)
            return E(f"ritual::create_proc(d, {s.fit(handler, 'CardId', fn)}, {params.code})", 'effect', True)
        if ns == 'aux' and name == 'Stringid': return E(f"aux::stringid({', '.join(s.fit(s.ex(a, fn), 'u32', fn) for a in args)})", 'u64', False)
        if ns == 'Effect': return E(f"effect::create_effect(d, {s.fit(s.hoist(s.ex(args[0], fn), fn), 'CardId', fn)})", 'effect', True)
        if ns == 'Group':
            if name == 'CreateGroup' or not args: return E('CardSet::new()', 'group', False)
            xs = [s.hoist(s.ex(a, fn), fn) for a in args]
            if len(xs) == 1: return E(f"CardSet::from_card({s.fit(xs[0], 'CardId', fn)})", 'group', False)
            return E(f"CardSet::from_iter([{', '.join(s.fit(x, 'CardId', fn) for x in xs)}])", 'group', False)
        if ns == 'math':
            if name == 'floor':
                x = args[0]
                if x[0] == 'bin' and x[1] == '/': return s.bin(('bin', '//', x[2], x[3]), fn)
            a = s.ex(args[0], fn); b = s.ex(args[1], fn); x, y, t = s.num2(a, b, 'x', fn)
            if t == 'usize' or t == 'lit': t = 'i64'; x, y = s.conv(a, t, fn), s.conv(b, t, fn)
            if a.ty == 'lit': x, y = y, x
            return E(f'{atom(x)}.{name}({y})', t, a.d or b.d)
        if ns == 'Duel' and name == 'GetFirstTarget': return E('duel::first_target(d)', 'ocard', True)
        if ns == 'Duel' and name == 'SelectEffect':
            tp = s.ex(args[0], fn); cs = []
            for t in args[1:]: cs.append('(' + s.truth(s.hoist(s.ex(t[1][0][1], fn), fn)) + ', ' + s.ex(t[1][1][1], fn).code + ')')
            return E(f"duel::select_effect(d, {tp.code}, &[{', '.join(cs)}])", 'ousize', True)
        if ns == 'Duel' and name == 'SelectOption':
            x = s.call('duel', 'select_option', [], args, fn)
            return E(x.code, x.ty, x.d)
        if ns == 'Duel' and name == 'IsPlayerCanSpecialSummonMonster':
            a = [s.ex(x, fn) for x in args]; g = lambda i, t: s.conv(a[i], t, fn)
            return E(f"duel::is_player_can_special_summon_monster(d, {a[0].code}, {a[1].code}, duel::MonsterData {{ setcodes: Some(vec![{a[2].code}]), type_: Some({g(3, 'u32')}), attack: Some({g(4, 'i32')}), defense: Some({g(5, 'i32')}), level: Some({g(6, 'u32')}), race: Some({g(7, 'u64')}), attribute: Some({g(8, 'u32')}) }}, None, None, 0)", 'bool', True)
        if ns == 'Duel' and name in ('CheckReleaseGroupCost', 'SelectReleaseGroupCost'):
            f0, a = args[1], list(args); i = 3
            if a[3][0] in ('true', 'false'): a.insert(3, a[2])
            chk = 'None'; ex = a[7:]
            if a[5] == ('index', ('name', 'aux'), ('str', 'ReleaseCheckMMZ')): chk = 'Some(&aux::release_check_mmz)'
            elif a[5][0] != 'nil': raise Skip('release check')
            x = s.hoist(s.ex(a[6], fn), fn)
            return E(f"duel::{snake(name)}(d, {s.ex(a[0], fn).code}, Some({s.filt(f0, ex, fn)}), {s.ex(a[2], fn).code}, {s.ex(a[3], fn).code}, {a[4][0]}, {chk}, {s.fit(x, 'Exclude', fn)})", 'bool' if name[0] == 'C' else 'group', True)
        if ns == 'Duel' and name == 'AddCustomActivityCounter':
            v = args[2]; pc = v[1] if v[0] == 'function' else s.funcs[v[2][1]][1]
            if v[0] == 'function':
                g = Fn(s, {pc[0]: ('c', 'card')}, 'bool'); b = s.body_expr(v[2], g)
            else: b = s.ucall(v[2][1], [E('c', 'card', False)], fn).code
            return E(f"duel::add_custom_activity_counter(d, ID, {args[1][1]}, lua_fn(|d, a| {{\nlet c = a.c(0);\n{b}\n}}))", 'unit', True)
        if ns == 'Duel' and name == 'ActivateFieldSpell':
            x = s.ex(args[0], fn); return E(f"duel::activate_field_spell(d, {s.fit(x, 'Option<CardId>', fn)}, a, None)", 'bool', True)
        if ns == 'aux' and name == 'SelectUnselectGroup':
            g = s.hoist(s.ex(args[0], fn), fn); a = list(args) + [('nil',)] * (12 - len(args)); X = lambda i: s.ex(a[i], fn)
            def rc(v):
                if v[0] == 'nil': return 'None'
                n, tys, r = s.func(v[2][1], types=['gref', 'effect', 'u8', 'gref']); k = len(tys)
                return f"Some(&|d, sg, {'e' if k > 1 else '_'}, {'tp' if k > 2 else '_'}, {'mg' if k > 3 else '_'}, _| ({n}({', '.join(['d', 'sg', 'e.nil()', 'tp', 'mg'][:k + 1])}), false))"
            c = f"aux::select_unselect_group(d, {s.fit(g, '&CardSet', fn)}, Some({X(1).code}), {X(2).code}, {s.fit(X(3), 'Option<usize>', fn)}, {s.fit(X(4), 'Option<usize>', fn)}, {rc(a[5])}, {a[6][1]}, {'0' if a[7][0] == 'nil' else X(7).code}, {s.fit(X(8), 'Option<u64>', fn)}, {rc(a[9])}, {rc(a[10])}, {'true' if a[11][0] == 'true' else 'false'})"
            return E(f'matches!({c}, Err(true))', 'bool', True) if a[6][1] == '0' else E(c + '.unwrap_or_default()', 'group', True)
        if ns == 'aux' and name == 'GetMustBeMaterialGroup':
            xs = [s.hoist(s.ex(a, fn), fn) for a in args]; return E(f"aux::get_must_be_material_group(d, {xs[0].code}, {s.fit(xs[1], '&CardSet', fn)}, {xs[2].code}, None, &CardSet::new(), {xs[5].code})", 'group', True)
        if ns == 'aux' and name == 'cannotmatfilter': return E(f"aux::cannotmatfilter(&[{', '.join(a[1] for a in args)}])", 'luafn', False)
        if ns == 'Fusion' and name == 'AddContactProc':
            if len(args) != 5: raise Skip('AddContactProc currently supports five arguments')
            c = s.ex(args[0], fn)
            names = []
            for value in args[1:]:
                if value[0] != 'index' or value[1] != ('name', 's'): raise Skip('Contact callback')
                names.append(value[2][1])
            gf, _, _ = s.func(names[0], types=['u8'])
            op, _, _ = s.func(names[1], types=['gref'])
            sc = s.luafn(args[3], 'v', fn)
            cond, _, _ = s.func(names[3], types=['u8'])
            return E(f'fusion::add_contact_proc(d, {c.code}, fusion::Contact {{ material_filter: Some(std::sync::Arc::new({gf})), material_operation: Some(std::sync::Arc::new(|d, g, _, _| {op}(d, g))), sumcon: Some(Some({sc})), condition: Some(std::sync::Arc::new({cond})), ..Default::default() }})', 'unit', True)
        if ns == 'Fusion' and name.startswith('AddProcMix'):
            i = 3 if name == 'AddProcMix' else 6; m = [s.special(a, 'Mat', fn) for a in args[i:]]; mid = [s.special(args[3], 'Mat', fn), args[4][1], args[5][1]] if i == 6 else []
            return E(f"fusion::{snake(name)}(d, {args[0][1]}, {args[1][0]}, {args[2][0]}, {', '.join(mid + ['vec![' + ', '.join(m) + ']'])})", 'unit', True)
        if ns == 'aux' and name == 'ToHandOrElse':
            x = s.hoist(s.ex(args[0], fn), fn); p = s.ex(args[1], fn).code
            def cl(v, pt):
                if v[0] == 'nil': return 'None'
                g = Fn(s, dict(fn.env), 'bool' if pt == 'card' else 'i64', fn.eff); g.env[v[1][0]] = (v[1][0], pt) if v[1] else 0
                rk = s.retkind(v[2])
                if pt != 'card':
                    if rk == 'unit': g.ret = 'unit'; b = '\n'.join(s.block(v[2], g)) + '\n0'
                    else: b = '\n'.join(s.block(v[2], g))
                    b = '{\n' + b + '\n}'
                else: b = s.body_expr(v[2], g)
                q = v[1][0] if v[1] and v[1][0] in names_in(v[2], set()) else '_'
                return f'Some(&|d, {q}| {b})'
            return E(f"aux::to_hand_or_else(d, {s.fit(x, 'impl Into<CardSet>', fn)}, {p}, {cl(args[2], 'card')}, {cl(args[3], 'gref')}, {s.fit(s.ex(args[4], fn), 'Option<u64>', fn)})", 'i32', True)
        if ns == 'aux' and name == 'addTempLizardCheck': return s.call('aux', 'add_temp_lizard_check', [], args, fn)
        mod = ns.lower()
        return s.call(mod, NAMEMAP.get(name) or snake(name), [], args, fn)
    # ---- statements
    def flush(s, fn): p = fn.pre; fn.pre = []; return p
    def block(s, b, fn):
        out = []; env0 = dict(fn.env)
        uninit0 = fn.uninit; fn.uninit = {}
        for node in walk(b):
            if node[0] == 'assign':
                for i, target in enumerate(node[1]):
                    if target[0] == 'name' and node[2]:
                        fn.uninit.setdefault(target[1], node[2][min(i, len(node[2]) - 1)])
        asg = {t[1] for n in walk(b) if n[0] == 'assign' for t in n[1] if t[0] == 'name'} | {n[1][1] for n in walk(b) if n[0] == 'method' and n[2] in ('AddCard', 'Merge') and n[1][0] == 'name'}
        used = names_in(b, set())
        for i, n in enumerate(b):
            try: out += s.stat(n, fn, asg, names_in(b[i + 1:], set()))
            except (Skip, KeyError, TypeError) as e:
                if str(e) == 'chk': raise
                fn.pre = []; s.todo += 1; out.append(f'compile_error!("TODO"); // {e}'); print(f'c{s.code}: {e}')
                if n[0] == 'local':
                    for v in n[1]: fn.env.setdefault(v, (v, 'u32'))
        fn.env = env0; fn.uninit = uninit0; return out
    def ind(s, ls): return ls
    def stat(s, n, fn, asg, later):
        k = n[0]
        if k == 'comment':
            t = n[1][2:].strip(); return ['// ' + t] if t else []
        if k == 'local':
            ns = n[1]
            if len(ns) > 1:
                r = n[2][0]
                if r[0] == 'call' and r[1][2][1] == 'GetChainInfo':
                    x = s.hoist(s.ex(r[2][0], fn), fn); out = s.flush(fn) + [f"let info = duel::get_chain_info(d, {s.conv(x, 'u8', fn)}, &[{', '.join(a[1] for a in r[2][1:])}]);"]
                    for i, (v, a) in enumerate(zip(ns, r[2][1:])):
                        c, t = s.ci(i, a[1]); rv = v + '_' if v in KEY else v; fn.env[v] = (rv, t); out.append(f'let {rv} = {c};')
                    return out
                if len(n[2]) == len(ns):
                    out = []
                    for v, r in zip(ns, n[2]): out += s.stat(('local', [v], [r]), fn, asg, later)
                    return out
                raise Skip(f'locals {ns}')
            v = ns[0]; rv = v + '_' if v in KEY - {'c'} else v; mut = 'mut ' if v in asg else ''
            if v not in later: rv = '_' + rv
            if not n[2]:
                if v not in fn.uninit: raise Skip('local without value')
                x = s.scoped(lambda: s.ex(fn.uninit[v], fn), fn)
                t = x.ty
                if t == 'lit': t = 'i64' if x.code.startswith('-') else 'u32'
                if t == 'nil': raise Skip('uninitialized local assigned only nil')
                decl = {'ocard': 'Option<CardId>', 'oeffect': 'Option<EffectId>', 'ogroup': 'Option<CardSet>', 'ousize': 'Option<usize>'}.get(t, t)
                fn.env[v] = (rv.lstrip('_') if v in later else rv, t)
                return s.flush(fn) + [f'let mut {rv}: {decl};']
            r = n[2][0]
            if r[0] == 'call' and r[1][0] == 'index' and r[1][2][1] == 'GetChainInfo':
                x = s.ex(r[2][0], fn); c, t = s.ci(0, r[2][1][1]); fn.env[v] = (rv, t)
                return s.flush(fn) + [f"let {rv} = duel::get_chain_info(d, {s.conv(x, 'u8', fn)}, &[{r[2][1][1]}]){c[4:]};"]
            x = s.ex(r, fn)
            if r[0] == 'method' and r[2] in ('GetHandler', 'GetOwner') and x.ty == 'ocard': x = E(x.code + '.nil()', 'card', True)
            if x.ty == 'Value':
                if re.fullmatch(r'\w*g\d?', v): x = E(x.code + '.as_group().cloned()', 'ogroup', True)
                else: x = E(x.code + '.as_card()', 'ocard', True)
            if x.ty == 'nil': x = E('None', 'ocard', False)
            t = 'group' if x.ty == 'gref' else x.ty; c = s.fit(x, 'CardSet', fn) if x.ty == 'gref' else x.code; ann = ''
            if t == 'lit': t = 'i64' if mut or c.startswith('-') else 'u32'; ann = ': ' + t
            fn.env[v] = (rv.lstrip('_') if v in later else rv, t); return s.flush(fn) + [f'let {mut}{rv}{ann} = {c};']
        if k == 'assign':
            t = n[1][0]
            if t[0] != 'name': raise Skip('assign to field')
            c, ty = fn.env[t[1]]; x = s.ex(n[2][0], fn)
            r = s.conv(x, ty, fn) if ty in INTS else s.fit(x, PT.get(ty, {'group': 'CardSet', 'ogroup': 'Option<CardSet>'}.get(ty, ty)), fn)
            return s.flush(fn) + [f'{c} = {r};']
        if k == 'expr':
            x = s.ex(n[1], fn); return s.flush(fn) + ([x.code + ';'] if x.code else [])
        if k == 'return':
            if fn.ret == 'unit':
                if not n[1]: return ['return;']
                x = s.ex(n[1][0], fn); return s.flush(fn) + [x.code + ';', 'return;']
            if not n[1] or n[1][0] == ('nil',): return [{'bool': f"return {'true' if fn.eff else 'false'};", 'i64': 'return 0;'}.get(fn.ret, 'return None;')]
            x = s.ex(n[1][0], fn)
            if fn.ret == 'other':
                if fn.rt is None: fn.rt = 'i64' if x.ty in INTS else 'group' if x.ty == 'gref' else x.ty
                c = s.conv(x, 'i64', fn) if fn.rt == 'i64' else s.fit(x, 'CardSet', fn) if fn.rt == 'group' else x.code
            else: c = s.truth(x) if fn.ret == 'bool' else s.conv(x, fn.ret, fn)
            return s.flush(fn) + [f'return {c};']
        if k == 'if':
            out = []; first = True
            for c, b in n[1]:
                if c == ('name', 'chkc') and len(b) and b[0][0] == 'return' and first:
                    old = fn.env['chkc']; fn.env['chkc'] = ('chkc', 'card'); used = 'chkc' in names_in(b, set())
                    out += [f"if {'let Some(chkc) = a.chkc()' if used else 'a.chkc().is_some()'} {{"] + s.block(b, fn); fn.env['chkc'] = old; first = False; continue
                f = lambda: E(s.truth(s.ex(c, fn)), 'bool', True)
                x = f() if first else s.scoped(f, fn); p = s.flush(fn) if first else []
                out += p + [('if ' if first else '} else if ') + x.code + ' {'] + s.block(b, fn); first = False
            if n[2]: out += ['} else {'] + s.block(n[2], fn)
            return out + ['}']
        if k == 'forin':
            ns, it, b = n[1:]
            if it[0] == 'call' and it[1] == ('name', 'ipairs') and it[2][0][0] == 'table':
                xs = [s.ex(i[1], fn) for i in it[2][0][1]]; fn.env[ns[1]] = (ns[1], xs[0].ty); return [f"for {ns[1]} in [{', '.join(x.code for x in xs)}] {{"] + s.block(b, fn) + ['}']
            x = s.ex(it, fn); fn.env[ns[0]] = (ns[0], 'card'); return s.flush(fn) + [f'for {ns[0]} in {x.code} {{'] + s.block(b, fn) + ['}']
        if k == 'fornum':
            v, (lo, hi), b = n[1], n[2], n[3]; h = s.ex(hi, fn); fn.env[v] = (v, 'u32'); return [f"for {v} in {s.ex(lo, fn).code}..={s.conv(h, 'u32', fn)} {{"] + s.block(b, fn) + ['}']
        if k == 'while': return [f'while {s.truth(s.scoped(lambda: s.ex(n[1], fn), fn))} {{'] + s.block(n[2], fn) + ['}']
        raise Skip('statement ' + k)
    def ci(s, i, flag):
        v = f'info[{i}]'
        if 'EFFECT' in flag: return v + '.as_effect()', 'oeffect'
        if flag == 'CHAININFO_TARGET_PLAYER': return v + '.int() as u8', 'u8'
        if 'PLAYER' in flag: return f'match {v} {{ Value::Int(p) => Some(p), _ => None }}', 'oi64'
        if flag == 'CHAININFO_TARGET_CARDS': return v + '.as_group().cloned()', 'ogroup'
        return v + '.int() as u32', 'u32'
    def run(s):
        s.func('initial_effect')
        if s.todo:  # What only the unfinished parts use.
            for n in s.funcs:
                if n not in s.done: s.func(n, 'f' if s.funcs[n][1] == STD[:len(s.funcs[n][1])] else '')
        name = re.search(r'^--(?!\s*$)\s*(.+)', s.src, re.M).group(1)
        o = [f'//! {name}', '//! Port of the Lua script by Zedja. The Lua script is the source: change it first.', 'use super::prelude::*;', '', f'pub const ID: u32 = {s.code};']
        g = Fn(s, {}, 'u32')
        for k, v in s.consts.items():
            x = s.ex(v, g); t = 'u64' if k.startswith('RACE') else 'u32'; o.append(f"const {k}: {t} = {hex(int(v[1], 0)) if v[0] == 'num' and v[1].startswith('0x') else x.code};")
        fl = []
        for k, v in s.info.items():
            if k in ('pendulum_level',): fl.append(f'{k}: Some({v[1]})')
            else:
                vs = [i[1] for i in v[1]] if v[0] == 'table' else [v]
                fl.append(f"{k}: &[{', '.join(s.ex(x, g).code for x in vs)}]")
        if fl: o += ['', f"pub const INFO: ScriptInfo = ScriptInfo {{ {', '.join(fl)}, ..ScriptInfo::DEFAULT }};"]
        o.append(''); o += [t for _, t in sorted(s.out)]
        return '\n'.join(o) + '\n'
if __name__ == '__main__':
    out = sys.argv[1]; bad = 0
    for p in sys.argv[2:]:
        try: g = Gen(p); t = g.run()
        except Exception as e:
            import traceback; print(f'{p}: {type(e).__name__} {e}'); bad += 1
            if len(sys.argv) == 3: traceback.print_exc()
            continue
        # indentation
        lines = []; k = 0
        for l in t.split('\n'):
            x = l.strip(); c = re.sub(r'//.*', '', x); dec = 1 if x.startswith('}') else 0
            lines.append('    ' * max(k - dec, 0) + x if x else ''); k += c.count('{') - c.count('}')
        open(f'{out}/c{g.code}.rs', 'w').write('\n'.join(lines)); bad += g.todo > 0
    print(f'{len(sys.argv) - 2} scripts, {bad} unfinished')
    sys.exit(1 if bad else 0)
