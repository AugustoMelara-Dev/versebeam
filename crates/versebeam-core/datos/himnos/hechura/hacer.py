import sys,re,subprocess,json,os,glob,concurrent.futures as cf
import mido
from propias import P
# Se corre en una carpeta aparte: python3 …/hechura/hacer.py <carpeta de los .abc del Open Hymnal>
OH=os.path.abspath(sys.argv[1])
AQUI=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SF='/usr/share/sounds/sf2/FluidR3_GM.sf2'
# número en el Himnario Adventista -> archivo del Open Hymnal; los demás están en propias.py
AJENAS={1:106,16:262,20:300,61:148,81:78,87:73,119:179,198:180,246:192,249:100,290:256,307:215,378:285,394:73,400:151,444:266,446:228,532:244}
# Adeste Fideles con letra de 11 sílabas: dos notas largas se repiten (Christ in Song, 1908, 664)
RETOQUE={394:[('| A2 D2 |','| A2 D D |'),('.(c2 B2) |','c2 B B |')]}
# las que tienen coro: qué parte de la música es la estrofa
CORO={119:.5,246:.5,444:32/63}
# después de la carpeta se puede poner qué números rehacer
SOLO=set(sys.argv[2:])
orden=[(str(k),f'{n:03}',1) for k,n in AJENAS.items()]+[(str(k),0,0) for k in P]
if SOLO: orden=[o for o in orden if o[0] in SOLO]
def notas(mid):
    m=mido.MidiFile(mid); t=0; ab={}; out=[]
    for e in m:
        t+=e.time
        if e.type=='note_on' and e.velocity>0: ab.setdefault((e.channel,e.note),[]).append(t)
        elif e.type in('note_off','note_on'):
            l=ab.get((e.channel,e.note))
            if l: s=l.pop(0); out.append((s,t,e.channel,e.note))
    return sorted(out)
def abc_a(txt,n):
    txt=re.sub(r'(\w)4/3(\w)4/3(\w)4/3',r'(3\g<1>2\g<2>2\g<3>2',txt) # tresillos
    open(n+'.abc','w',encoding='latin-1',errors='ignore').write(txt)
    r=subprocess.run(['abc2midi',n+'.abc','-o',n+'.mid'],capture_output=True,text=True); 
    er=[l for l in (r.stdout+r.stderr).split('\n') if 'Error' in l or 'Warning' in l]
    return notas(n+'.mid'),er
def propia(k):
    key,L,q,est,coro,M,ent=P[int(k)]
    def cab(x): return f"X:1\nT:{k}\nM:{M}\nL:{L}\nQ:1/4={q}\nK:{key}\n%%MIDI gchordoff\n{x}\n"
    def parte(x,suf):
        ns,er=abc_a(cab(x.replace('"C"','"C"')),k+suf)
        return ns,er
    return key,L,q,est,coro,M,ent,parte
R={'C':0,'D':2,'E':4,'F':5,'G':7,'A':9,'B':11}
def acordes(x,L,q):
    """(inicio, fin, fundamental, tipo) según las duraciones escritas"""
    u=eval(L.replace('1/','1/'))*4*60/q
    t=0; ac=[]
    for m in re.finditer(r'"([A-G][b#]?)(m?7?)"|([_=^]?[A-Ga-gz])([,\']*)(\d*)(/*)(\d*)(>?)|\|| ',x):
        if m[1]: ac.append([t,None,(R[m[1][0]]+(-1 if 'b' in m[1] else 1 if '#' in m[1] else 0))%12,m[2]]); continue
        if m[3]:
            d=float(m[5] or 1)
            if m[6]: d/= float(m[7] or 2)
            t+=d*u
    for a,b in zip(ac,ac[1:]): a[1]=b[0]
    if ac: ac[-1][1]=t
    return ac,t
def largo(ns): return max(n[1] for n in ns)
def acomp(ns,x,L,q,beat):
    ac,t=acordes(x,L,q); out=[(a,b,0,n) for a,b,_,n in ns]
    # unir acordes iguales seguidos dentro del mismo pulso largo
    for a,b,r,k in ac:
        bajo=36+r if r>=4 else 48+r
        tri=[r,(r+(3 if 'm' in k else 4))%12,(r+7)%12]+([(r+10)%12] if '7' in k else [])
        out.append((a,b,1,bajo))
        for p in tri: 
            n=48+p
            if n<52: n+=12
            out.append((a,b,1,n))
    return out,t
def escribir(ns,fin,n):
    m=mido.MidiFile(ticks_per_beat=480); tr=mido.MidiTrack(); m.tracks.append(tr)
    ev=[]
    top={}
    for a,b,c,p in ns: top[round(a,2)]=max(top.get(round(a,2),0),p)
    for a,b,c,p in ns:
        v=88 if p==top[round(a,2)] else 58
        ev.append((a,1,0,p,v)); ev.append((max(a+.05,b-.02),0,0,p,0))
        if b-a>.3: ev.append((a,1,1,p,34 if p!=top[round(a,2)] else 44)); ev.append((max(a+.05,b-.01),0,1,p,0))
    ev.sort(key=lambda e:(e[0],e[1]))
    tr.append(mido.Message('program_change',channel=0,program=0)); tr.append(mido.Message('program_change',channel=1,program=48))
    tr.append(mido.Message('control_change',channel=0,control=91,value=45)); tr.append(mido.Message('control_change',channel=1,control=91,value=60))
    t=0
    for a,on,ch,p,v in ev:
        d=int(round(a*960))-t; t+=d
        tr.append(mido.Message('note_on' if on else 'note_off',channel=ch,note=p,velocity=v,time=d))
    tr.append(mido.MetaMessage('end_of_track',time=1920)); m.save(n+'.mid')
    subprocess.run(['fluidsynth','-ni','-q','-g','0.9','-r','44100','-F',n+'.wav',SF,n+'.mid'],check=True,capture_output=True)
    # todo a la misma fuerza; justo del largo; fundido corto
    subprocess.run(['ffmpeg','-y','-v','error','-i',n+'.wav','-af',f'apad,atrim=0:{fin:.4f},afade=t=out:st={fin-.25:.3f}:d=0.25,volume=VOL','-ac','1','-c:a','libmp3lame','-b:a','64k','-reservoir','0','-write_xing','0','-id3v2_version','0','-map_metadata','-1','-fflags','+bitexact','-flags:a','+bitexact',n+'.mp3'.replace('VOL','1')] if 0 else ['ffmpeg','-y','-v','error','-i',n+'.wav','-af',f'loudnorm=I=-19:TP=-2:LRA=11,aresample=44100,apad,atrim=0:{fin:.4f},afade=t=out:st={fin-.25:.3f}:d=0.25','-ac','1','-c:a','libmp3lame','-b:a','64k','-reservoir','0','-write_xing','0','-id3v2_version','0','-map_metadata','-1','-fflags','+bitexact','-flags:a','+bitexact',n+'.mp3'],check=True)
def uno(o):
    k,num,oh=o; er=[]
    if oh:
        f=glob.glob(f'{OH}/{num}.*.abc')[0]; s=open(f,encoding='latin-1').read()
        for a,b in RETOQUE.get(int(k),[]): assert s.count(a)==1,(k,a); s=s.replace(a,b)
        s='\n'.join(l for l in s.split('\n') if not re.match(r'^(w|W):',l) and not l.startswith('%') or l.startswith('%%MIDI'))
        lim=re.sub(r'!sintro!|!eintro!','',s)
        ns,er=abc_a(lim,'e_'+k); b=largo(ns)
        # la entrada va entre sus dos marcas: se mide lo que hay antes en la primera voz
        v1=''.join(re.findall(r'^\[V: S1V1\](.*)$',s,re.M))
        if '!sintro!' in v1:
            marca=s.index('!sintro!')
            # lo de antes de la marca, con la voz sola
            v=re.sub(r'\[V: (?!S1V1).*','',lim)
            cab=s[:s.index('[V: S1V1]')]
            pre=v1.split('!sintro!')[0]
            a,_=abc_a(cab+'[V: S1V1]'+pre+'|\n','p_'+k); ini=largo(a)
        else: ini=None
        q=int(re.search(r'\[Q:1/4=(\d+)\]',s)[1]); fin=b+60/q*1.5
        print(k,'compás',re.findall(r'^M:.*',s,re.M)[:1],'negras',round(b*q/60,2),'entrada',ini and round((b-ini)*q/60,2))
        if ini is None:
            # Old 100th: el último renglón
            on=sorted({round(n[0],3) for n in ns}); ini=[x for x in on if x>=b*.74][0]
        ent=[(a-ini,c-ini,h,p) for a,c,h,p in ns if a>=ini-.03]; ent=[(max(0,a),c,h,p) for a,c,h,p in ent]
        tr=[fin]; fe=b-ini+60/q*1.5
        if int(k) in CORO: m=b*CORO[int(k)]; tr=[m,fin-m]
    else:
        key,L,q,est,coro,M,entr,parte=propia(k)
        n1,e1=parte(est,'_e'); a1,t1=acomp(n1,est,L,q,1); er+=e1; ns=a1; tr=[t1]
        if coro:
            n2,e2=parte(coro,'_c'); a2,t2=acomp(n2,coro,L,q,1); er+=e2
            ns=ns+[(a+t1,b+t1,c,p) for a,b,c,p in a2]; tr=[t1,t2]
        n3,e3=parte(entr,'_n'); a3,t3=acomp(n3,entr,L,q,1); er+=e3
        d=min(n[0] for n in a3); ent=[(a-d,b-d,c,p) for a,b,c,p in a3]
        fin=sum(tr)+60/q*1.0; tr[-1]=fin-sum(tr[:-1]); fe=t3-d+60/q*.5
    escribir(ns,fin,'estrofa_'+k); escribir(ent,fe,'entrada_'+k)
    er=[e for e in er if 'instrument' not in e]
    return k,round(fe,3),[round(x,3) for x in tr],er[:4],max(n[3] for n in ns),min(n[3] for n in ns)
if __name__=='__main__':
    with cf.ThreadPoolExecutor(8) as ex: r=list(ex.map(uno,orden))
    for x in r: print(x)
    t={x[0]:' '.join(f'{v:g}' for v in [x[1],*x[2]]) for x in r}
    f=AQUI+'/letras.txt'; l=open(f).read()
    l=re.sub(r'^(= (\d+) \|.*\| )[\d. ]+$',lambda m:m[1]+t[m[2]] if m[2] in t else m[0],l,flags=re.M); open(f,'w').write(l)
