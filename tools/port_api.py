"""The functions that the Rust engine gives to card scripts, with their parameters. $CORE is its folder (ygopro-core-rust)."""
import os
import re
R=os.environ["CORE"].rstrip("/")+"/"
def snake(n):
    if n.isupper(): return n.lower()
    s=re.sub(r'(?<=[a-z0-9])([A-Z])',r'_\1',n); s=re.sub(r'([A-Z])([A-Z][a-z])',r'\1_\2',s); return s.lower()
def parse(path):
    t=open(path).read(); out={}
    for m in re.finditer(r'^pub (?:const )?fn (\w+)',t,re.M):
        i=m.end()
        if t[i]=='<':
            k=0
            while True:
                if t[i]=='<':k+=1
                if t[i]=='>' and t[i-1]!='-':k-=1
                i+=1
                if k==0:break
        k=0;j=i
        while True:
            if t[j]=='(':k+=1
            if t[j]==')':k-=1
            j+=1
            if k==0:break
        ps=t[i+1:j-1]
        e=t.index('{',j); ret=t[j:e].strip()
        # split params
        a=[];k=0;c=''
        for idx,ch in enumerate(ps):
            if ch in '([{<':k+=1
            if ch in ')]}' or (ch=='>' and ps[idx-1]!='-'):k-=1
            if ch==',' and k==0:a.append(c.strip());c=''
            else:c+=ch
        if c.strip():a.append(c.strip())
        a=[re.sub(r'\s+',' ',re.sub(r'//[^\n]*','',x)).strip() for x in a]
        out[m.group(1)]=([tuple(x.split(':',1)) for x in a if ':' in x],ret.removeprefix('->').strip())
    return out
import glob
mods={}
for m in('card','duel','effect','group'):
    d=parse(R+f'ygo-core/src/api/{m}.rs'); d.update(parse(R+f'ygo-cards/src/lua/{m}.rs')); mods[m]=d
mods['aux']={}
for f in glob.glob(R+'ygo-cards/src/aux/*.rs'): mods['aux'].update(parse(f))
for m in('cost','chain'): mods[m]=parse(R+f'ygo-cards/src/{m}.rs')
for m in('fusion','fusion_spell','link','pendulum','ritual','synchro','xyz'): mods.setdefault(m.split('_')[0],{}).update(parse(R+f'ygo-cards/src/procs/{m}.rs'))
