"""A small parser for the Lua that card scripts use. Nodes are tuples: (kind, ...)."""
import re
TOK = re.compile(r"""(?P<ws>[ \t\r\n]+)|(?P<com>--[^\n]*)|(?P<num>0[xX][0-9a-fA-F]+|\d+\.?\d*)|(?P<name>[A-Za-z_]\w*)|(?P<str>"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*')|(?P<op>\.\.\.|\.\.|==|~=|<=|>=|//|<<|>>|[-+*/%^#&~|<>=(){}\[\];:,.])""")
KW = set("and break do else elseif end false for function goto if in local nil not or repeat return then true until while".split())
def lex(t):
    i = 0; out = []
    while i < len(t):
        m = TOK.match(t, i)
        if not m: raise SyntaxError(f"line {t.count(chr(10),0,i)+1}: {t[i:i+20]!r}")
        k = m.lastgroup; i = m.end()
        if k == 'ws': continue
        v = m.group(); line = t.count('\n', 0, m.start()) + 1
        if k == 'name' and v in KW: k = 'kw'
        out.append((k, v, line))
    out.append(('eof', '', 0)); return out
BIN = {'or': (1, 1), 'and': (2, 2), '<': (3, 3), '>': (3, 3), '<=': (3, 3), '>=': (3, 3), '~=': (3, 3), '==': (3, 3), '|': (4, 4), '~': (5, 5), '&': (6, 6), '<<': (7, 7), '>>': (7, 7), '..': (9, 8), '+': (10, 10), '-': (10, 10), '*': (11, 11), '/': (11, 11), '//': (11, 11), '%': (11, 11), '^': (14, 13)}
class P:
    def __init__(s, text):
        s.t = lex(text); s.i = 0; s.pending = []
    def skipc(s):
        while s.t[s.i][0] == 'com': s.pending.append(s.t[s.i][1]); s.i += 1
    def pk(s):
        s.skipc(); return s.t[s.i]
    def nx(s):
        s.skipc(); x = s.t[s.i]; s.i += 1; return x
    def isv(s, v):
        k = s.pk(); return k[1] == v and k[0] in ('kw', 'op')
    def acc(s, v):
        if s.isv(v): s.i += 1; return True
        return False
    def exp(s, v):
        if not s.acc(v): raise SyntaxError(f"line {s.pk()[2]}: expected {v}, got {s.pk()[1]}")
    def name(s):
        k = s.nx(); assert k[0] == 'name', k; return k[1]
    def block(s, ends):
        out = []
        while True:
            k = s.pk(); com = s.pending; s.pending = []
            for c in com: out.append(('comment', c))
            if k[0] == 'eof' or (k[0] == 'kw' and k[1] in ends): return out
            if s.acc(';'): continue
            out.append(s.stat())
    def stat(s):
        k = s.pk()
        if s.acc('if'):
            arms = [(s.expr(), (s.exp('then'), s.block(('elseif', 'else', 'end')))[1])]; els = None
            while True:
                if s.acc('elseif'): c = s.expr(); s.exp('then'); arms.append((c, s.block(('elseif', 'else', 'end'))))
                elif s.acc('else'): els = s.block(('end',)); s.exp('end'); break
                else: s.exp('end'); break
            return ('if', arms, els)
        if s.acc('while'): c = s.expr(); s.exp('do'); b = s.block(('end',)); s.exp('end'); return ('while', c, b)
        if s.acc('do'): b = s.block(('end',)); s.exp('end'); return ('do', b)
        if s.acc('for'):
            ns = [s.name()]
            if s.acc('='):
                a = [s.expr()]
                while s.acc(','): a.append(s.expr())
                s.exp('do'); b = s.block(('end',)); s.exp('end'); return ('fornum', ns[0], a, b)
            while s.acc(','): ns.append(s.name())
            s.exp('in'); x = s.expr(); s.exp('do'); b = s.block(('end',)); s.exp('end'); return ('forin', ns, x, b)
        if s.acc('function'):
            n = [s.name()]
            while s.acc('.'): n.append(s.name())
            return ('funcdef', '.'.join(n), s.func())
        if s.acc('local'):
            if s.acc('function'): n = s.name(); return ('funcdef', n, s.func())
            ns = [s.name()]
            while s.acc(','): ns.append(s.name())
            return ('local', ns, s.elist() if s.acc('=') else [])
        if s.acc('return'):
            if s.pk()[1] in ('end', 'else', 'elseif', '') or s.isv(';'): return ('return', [])
            return ('return', s.elist())
        if s.acc('break'): return ('break',)
        x = s.suffixed()
        if s.isv('=') or s.isv(','):
            xs = [x]
            while s.acc(','): xs.append(s.suffixed())
            s.exp('='); return ('assign', xs, s.elist())
        return ('expr', x)
    def elist(s):
        a = [s.expr()]
        while s.acc(','): a.append(s.expr())
        return a
    def func(s):
        s.exp('('); ps = []
        while not s.acc(')'):
            ps.append('...' if s.acc('...') else s.name()); s.acc(',')
        b = s.block(('end',)); s.exp('end'); return ('function', ps, b)
    def suffixed(s):
        if s.acc('('): x = ('paren', s.expr()); s.exp(')')
        else: x = ('name', s.name())
        while True:
            if s.acc('.'): x = ('index', x, ('str', s.name()))
            elif s.acc('['): x = ('index', x, s.expr()); s.exp(']')
            elif s.acc(':'): n = s.name(); x = ('method', x, n, s.args())
            elif s.isv('(') or s.isv('{') : x = ('call', x, s.args())
            else: return x
    def args(s):
        if s.isv('{'): return [s.expr()]
        s.exp('(')
        if s.acc(')'): return []
        a = s.elist(); s.exp(')'); return a
    def expr(s, lim=0):
        k = s.pk()
        if k[1] in ('not', '-', '#', '~') and k[0] != 'str': s.i += 1; x = ('un', k[1], s.expr(12))
        elif k[0] == 'num': s.i += 1; x = ('num', k[1])
        elif k[0] == 'str': s.i += 1; x = ('str', k[1][1:-1])
        elif s.acc('...'): x = ('name', '...')
        elif s.acc('nil'): x = ('nil',)
        elif s.acc('true'): x = ('true',)
        elif s.acc('false'): x = ('false',)
        elif s.acc('function'): x = s.func()
        elif s.acc('{'):
            items = []
            while not s.acc('}'):
                s.pk()
                if s.t[s.i][0] == 'name' and s.t[s.i+1][1] == '=': n = s.name(); s.exp('='); items.append((n, s.expr()))
                else: items.append((None, s.expr()))
                s.acc(',') or s.acc(';')
            x = ('table', items)
        else: x = s.suffixed()
        while True:
            k = s.pk(); b = BIN.get(k[1]) if k[0] in ('op', 'kw') else None
            if not b or b[0] <= lim: return x
            s.i += 1; x = ('bin', k[1], x, s.expr(b[1]))
def parse(text): return P(text).block(())
