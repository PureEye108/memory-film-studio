from synth import *
import re,sys,os,subprocess,wave
NM={'C':0,'D':2,'E':4,'F':5,'G':7,'A':9,'B':11}
def mid(s):
    m=re.match(r"([A-G])([#b]?)(-?\d)",s);return 12*(int(m[3])+1)+NM[m[1]]+{'#':1,'b':-1,'':0}[m[2]]
Q={'':(0,4,7),'m':(0,3,7),'7':(0,4,7,10),'maj7':(0,4,7,11),'m7':(0,3,7,10),'sus4':(0,5,7),'sus2':(0,2,7),'add9':(0,4,7,14),'m9':(0,3,7,14),'6':(0,4,7,9),'m6':(0,3,7,9),'dim':(0,3,6),'9':(0,4,10,14),'maj9':(0,4,11,14),'m7b5':(0,3,6,10)}
def ch(n):
    n,_,b=n.partition('/');m=re.match(r"([A-G][#b]?)(.*)",n);r=NM[m[1][0]]+{'#':1,'b':-1}.get(m[1][1:],0);bs=r if not b else NM[b[0]]+{'#':1,'b':-1}.get(b[1:],0);return r%12,Q[m[2]],bs%12
def near(pc,lo):return lo+(pc-lo)%12
def voice(n,lo):  # close chord above lo
    r,q,_=ch(n);return sorted(near((r+i)%12,lo) for i in q)
def seq(txt):
    for w in txt.replace('|',' ').split():
        a,_,d=w.partition('/');yield a,float(eval(d,{'__builtins__':{}},{})) if False else frac(d)
def frac(d):
    if not d:return 1.
    return float(d)
def mel(s,txt,b,f,tr=0,v=.7,leg=.96,pan=0.,send=.3,hum=.012,g=1.):
    for a,d in seq(txt):
        if a!='-':
            acc=.10*(b%4==0)+.05*(b%2==0);x=f(mid(a)+tr,d*s.b*leg,min(1,v+acc+rng.uniform(-.05,.05)));s.put(b,x,pan,send,hum,g)
        b+=d
    return b
def bars(t):return [c.split() for c in t.split('|') if c.strip()]
def chords(s,t,b,bpb,fn): # fn(chord,start,len)
    for bar in bars(t):
        d=bpb/len(bar)
        for i,c in enumerate(bar):fn(c,b+i*d,d)
        b+=bpb
    return b
def arp(s,inst,pat,lo,step=.5,v=.5,pan=0.,send=.25,low=None,ring=1.6,g=1.):
    def f(c,b,d):
        vs=voice(c,lo);vs=vs+[x+12 for x in vs];n=int(round(d/step))
        for i in range(n):
            p=pat[i%len(pat)]
            if p is None:continue
            m=(near(ch(c)[2],low) if p=='b' else vs[p]);s.put(b+i*step,inst(m,step*ring*s.b if p!='b' else d*s.b*.95,v*(1.12 if i==0 else .92+rng.uniform(-.07,.07))),pan+(0 if p=='b' else rng.uniform(-.12,.12)),send,.012,g)
    return f
def comp(s,inst,at,lo,dur,v=.5,pan=0.,send=.2,strum=0.,g=1.):
    def f(c,b,d):
        for o in at:
            if o<d-1e-6:
                vs=voice(c,lo);vs=vs if int(o*2)%2==0 else vs[::-1]
                for k,m in enumerate(vs):s.put(b+o+k*strum/s.b,inst(m,dur*s.b,v*(1.1 if o==0 else .9)*rng.uniform(.92,1.05)),pan+(k-1)*.10,send,.008,g)
    return f
def low(s,at,lo,v=.6,kind=0,fifth=True,g=1.):
    def f(c,b,d):
        r=near(ch(c)[2],lo);k=[o for o in at if o<d-1e-6]
        for i,o in enumerate(k):
            e=(k[i+1] if i+1<len(k) else d)-o;m=r if (i%2==0 or not fifth) else near((ch(c)[0]+7)%12,lo);s.put(b+o,bass(m,e*s.b*.9,v,kind),0,.04,.006,g)
    return f
def padder(s,lo,v=.5,cut=1100,g=1.,f=pad):
    def q(c,b,d):s.put(b,f(voice(c,lo),d*s.b,v,**({'cut':cut})),0,.35,0,g)
    return q
def beat(s,b,n,pat,bpb=4): # pat: {fn:(offsets,vel,pan)}
    for i in range(n):
        for f,(at,v,p) in pat.items():
            for o in at:s.put(b+i*bpb+o,f(v*rng.uniform(.82,1.08)),p,.10 if f is not kick else .02,.005)
K=lambda v:kick(v);KS=lambda v:kick(v,.8);HO=lambda v:hat(v,1)

def morning():
    s=Song(66,164);P="C|G/B|Am|F|C/E|F|Dm7|Gsus4 G";B="Am|Em|F|C|Dm7|Am|F|Gsus4 G";a=[0,2,1,2,3,2,1,2]
    A1="E5/1.5 D5/.5 C5/2|D5/1 G4/3|C5/1.5 B4/.5 A4/1 E5/1|D5/1 C5/3|G5/1.5 F5/.5 E5/1 C5/1|A4/1 C5/1 F5/2|E5/1 D5/1 C5/1 D5/1|D5/4"
    A2="E5/1.5 D5/.5 C5/1 G5/1|G5/1 D5/3|E5/1.5 D5/.5 C5/1 E5/1|F5/1 A5/1 G5/1 F5/1|E5/1.5 D5/.5 C5/2|A4/1 C5/1 D5/1 E5/1|F5/1 E5/1 D5/1 B4/1|C5/4"
    B1="E5/2 C5/1 A5/1|G5/3 E5/1|F5/1.5 E5/.5 D5/1 C5/1|E5/4|F5/2 D5/1 F5/1|E5/2 C5/1 A4/1|A4/1 C5/1 F5/1 A5/1|G5/2 D5/2"
    pn=lambda m,d,v:piano(m,d,v,1.15);L=arp(s,pn,a,55,.5,.34,-.18,.30);O=low(s,[0],36,.30)
    b=chords(s,"C|F|C|Gsus4",0,4,L)
    for t,m,st in((P,A1,0),(P.replace("Dm7|Gsus4 G","Dm7 G|C"),A2,1),(B,B1,2),(P,A1,2),(P.replace("Dm7|Gsus4 G","Dm7 G|C"),A2,1)):
        b0=b;chords(s,t,b,4,L);chords(s,t,b,4,O)
        if st:chords(s,t,b,4,padder(s,52,.32+.12*st,1500,1.,strings))
        mel(s,m,b,pn,0,.60,.99,.10,.34);b=b0+32
    chords(s,"F|C|F|C",b,4,L) if False else [s.put(b+i*.6,pn(m,5,.42),(i-2)*.12,.4) for i,m in enumerate((48,55,60,64,67,72))]
    return s.done(2.9,5200)
def river():
    s=Song(60,140);P="Am|G|Em|Am|F|C|Dm7 Em|Am";z=lambda m,d,v:zither(m,d,v);fl=lambda m,d,v:flute(m,d,v,.75)
    A="A4/1.5 C5/.5 D5/2|E5/1 D5/.5 C5/.5 D5/2|E5/1.5 G5/.5 E5/1 D5/1|C5/.5 D5/.5 A4/3|C5/1.5 D5/.5 E5/1 G5/1|G5/1 E5/.5 D5/.5 E5/2|D5/1 C5/1 A4/1 G4/1|A4/4"
    B="A5/1.5 G5/.5 E5/2|G5/1 E5/.5 D5/.5 E5/2|D5/1 E5/1 G5/1 A5/1|E5/4|C6/1.5 A5/.5 G5/1 E5/1|G5/1 E5/1 D5/1 C5/1|D5/1 E5/.5 G5/.5 E5/1 D5/1|A4/4"
    L=arp(s,z,[0,2,3,4,3,2,1,2],52,.5,.30,-.25,.4,g=.9);D=padder(s,45,.42,700)
    b=chords(s,"Am|Am|Em|Am",0,4,L);chords(s,"Am|Am|Em|Am",0,4,D)
    for i,m in enumerate((69,72,74,76,79,81,84)):s.put(13+i*.16,zither(m,2,.35),.2,.5)
    for k,(m,ins) in enumerate(((A,0),(A,1),(B,1),(A,2))):
        chords(s,P,b,4,D)
        if k!=1:chords(s,P,b,4,L)
        else:chords(s,P,b,4,arp(s,z,[0,None,2,None,3,None,2,None],52,.5,.30,-.25,.4))
        if ins!=0:mel(s,m,b,fl,0,.62,.98,.12,.48,.02)
        if ins!=1:mel(s,m,b,z,0,.55,1.2,.18,.4,.02,.9)
        if k==2:[s.put(b+i*4,tom(41,.22),0,.5) for i in range(8)]
        b+=32
    for i,m in enumerate((45,52,57,60,64,69)):s.put(b+i*.22,zither(m,4,.42),(i-2)*.1,.5)
    s.put(b,flute(69,5*s.b,.4,.8),.1,.6);return s.done(3.4,4300)
def stars():
    s=Song(56,120,7);P="Dmaj9|Bm9|Gmaj9|A6|Dmaj9|F#m7|Gmaj9|Asus4";D=padder(s,54,.62,950);b=0
    M="F#5/2 A5/2|E5/3 D5/1|B4/2 D5/2|C#5/4|A5/2 F#5/2|E5/3 C#5/1|D5/2 B4/2|E5/4"
    for k in range(3):
        chords(s,P,b,4,D);chords(s,P,b,4,low(s,[0],38,.24))
        if k:mel(s,M,b,lambda m,d,v:bell(m,d,v,2),0,.42,1,0,.6,.02)
        if k==2:mel(s,M,b+0,lambda m,d,v:flute(m-12,d,v,.6),0,.36,.98,-.2,.6,.03)
        for i in range(24):
            r=rng.randint(0,32)+rng.choice([0,.5]);c=bars(P)[int(r//4)][0];s.put(b+r,bell(rng.choice(voice(c,78))+rng.choice([0,12]),1,rng.uniform(.10,.24),0),rng.uniform(-.8,.8),.8,.05)
        b+=32
    chords(s,"Gmaj9|Asus4|Dmaj9|Dmaj9",b,4,D);b+=16
    return s.done(4.6,5200,6.)
def boat():
    s=Song(92,192);P="G|D/F#|Em|C|G|C|Am7|D7";P2="G|D/F#|Em|C|G|C|D7|G";bx=lambda m,d,v:bell(m+12,d,v,1);n=3
    A="B4/2 D5/1|A4/2 D5/1|G4/1 B4/1 E5/1|E5/3|D5/2 B4/1|C5/1 E5/1 G5/1|E5/1 C5/1 A4/1|D5/3";A2="B4/2 D5/1|A4/2 D5/1|G4/1 B4/1 E5/1|G5/3|D5/2 B4/1|E5/1 C5/1 E5/1|D5/1 C5/1 A4/1|G4/3"
    B="E5/2 G5/1|F#5/1 E5/1 D5/1|E5/2 C5/1|B4/3|C5/1 D5/1 E5/1|D5/1 B4/1 G4/1|A4/1 B4/1 C5/1|D5/3";PB="Em|Bm|C|G|C|G/B|Am7|D7"
    W=arp(s,lambda m,d,v:bell(m,d,v,1),['b',1,2],67,1.,.26,-.2,.4,55);C=comp(s,lambda m,d,v:pluck(m,d,v,.35),[1,2],55,.8,.20,.25,.3,.012);O=low(s,[0],40,.32,0,False);b=chords(s,"G|C|G|D7",0,n,W)
    for k,(p,m) in enumerate(((P,A),(P2,A2),(PB,B),(P2,A2),(PB,B),(P2,A2))):
        chords(s,p,b,n,W);mel(s,m,b,bx,0,.50,1,.1,.45)
        if k>=2:chords(s,p,b,n,C);chords(s,p,b,n,O)
        if k>=3:chords(s,p,b,n,padder(s,55,.34,1700,1.,strings))
        if k==4:mel(s,m,b,lambda m,d,v:flute(m,d,v,.5),0,.40,.96,-.2,.4)
        b+=24
    b=chords(s,"C|G/B|Am7 D7|G",b,n,W);s.put(b,bell(91,3,.4,1),0,.6);s.put(b,bell(79,3,.35,1),0,.6);return s.done(2.8,7000)
def road():
    s=Song(100,232);g=lambda m,d,v:pluck(m,d,v,.55);P="D|A/C#|Bm7|G|D|A/C#|G|Asus4 A";B="Bm7|G|D|A|Bm7|G|Em7|Asus4 A"
    A="F#4/1 A4/.5 D5/1.5 E5/1|E5/1.5 C#5/.5 A4/2|D5/1 F#5/.5 E5/1.5 D5/1|B4/3 A4/1|F#4/1 A4/.5 D5/1.5 F#5/1|E5/1.5 D5/.5 C#5/2|B4/1 D5/1 E5/.5 D5/1.5|E5/4"
    M="F#5/1.5 E5/.5 D5/1 B4/1|D5/1.5 B4/.5 G4/2|A4/1 D5/1 F#5/1 A5/1|E5/4|F#5/1.5 E5/.5 D5/1 F#5/1|G5/1.5 F#5/.5 D5/2|E5/1 G5/1 F#5/1 E5/1|E5/4"
    L=arp(s,g,['b',2,3,1,'b',2,4,2],57,.5,.42,-.3,.2,43);C=comp(s,g,[0,1,1.5,2.5,3,3.5],55,.45,.22,.45,.18,.010);O=low(s,[0,1.5,2],38,.50);b=chords(s,"D|G|D|A",0,4,L)
    wh=lambda m,d,v:mallet(m,d,v);fl=lambda m,d,v:flute(m,d,v,.35)
    for k,(p,m,i) in enumerate(((P,A,g),(P,A,fl),(B,M,fl),(P,A,g),(B,M,fl),(P,A,wh))):
        chords(s,p,b,4,L)
        if k:chords(s,p,b,4,O);beat(s,b,8,{shaker:([0,.5,1,1.5,2,2.5,3,3.5],.42,.35),KS:([0,2.5],.42,0)})
        if k>1:chords(s,p,b,4,C);beat(s,b,8,{clap:([1,3],.26,-.1)})
        if k in(2,4):chords(s,p,b,4,padder(s,57,.34,1900,1.,strings))
        mel(s,m,b,i,12 if i is wh else 0,.66 if i is g else .50,.97,.1,.28);
        if k==5:mel(s,m,b,g,0,.4,1,-.2,.25)
        b+=32
    chords(s,"G|A|D|D",b,4,L);b+=16;[s.put(b+i*.06,pluck(m,4,.5,.5),(i-3)*.1,.4) for i,m in enumerate((38,45,50,54,57,62))];return s.done(1.9,6200)
def lights():
    s=Song(112,256);bx=lambda m,d,v:bell(m,d,v,1);P="F|Dm|Bb|C|F|Dm|Bb C|F";B="Bb|C|Am|Dm|Bb|F/A|Gm7|C7"
    A="C5/1 F5/1 A5/1.5 G5/.5|F5/2 D5/2|D5/1 F5/1 Bb5/1.5 A5/.5|G5/4|A5/1 G5/.5 F5/.5 C5/1 F5/1|A5/2 F5/1 D5/1|D5/1 F5/1 E5/1 G5/1|F5/4"
    M="D5/1.5 F5/.5 Bb5/2|A5/1 G5/1 E5/2|C5/1.5 E5/.5 A5/2|F5/4|D5/1 F5/1 Bb5/1 A5/1|C6/2 A5/2|Bb5/1 A5/1 G5/1 F5/1|G5/4"
    C=comp(s,lambda m,d,v:pluck(m,d,v,.45),[1,3],57,.5,.26,-.35,.2,.008);O=low(s,[0,2],41,.52);J={sleigh:([0,1,2,3],.75,.3)};beat(s,0,4,J);b=chords(s,"F|Bb|F|C",0,4,arp(s,bx,[0,2,3,4],72,1.,.30,.1,.4))
    for k,(p,m) in enumerate(((P,A),(P,A),(B,M),(P,A),(B,M),(P,A),(P,A))):
        chords(s,p,b,4,C);chords(s,p,b,4,O);beat(s,b,8,{sleigh:([0,.5,1,1.5,2,2.5,3,3.5] if k%2 else [0,1,2,3],.70,.3)});mel(s,m,b,bx,12,.48,1,.12,.42)
        if k>=1:beat(s,b,8,{KS:([0,2],.34,0),brush:([1,3],.42,-.2)})
        if k>=2:chords(s,p,b,4,padder(s,53,.42,2300,1.,strings))
        if k in(3,5,6):mel(s,m,b,lambda m,d,v:strings([m],d,v,a=.08,r=.2,cut=3400),0,.62,.95,0,.35,.01,2.0)
        if k==4:mel(s,m,b,lambda m,d,v:flute(m,d,v,.35),0,.5,.95,-.2,.35)
        b+=32
    b=chords(s,"Bb|C|F|F",b,4,arp(s,bx,[0,1,2,3],77,1.,.32,.1,.45));s.put(b,bell(89,3,.5,0),0,.6);s.put(b,strings([53,60,65,69],3,.5),0,.4);return s.done(2.4,7500)
def window():
    s=Song(108,236,5,.0);mr=lambda m,d,v:mallet(m,d,v);P="Am7|F|C|G|Am7|F|C/E|G";B="Dm7|Am7|F|C|Dm7|Am7|F|Gsus4 G"
    A="E5/1.5 C5/.5 A4/1 C5/1|A4/1.5 C5/.5 F5/2|E5/1 G5/1 E5/.5 D5/.5 C5/1|D5/4|E5/1.5 C5/.5 A4/1 E5/1|F5/1.5 E5/.5 C5/2|G5/1 E5/1 D5/1 C5/1|D5/4"
    M="F5/1.5 E5/.5 D5/2|E5/1.5 D5/.5 C5/2|A4/1 C5/1 F5/1 A5/1|G5/4|F5/1.5 E5/.5 D5/1 A5/1|G5/1.5 E5/.5 C5/2|A5/1 G5/1 F5/1 E5/1|D5/4"
    L=arp(s,mr,[0,2,1,3,2,4,3,1],60,.5,.32,-.35,.22,ring=1.);L2=arp(s,mr,[3,None,4,None,2,3,None,2],60,.5,.24,.45,.25,ring=1.);O=low(s,[0,1,2,3],33,.42,0,False);tr={brush:([0,.5,.75,1,1.5,1.75,2,2.5,2.75,3,3.5,3.75],.30,.15),KS:([0,2],.38,0)}
    b=chords(s,"Am7|F|C|G",0,4,L);beat(s,0,4,{brush:([0,.5,.75,1,1.5,1.75,2,2.5,2.75,3,3.5,3.75],.22,.15)});pn=lambda m,d,v:piano(m,d,v,1.05)
    for k,(p,m) in enumerate(((P,None),(P,A),(B,M),(P,A),(B,M),(P,A))):
        chords(s,p,b,4,L);chords(s,p,b,4,O);beat(s,b,8,tr)
        if k!=1:chords(s,p,b,4,L2)
        if k>1:chords(s,p,b,4,padder(s,57,.42,1500))
        if m:mel(s,m,b,pn if k!=4 else (lambda m,d,v:reed(m,d,v)),0,.58,.96,.08,.28)
        b+=32
    chords(s,"F|G|Am7|Am7",b,4,L);beat(s,b,3,{brush:([0,.5,.75,1,1.5,1.75,2,2.5,2.75,3,3.5,3.75],.18,.15)});b+=16;s.put(b,pad([57,60,64,67],3,.5),0,.4);return s.done(1.8,5600,5.)
def happy():
    s=Song(120,264,4,.10);u=lambda m,d,v:pluck(m,d,v,.7,(260,520),.55);P="C|G|Am|F|C|G|F G|C";B="F|C|Dm|G|F|Em Am|Dm|G"
    A="G4/.5 C5/.5 E5/1 E5/.5 D5/.5 C5/1|D5/1 B4/.5 G4/1.5 -/1|A4/.5 C5/.5 E5/1 E5/.5 D5/.5 C5/1|A4/3 -/1|G4/.5 C5/.5 E5/1 G5/.5 E5/.5 C5/1|D5/1 G5/1 D5/1 B4/1|A4/.5 C5/.5 F5/1 D5/.5 B4/.5 G4/1|C5/3 -/1"
    M="A5/1 F5/.5 C5/1.5 F5/1|G5/1 E5/.5 C5/2.5|F5/1 D5/.5 A4/1.5 D5/1|B4/2 G4/2|A5/1 F5/.5 C5/1.5 F5/1|G5/1 B5/1 A5/1 E5/1|F5/1 E5/1 D5/1 C5/1|D5/3 -/1"
    C=comp(s,u,[0,1,1.5,2.5,3,3.5],60,.28,.32,-.3,.12,.011);O=low(s,[0,1.5,2,3],36,.52);w=lambda m,d,v:mallet(m+12,d,v);wh=lambda m,d,v:flute(m+12,d,v,.25,.6)
    b=chords(s,"C|F|C|G",0,4,C)
    for k,(p,m,i) in enumerate(((P,A,w),(P,A,wh),(B,M,w),(P,A,wh),(B,M,wh),(P,A,w),(P,A,wh))):
        chords(s,p,b,4,C);chords(s,p,b,4,O);beat(s,b,8,{K:([0,2],.46,0),clap:([1,3],.42,.05),shaker:([0,.5,1,1.5,2,2.5,3,3.5],.34,.4)} if k else {clap:([1,3],.36,.05)});mel(s,m,b,i,0,.52,.8,.15,.22)
        if k in(2,4):chords(s,p,b,4,padder(s,60,.26,2300,1.,strings))
        if k>=5:mel(s,m,b,u,0,.4,.9,-.15,.2)
        b+=32
    for i,m in enumerate((60,64,67,72)):s.put(b+i*.02,u(m,1.5,.6),(i-1)*.1,.3)
    s.put(b,bass(36,1,.6));s.put(b,mallet(84,1,.5),.2,.3);return s.done(1.3,7500,1.)
def golden():
    s=Song(72,180);P="F|C/E|Dm|Bb|F/A|Gm7|Bb|C";P2="F|C/E|Dm|Bb|F/A|Gm7|Csus4 C|F";B="Bb|C|Am7|Dm|Gm7|C7|F|A7";pn=lambda m,d,v:piano(m,d,v,1.1)
    A="A4/1 C5/1 F5/2|E5/1.5 D5/.5 C5/2|D5/1 F5/1 A5/2|G5/1 F5/1 D5/2|C5/1 F5/1 A5/1 C6/1|Bb5/2 G5/2|F5/1 D5/1 Bb4/1 D5/1|E5/2 G5/2";A2="A4/1 C5/1 F5/2|E5/1.5 D5/.5 C5/2|D5/1 F5/1 A5/2|G5/1 F5/1 D5/2|C5/1 F5/1 A5/1 C6/1|Bb5/1 A5/1 G5/1 D5/1|F5/1.5 G5/.5 E5/2|F5/4"
    M="D5/1 F5/1 Bb5/2|A5/1 G5/1 E5/2|C5/1 E5/1 A5/1 G5/1|F5/4|D5/1 G5/1 Bb5/1 A5/1|G5/2 Bb5/2|A5/4|G5/2 E5/2"
    L=arp(s,pn,['b',1,2,3,4,3,2,1],55,.5,.32,-.15,.32,41);b=chords(s,"F|Bb|F|C",0,4,L);vl=lambda m,d,v:strings([m],d,v,a=.16,r=.35,cut=3000)
    for k,(p,m) in enumerate(((P,A),(P2,A2),(B,M),(P,A),(P2,A2))):
        chords(s,p,b,4,L);
        if k:chords(s,p,b,4,padder(s,50,.40+.08*(k>1),1500,1.,strings));chords(s,p,b,4,low(s,[0],36,.34))
        if k in(0,1,3):mel(s,m,b,pn,0,.60,.99,.1,.32)
        if k in(2,3,4):mel(s,m,b,vl,0,.68,1.02,-.08,.4,.02,2.1)
        if k==4:mel(s,m,b,pn,12,.36,.99,.2,.4)
        b+=32
    [s.put(b+i*.5,pn(m,4,.42),(i-2)*.1,.4) for i,m in enumerate((41,53,60,65,69,77))];s.put(b,strings([53,57,60],5,.4),0,.4);return s.done(3.,5200)
def dance():
    s=Song(120,288,3);P="Am|F|C|G";R1="E5/.5 E5/.5 -/.5 E5/.5 G5/1 E5/1|C5/.5 C5/.5 -/.5 C5/.5 F5/1 E5/1|G5/.5 G5/.5 -/.5 G5/.5 E5/1 C5/1|D5/1.5 B4/.5 D5/2";R2="A5/1 G5/.5 E5/1.5 G5/1|F5/1 E5/.5 C5/2.5|G5/1 E5/.5 C5/1.5 E5/1|D5/1 E5/.5 D5/1 B4/1.5"
    pl=lambda m,d,v:mallet(m,d,v)+0;st=lambda c,b,d:[s.put(b+o,pad(voice(c,57),.12,v,3200,.004,.16),0,.18,.003,2.0) for o,v in((.5,.6),(1.5,.6),(2.5,.6),(3.25,.45),(3.5,.55))]
    BL=lambda c,b,d:[s.put(b+o,bass(near(ch(c)[2],33)+(12 if j%2 else 0),.24*s.b*2,.62,1),0,.02,.002) for j,o in enumerate((.5,.75,1.5,1.75,2.5,2.75,3.5,3.75))]
    L=arp(s,pl,[0,2,3,4,3,2,4,3],64,.5,.26,-.4,.3,ring=.8);duck=np.ones(s.n);b=0;ks=[]
    def four(b,n,full=1):
        beat(s,b,n,{K:([0,1,2,3],.78,0),HO:([.5,1.5,2.5,3.5],.40,.25)});ks.extend(b+i for i in range(4*n))
        if full:beat(s,b,n,{clap:([1,3],.52,0),hat:([0,.25,.75,1,1.25,1.75,2,2.25,2.75,3,3.25,3.75],.24,-.3)})
    for k,(ld,dr,ba,stb,ar,pd) in enumerate(((0,0,0,0,1,1),(0,1,0,0,1,1),(1,2,1,0,1,0),(1,2,1,1,1,0),(0,0,0,0,1,1),(2,2,1,1,0,1),(2,2,1,1,1,1),(0,1,1,0,1,1),(1,2,1,1,1,1))):
        for r in range(2):
            bb=b+r*16
            if ar:chords(s,P,bb,4,L)
            if pd:chords(s,P,bb,4,padder(s,52,.42,1500))
            if stb:chords(s,P,bb,4,st)
            if ba:chords(s,P,bb,4,BL)
            if ld:mel(s,(R1,R2)[ld-1],bb,lambda m,d,v:mallet(m+12,d,v)+.6*bell(m,d,v,2)[:int(1.3*R)],0,.52,.8,.05,.3,.004)
        if dr:four(b,8,dr>1)
        if k in(1,4,7):s.put(b+28,swell(4*s.b,.6),0,.3,0)
        b+=32
    s.put(b,kick(.8));s.put(b,pad([57,60,64],1.,.6),0,.5);e=int(.24*s.b*4*R)
    for q in ks:
        i=int(s.T(q)*R);n=int(s.b*R*.9);duck[i:i+n]=np.minimum(duck[i:i+n],.62+.38*np.clip(np.arange(len(duck[i:i+n]))/(n*.55),0,1)**1.5)
    return s.done(1.4,7600,2.5,duck)
def cafe():
    s=Song(138,288,4);P="Am|E7|E7|Am|Dm|Am|B7|E7";P2="Am|E7|E7|Am|Dm|Am|E7|Am";B="F|C|G7|C|Dm|Am|B7|E7"
    A="E5/2 D#5/1|E5/1 D5/1 B4/1|G#4/2 B4/1|A4/3|F5/2 E5/1|C5/1 A4/1 C5/1|B4/1 A4/1 F#4/1|G#4/3";A2="E5/2 D#5/1|E5/1 D5/1 B4/1|G#4/2 B4/1|A4/3|F5/2 E5/1|C5/1 A4/1 C5/1|B4/1 G#4/1 B4/1|A4/3"
    M="A5/2 G5/1|G5/1 E5/1 C5/1|D5/1 F5/1 B5/1|G5/3|F5/2 A5/1|E5/2 C5/1|D#5/1 F#5/1 A5/1|G#5/3";g=lambda m,d,v:pluck(m,d,v,.45,(110,230),.5);rd=lambda m,d,v:reed(m,d,v)
    C=comp(s,g,[1,2],57,.35,.34,-.3,.14,.012);O=low(s,[0],40,.60,0,False);b=chords(s,"Am|Am|E7|E7",0,3,C);chords(s,"Am|Am|E7|E7",0,3,O)
    for k,(p,m) in enumerate(((P,A),(P2,A2),(B,M),(P2,A2),(P,None),(P2,None),(B,M),(P,A),(P2,A2))):
        chords(s,p,b,3,C);chords(s,p,b,3,O);beat(s,b,8,{brush:([1,2],.34,.2)},3)
        if m:mel(s,m,b,rd if k not in(1,6) else (lambda m,d,v:pluck(m,d,v,.6)),0,.60,.9,.12,.2)
        else:
            for i,br in enumerate(bars(p)):
                vs=voice(br[0],69);[s.put(b+i*3+j*.5,pluck(vs[(j+i)%len(vs)]+(12 if j in(2,3) else 0),.4,.46,.6),.15,.2) for j in range(6) if rng.rand()<.86]
        if k in(2,7,8):chords(s,p,b,3,padder(s,57,.24,1900,1.,strings))
        b+=24
    s.put(b,bass(45,1,.6));[s.put(b+i*.02,g(m,1.5,.5),0,.3) for i,m in enumerate((57,60,64,69))];s.put(b,reed(69,1.2,.5),.1,.3);return s.done(1.2,5200,1.5)
def sky():
    s=Song(90,212,6);P="Em|C|G|D";B="C|D|Em|G/B|C|D|G|D";pn=lambda m,d,v:piano(m,d,v,.95);b=0
    M="E5/2 B4/1 G5/1|E5/3 D5/1|D5/2 B4/1 D5/1|A4/4";M2="G5/2 F#5/1 E5/1|C5/2 E5/2|D5/1 G5/1 B5/2|A5/4";H="E5/2 G5/2|F#5/2 A5/2|G5/3 B5/1|D5/4|E5/2 C6/2|A5/2 F#5/2|B5/4|A5/4";br=lambda m,d,v:strings([m-12,m],d,v,a=.10,r=.35,cut=2300)
    L=arp(s,pn,[0,2,3,2,4,2,3,2],59,.5,.34,-.15,.35);S8=lambda c,b,d:[s.put(b+o,strings([near(ch(c)[2],40),near(ch(c)[2],52)],.16,.5 if o%1 else .68,a=.02,r=.10,cut=2200),0,.25,.004,1.7) for o in np.arange(0,d,.5)]
    for k in range(6):
        big=k>=3
        if k<4:
            for r in(0,1):
                chords(s,P,b+16*r,4,L);chords(s,P,b+16*r,4,padder(s,52,.38+.10*k,1100+400*k,1.,strings if k else pad))
                if k:mel(s,(M,M2)[r],b+16*r,pn if k<3 else br,0,.6,1.,.05,.38,.01,1. if k<3 else 1.9)
        else:chords(s,B,b,4,L);chords(s,B,b,4,padder(s,52,.72,2500,1.,strings));mel(s,H,b,br,0,.76,1.,0,.4,.01,2.2);mel(s,H,b,pn,12,.38,1,.2,.4)
        if k==5:break
        if k>=2:
            for r in((0,1) if k<4 else (0,)):chords(s,P if k<4 else B,b+16*r,4,S8)
            for i in range(8):s.put(b+i*4,tom(36,.55+.1*big),0,.4);s.put(b+i*4+2.5,tom(38,.34),-.2,.4);(big and [s.put(b+i*4+o,tom(43,.40),.25,.4) for o in(1,3,3.5)])
        if k in(2,3):s.put(b+28,swell(4*s.b,.8),0,.4,0)
        b+=32
    b+=32;s.put(b,strings([40,52,55,59,64],6*s.b,.6),0,.5);[s.put(b+i*.3,pn(m,5,.4),(i-2)*.1,.5) for i,m in enumerate((52,59,64,67,71,76))];s.put(b,tom(36,.5),0,.5);return s.done(3.6,5600,4.5)
S=[("Morning Light",morning),("River Lanterns",river),("Quiet Stars",stars),("Paper Boat",boat),("On the Road",road),("Little Lights",lights),("Window Seat",window),("Happy Days",happy),("Golden Hour",golden),("Dance Together",dance),("Old Cafe",cafe),("Big Sky",sky)]
if __name__=="__main__":
    os.makedirs("wav",exist_ok=True)
    for i,(n,f) in enumerate(S):
        if len(sys.argv)>1 and str(i+1) not in sys.argv[1:]:continue
        rng.seed(100+i);x=f();k=np.abs(x[:,0]).max();w=wave.open(f"wav/{i+1:02d} {n}.wav","wb");w.setnchannels(2);w.setsampwidth(2);w.setframerate(R);w.writeframes((np.clip(x,-1,1)*32767).astype("<i2").tobytes());w.close();print(f"{i+1:2d} {n:16s} {len(x)/R:6.1f} s  peak {k:.2f}",flush=True)
