# small synthesizer: every sound is computed here, nothing is sampled or downloaded
import numpy as np
from scipy.signal import lfilter, butter, sosfilt, fftconvolve
R=48000
rng=np.random.RandomState(1)
def hz(m):return 440.*2**((m-69)/12.)
def t_(d):return np.arange(int(d*R))/R
def env(n,a,r):
    e=np.ones(n);na=max(1,min(n//2,int(a*R)));nr=max(1,min(n//2,int(r*R)));e[:na]=.5-.5*np.cos(np.pi*np.arange(na)/na);e[-nr:]*=.5+.5*np.cos(np.pi*np.arange(nr)/nr);return e
def lp(x,f,o=2):return sosfilt(butter(o,min(f/(R/2),.98),output='sos'),x)
def hp(x,f,o=2):return sosfilt(butter(o,f/(R/2),'high',output='sos'),x)
def bp(x,a,b):return sosfilt(butter(2,[a/(R/2),min(b/(R/2),.98)],'band',output='sos'),x)
def piano(m,d,v=.7,soft=1.):
    f=hz(m);L=min(d+1.6,7.);t=t_(L);x=np.zeros(len(t));B=.00025*2**((m-60)/18.);base=2.6*2**(-(m-60)/20.)
    for k in range(1,int(min(18,9000/f))+1):
        fk=f*k*np.sqrt(1+B*k*k);a=(1./k**1.15)*np.exp(-(k-1)*(.42-.24*v)*soft)*(1 if k%7 else .3);T=base/(1+.33*(k-1))
        ph=rng.rand()*6.28;x+=a*(.72*np.exp(-t/(T*.35))+.28*np.exp(-t/(T*1.7)))*np.sin(2*np.pi*fk*t+ph)
        if k<5:x+=a*.35*np.exp(-t/T)*np.sin(2*np.pi*fk*1.0009*t+ph*2)
    h=lp(rng.randn(int(.03*R)),900)*np.exp(-np.arange(int(.03*R))/(.006*R));x[:len(h)]+=h*.10*v
    g=np.ones(len(t));i=int(d*R);n=len(t)-i;g[i:]=np.exp(-np.arange(n)/(.22*R));at=int(.0025*R);g[:at]*=np.arange(at)/at;return x*g*env(len(t),.001,.08)*v*.36
def pluck(m,d,v=.7,bright=.5,body=(110,230),decay=1.):
    f=hz(m);N=R/f-.5;n0=int(N);fr=N-n0;L=min(d+1.2,5.);n=int(L*R);ex=np.zeros(n);b=rng.uniform(-1,1,n0+2);b=lp(b,1200+9000*bright*v,1);p=max(1,int((n0+2)*.17));b=b-np.roll(b,p)*.85;ex[:n0+2]=b
    g=np.exp(-6.9/(f*(3.4*decay*2**(-(m-55)/22.))));s=.5+.18*(1-bright);a=np.zeros(n0+3);a[0]=1;c=np.convolve([1-s*.5,s*.5],[1-fr,fr])*g;a[n0:n0+3]-=c;y=lfilter([1.],a,ex)
    y=y+.5*bp(y,body[0]*.8,body[0]*1.3)+.35*bp(y,body[1]*.8,body[1]*1.3);e=np.ones(n);i=int(d*R)
    if i<n:e[i:]=np.exp(-np.arange(n-i)/(.10*R))
    y=y*e*env(n,.0006,.05);return y/(np.abs(y).max()+1e-9)*v*.42
def zither(m,d,v=.7,bend=0.):
    y=pluck(m,d+1.4,v,.95,(300,620),1.5);n=len(y)
    if bend or d>.8:
        t=np.arange(n)/R;dep=.0035*np.clip((t-.25)/.4,0,1);w=t+dep/(2*np.pi*5.2)*np.sin(2*np.pi*5.2*t)*1.+(-bend*.055*np.exp(-t/.07)*.07);y=np.interp(np.clip(w,0,t[-1]),t,y)
    return y
def flute(m,d,v=.7,breath=.5,vib=1.):
    f=hz(m);t=t_(d+.14);n=len(t);vd=.0045*vib*np.clip((t-.30)/.6,0,1);ph=2*np.pi*f*np.cumsum(1+vd*np.sin(2*np.pi*(4.9+.2*np.sin(t))*t)-.012*np.exp(-t/.035))/R;am=1+.10*vib*np.clip((t-.3)/.6,0,1)*np.sin(2*np.pi*4.9*t+1)
    x=np.sin(ph)+.34*v*np.sin(2*ph+.4)+.13*v*np.sin(3*ph)+.05*np.sin(4*ph);nz=bp(rng.randn(n),f*.8,min(f*3.2,9000));nz/=nz.std();x=x*am+breath*(.05+.16*np.exp(-t/.05))*nz
    e=env(n,.055,.13)*(1-.12*np.exp(-t/.2));return x*e*v*.135
def pad(ns,d,v=.5,cut=1100,a=1.2,r=1.6,sweep=.4):
    n=int((d+r)*R);t=np.arange(n)/R;o=np.zeros((n,2))
    for m in ns:
        f=hz(m)
        for j in range(5):
            dt=2**((j-2)*.055/12+rng.uniform(-.01,.01)/12);ph=(f*dt*t+rng.rand())%1.;w=2*ph-1;p=.5+.42*(j-2)/2.;o[:,0]+=w*np.cos(p*1.57);o[:,1]+=w*np.sin(p*1.57)
    for c in(0,1):
        a1,b1=lp(o[:,c],cut*(1-sweep*.5)),lp(o[:,c],cut*(1+sweep));k=.5+.5*np.sin(2*np.pi*t/9.+c);o[:,c]=a1*(1-k)+b1*k
    return o*env(n,a,r)[:,None]*v*.05/np.sqrt(len(ns))
def strings(ns,d,v=.6,a=.35,r=.7,cut=2600):
    n=int((d+r)*R);t=np.arange(n)/R;o=np.zeros((n,2))
    for m in ns:
        f=hz(m)
        for j in range(6):
            vb=1+.0028*np.clip(t/.5,0,1)*np.sin(2*np.pi*(5+.35*j)*t+j*1.7);ph=(np.cumsum(f*vb*2**(rng.uniform(-.07,.07)/12))/R+rng.rand())%1.;w=2*ph-1;p=rng.uniform(.15,.85);o[:,0]+=w*np.cos(p*1.57);o[:,1]+=w*np.sin(p*1.57)
    for c in(0,1):x=lp(o[:,c],cut*(.6+.6*v),2);o[:,c]=x+.5*bp(x,320,560)+.25*bp(x,1000,1500)
    return hp(o.T,90).T*env(n,a,r)[:,None]*v*.038/np.sqrt(len(ns))
def bell(m,d,v=.6,kind=0):
    f=hz(m);L=[3.2,1.5,2.4][kind];t=t_(L);P=[[(1,1,1.),(2.756,.45,.4),(5.404,.22,.18),(8.93,.10,.08)],[(1,1,1.),(3.01,.28,.25),(5.8,.12,.10)],[(1,1,1.),(2,.30,.7),(4.02,.22,.35),(6.3,.08,.15)]][kind]
    x=sum(a*np.exp(-t/(L*.36*T*2**(-(m-76)/30.)))*np.sin(2*np.pi*f*k*t+i) for i,(k,a,T) in enumerate(P) if f*k<18000);x[:int(.008*R)]+=hp(rng.randn(int(.008*R)),4000)*.05*np.linspace(1,0,int(.008*R));return x*env(len(t),.0008,.1)*v*.22
def mallet(m,d,v=.6):
    f=hz(m);t=t_(1.3);x=np.exp(-t/(.34*2**(-(m-64)/26.)))*np.sin(2*np.pi*f*t)+.32*np.exp(-t/.05)*np.sin(2*np.pi*f*3.98*t)+.10*np.exp(-t/.02)*np.sin(2*np.pi*f*9.2*t);k=int(.012*R);x[:k]+=lp(rng.randn(k),1500)*.2*np.linspace(1,0,k);return x*env(len(t),.001,.08)*v*.34
def reed(m,d,v=.5): # accordion-like
    f=hz(m);t=t_(d+.09);x=np.zeros(len(t))
    for dt in(-.06,0,.07):
        ph=2*np.pi*f*2**(dt/12)*t+rng.rand()*6
        for k,a in enumerate([1,.55,.42,.28,.20,.13,.09,.06],1):
            if f*k<12000:x+=a*np.sin(k*ph)
    return lp(x,3800)*env(len(t),.045,.09)*(1+.05*np.sin(2*np.pi*5.6*t))*v*.085
def bass(m,d,v=.7,kind=0):
    f=hz(m);t=t_(d+.12);x=np.sin(2*np.pi*f*t)+.55*np.exp(-t/.45)*np.sin(4*np.pi*f*t)+.26*np.exp(-t/.2)*np.sin(6*np.pi*f*t);
    if kind==1:x=np.tanh(1.7*x)*.8
    return x*(np.exp(-t/1.3) if kind==0 else np.exp(-t/2.5))*env(len(t),.004,.10)*v*.27
def kick(v=.8,soft=0.):
    t=t_(.42);f=46+(110-60*soft)*np.exp(-t/.032);return (np.sin(2*np.pi*np.cumsum(f)/R)*np.exp(-t/(.13+.04*soft))+(1-soft)*.10*np.exp(-t/.003)*rng.randn(len(t)))*env(len(t),.001,.05)*v*.62
def hat(v=.4,o=0):
    t=t_(.05 if not o else .26);return hp(rng.randn(len(t)),7600,4)*np.exp(-t/(.016 if not o else .09))*v*.16
def shaker(v=.4):
    t=t_(.11);return bp(rng.randn(len(t)),4200,10500)*(np.clip(t/.028,0,1)*np.exp(-np.clip(t-.028,0,1)/.022))*v*.30
def brush(v=.4):
    t=t_(.24);return bp(rng.randn(len(t)),1400,8200)*np.exp(-t/.065)*np.clip(t/.004,0,1)*v*.24
def clap(v=.5):
    t=t_(.26);e=sum(np.where(t>=q,np.exp(-(t-q)/.0075),0) for q in(0,.011,.023))+np.where(t>=.03,.8*np.exp(-(t-.03)/.055),0);return bp(rng.randn(len(t)),850,3900)*e*v*.26
def snare(v=.5):
    t=t_(.24);return (bp(rng.randn(len(t)),1600,8500)*np.exp(-t/.07)*.55+np.sin(2*np.pi*190*t)*np.exp(-t/.045)*.5)*v*.36
def sleigh(v=.4):
    t=t_(.22);return sum(np.sin(2*np.pi*f*t+f) for f in(5230,6410,7320,8890,9640))*np.exp(-t/.05)*(.6+.4*np.abs(np.sin(2*np.pi*34*t)))*np.clip(t/.004,0,1)*v*.034
def tom(m,v=.6):
    t=t_(.8);f=hz(m)*(1+.35*np.exp(-t/.05));return (np.sin(2*np.pi*np.cumsum(f)/R)*np.exp(-t/.22)+.12*lp(rng.randn(len(t)),700)*np.exp(-t/.05))*v*.55
def swell(d,v=.4):
    t=t_(d);return hp(rng.randn(len(t)),2600)*(t/d)**3*v*.11*env(len(t),.01,.05)
class Song:
    def __init__(s,bpm,beats,tail=5.,swing=0.):s.b=60./bpm;s.n=int((beats*s.b+tail)*R);s.dry=np.zeros((s.n,2));s.wet=np.zeros((s.n,2));s.sw=swing
    def T(s,b):
        f=b%1.
        if s.sw and .4<f<.6:b=b-f+.5+s.sw
        return b*s.b
    def put(s,b,x,pan=0.,send=.25,hum=.006,g=1.):
        i=int((s.T(b)+.03+rng.uniform(0,hum))*R);x=np.asarray(x)*g
        if x.ndim==1:p=(pan+1)*np.pi/4;x=np.stack([x*np.cos(p),x*np.sin(p)],1)*1.2
        e=min(s.n,i+len(x))
        if e>i:s.dry[i:e]+=x[:e-i];s.wet[i:e]+=x[:e-i]*send
    def done(s,size=2.4,dark=5200,fade=4.,duck=None):
        n=int(size*1.5*R);t=np.arange(n)/R;ir=np.stack([lp(rng.randn(n),dark)*np.exp(-6.9*t/size) for _ in(0,1)],1);k=int(.018*R);ir=np.concatenate([np.zeros((k,2)),ir]);ir[k:k+int(.02*R)]*=np.linspace(0,1,int(.02*R))[:,None];ir/=np.sqrt((ir**2).sum(0))
        w=np.stack([fftconvolve(hp(s.wet[:,c],160),ir[:,c])[:s.n] for c in(0,1)],1);x=s.dry+w*1.15
        if duck is not None:x*=duck[:s.n,None]
        x=hp(x.T,28).T;x=x+.75*hp(x.T,3000,1).T+.25*hp(x.T,8000,1).T;q=np.abs(x).max(1);last=np.nonzero(q>q.max()*.004)[0][-1];x=x[:min(len(x),last+int(.6*R))];x/=np.percentile(np.abs(x),99.9)+1e-9;x=np.tanh(x*.92)/np.tanh(.92);f=int(fade*R);x[-f:]*=(.5+.5*np.cos(np.pi*np.arange(f)/f))[:,None];return (x*.9/max(.9,np.abs(x).max())).astype(np.float32)
