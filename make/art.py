# original artwork for the film styles, drawn by code
import cairocffi as C, numpy as np, cv2, math, random, os
O="assets/st/";os.makedirs(O,exist_ok=True)
def surf(w,h):
    s=C.ImageSurface(C.FORMAT_ARGB32,w,h);return s,C.Context(s)
def arr(s):  # premultiplied BGRA float
    w,h=s.get_width(),s.get_height();return np.frombuffer(s.get_data(),np.uint8).reshape(h,s.get_stride()//4,4)[:,:w].copy()
def save(n,a,q=90):
    if n.endswith("jpg"):cv2.imwrite(O+n,a[:,:,:3],[cv2.IMWRITE_JPEG_QUALITY,q]);return
    f=a.astype(np.float32);al=np.maximum(f[:,:,3:],1e-3);f[:,:,:3]=np.clip(f[:,:,:3]*255/al,0,255);cv2.imwrite(O+n,f.astype(np.uint8),[cv2.IMWRITE_PNG_COMPRESSION,9])
def noise(h,w,s,seed,wrap=False,octs=4):
    r=np.random.RandomState(seed);o=np.zeros((h,w),np.float32);k=1.
    for i in range(octs):
        z=max(2.,s/2**i);gh,gw=max(2,int(h/z)+2),max(2,int(round(w/z)));g=r.randn(gh,gw).astype(np.float32)
        if wrap:g=np.concatenate([g[:,-3:],g,g[:,:3]],1);b=cv2.resize(g,(int(w*(gw+6)/gw),h),interpolation=cv2.INTER_CUBIC);x=int(w*3/gw);b=b[:,x:x+w]
        else:b=cv2.resize(g,(w,h),interpolation=cv2.INTER_CUBIC)
        o+=b*k;k*=.55
    return (o-o.mean())/o.std()
def blur(a,s):return cv2.GaussianBlur(a,(0,0),s)
def rgb(h):return [int(h[i:i+2],16)/255 for i in(1,3,5)]
def tex(a,seed,amt=7,s=40,fine=4): # mottling on what is painted
    h,w=a.shape[:2];n=noise(h,w,s,seed)*amt+np.random.RandomState(seed+1).randn(h,w)*fine
    f=a.astype(np.float32);f[:,:,:3]=np.clip(f[:,:,:3]+n[:,:,None]*(f[:,:,3:]/255.),0,f[:,:,3:]);return f.astype(np.uint8)
def poly(c,p,close=True):
    c.move_to(*p[0]);[c.line_to(*q) for q in p[1:]];close and c.close_path()
def lin(x0,y0,x1,y1,*st):
    g=C.LinearGradient(x0,y0,x1,y1);[g.add_color_stop_rgba(o,*rgb(h),*( [a] )) for o,h,a in st];return g
def rad(x,y,r,*st):
    g=C.RadialGradient(x,y,0,x,y,r);[g.add_color_stop_rgba(o,*rgb(h),a) for o,h,a in st];return g
def rr(c,x,y,w,h,r):
    c.new_sub_path();c.arc(x+w-r,y+r,r,-math.pi/2,0);c.arc(x+w-r,y+h-r,r,0,math.pi/2);c.arc(x+r,y+h-r,r,math.pi/2,math.pi);c.arc(x+r,y+r,r,math.pi,1.5*math.pi);c.close_path()
def under(a,dx,dy,s,op): # soft shadow under
    al=a[:,:,3].astype(np.float32)/255;sh=blur(np.roll(np.roll(al,dy,0),dx,1),s)*op;o=a.astype(np.float32);o[:,:,3]=np.clip(o[:,:,3]+sh*255*(1-al),0,255);return o.astype(np.uint8)

# ---------- 1 garland
def garland():
    w,h=1280,800;y=np.linspace(0,1,h)[:,None];top=np.array([58,34,22.]);mid=np.array([70,40,58.]);bot=np.array([30,34,64.]) # BGR dusk
    g=np.where(y[...,None]<.55,top+(mid-top)*(y[...,None]/.55),mid+(bot-mid)*((y[...,None]-.55)/.45));a=np.repeat(g,w,1).astype(np.float32);a*=1+.10*blur(noise(h,w,260,3),20)[:,:,None]
    # dark leaves far away, out of focus
    r=random.Random(5);l=np.zeros((h,w),np.float32)
    for _ in range(170):x,yy=r.random()*w,r.random()*h;cv2.ellipse(l,(int(x),int(yy)),(r.randint(30,90),r.randint(12,34)),r.random()*180,0,360,1,-1,cv2.LINE_AA)
    a*=(1-.30*blur(l,14))[:,:,None]
    for i in range(95):
        x,yy=int(r.random()*w),int(r.random()**.8*h);R=int(r.uniform(9,44));c=r.choice([(110,190,255),(90,165,250),(130,205,255),(120,150,245),(190,190,200),(100,210,240)]);m=np.zeros((h,w),np.float32);cv2.circle(m,(x,yy),R,1,-1,cv2.LINE_AA);e=np.zeros_like(m);cv2.circle(e,(x,yy),R-1,1,2,cv2.LINE_AA);m=blur(m,1.6)*.8+blur(e,1.5)*.35;k=r.uniform(.10,.46)
        a+=m[:,:,None]*np.array(c,np.float32)*k
    a+=np.random.RandomState(1).randn(h,w,1)*1.3;save("bokeh.jpg",np.clip(a,0,255).astype(np.uint8),88)
    s,c=surf(110,280)
    for dx,t in((0,0),(1,1)):
        x=22+dx*34;poly(c,[(x+3,8),(x+29,8),(x+31,150),(x+27,262),(x+5,262),(x+1,150)]);c.set_source(lin(x,0,x+32,0,(0,"#b98652",1),(.4,"#e8c391",1),(1,"#a97443",1)));c.fill()
        c.set_source_rgba(.45,.28,.14,.35);c.set_line_width(1.2)
        for k in range(4):c.move_to(x+7+k*6,14);c.curve_to(x+4+k*6,90,x+10+k*6,170,x+6+k*6,256);c.stroke()
    c.set_source_rgb(.62,.62,.65);c.set_line_width(7);c.move_to(16,118);c.line_to(94,118);c.stroke();c.set_source_rgb(.86,.86,.9);c.set_line_width(2);c.move_to(16,116);c.line_to(94,116);c.stroke();c.set_source_rgb(.5,.5,.54);c.arc(55,118,12,0,7);c.set_line_width(5);c.stroke();save("pin.png",under(arr(s),3,5,4,.5))
    s,c=surf(120,190);c.rectangle(44,8,32,34);c.set_source(lin(44,0,76,0,(0,"#1d1a18",1),(.35,"#5a5048",1),(1,"#15110f",1)));c.fill()
    c.move_to(46,42);c.curve_to(14,78,10,176,60,178);c.curve_to(110,176,106,78,74,42);c.close_path();c.set_source(rad(60,110,72,(0,"#fffbe6",1),(.35,"#ffe9a8",1),(.75,"#ffb648",.96),(1,"#d97a1c",.9)));c.fill()
    c.set_source_rgba(1,1,.95,.95);c.set_line_width(3);c.move_to(50,60);c.curve_to(40,120,60,90,60,130);c.curve_to(60,90,82,120,70,60);c.stroke();c.set_source_rgba(1,1,1,.55);c.save();c.translate(40,95);c.rotate(.2);c.scale(5,24);c.arc(0,0,1,0,7);c.restore();c.fill();save("bulb.png",arr(s))
# ---------- 2 lanterns
def lanterns():
    w,h=2800,520;s,c=surf(w,h);r=random.Random(8)
    # far hills
    c.move_to(0,h);n=noise(1,w,500,6,True,3)[0]
    for x in range(0,w+1,8):c.line_to(x,250-46*n[x%w])
    c.line_to(w,h);c.close_path();c.set_source_rgba(.075,.10,.19,1);c.fill()
    lights=[]
    def palm(x,y,k):
        c.set_source_rgba(.03,.045,.09,1);c.set_line_width(7*k);c.move_to(x,y);c.curve_to(x+6*k,y-60*k,x-4*k,y-110*k,x+14*k,y-170*k);c.stroke()
        for i in range(11):
            a=math.pi*(1.02+i*.096*1.0)+r.uniform(-.1,.1);L=r.uniform(60,84)*k;X,Y=x+14*k,y-170*k;ex,ey=X+math.cos(a)*L*1.05,Y+math.sin(a)*L*.55+22*k;c.move_to(X,Y);c.curve_to(X+math.cos(a)*L*.5,Y+math.sin(a)*L-14*k,ex,ey-20*k,ex,ey+16*k);c.curve_to(ex-math.cos(a)*10,ey-6*k,X+math.cos(a)*L*.4,Y+math.sin(a)*L*.7,X,Y);c.fill()
    x=0;i=0
    while x<w-60:
        bw=min(r.randint(130,250),w-x);bh=r.randint(105,185);b=h;t=h-bh;col=r.choice([(.16,.12,.13),(.13,.115,.15),(.18,.135,.12),(.11,.11,.16)])
        c.set_source(C.SolidPattern(*col));c.rectangle(x,t,bw,bh);c.fill();ov=16
        c.move_to(x-ov,t+6);c.curve_to(x+bw*.18,t-22,x+bw*.28,t-r.randint(44,64),x+bw*.36,t-58);c.line_to(x+bw*.64,t-58);c.curve_to(x+bw*.72,t-50,x+bw*.82,t-22,x+bw+ov,t+6);c.close_path();c.set_source_rgb(.062,.055,.085);c.fill()
        c.set_source_rgba(1,.72,.35,.10);c.set_line_width(1.2)
        for k in range(1,6):c.move_to(x+bw*.36-k*7*bw/170,t-58+k*11);c.line_to(x+bw*.64+k*7*bw/170,t-58+k*11);c.stroke()
        nw=max(2,int(bw/46));st=bw/nw
        for f in range(2 if bh>140 else 1):
            for k in range(nw):
                X=x+st*(k+.5)-11;Y=t+20+f*66;lit=r.random()<.74;wh=40 if f==0 else 46
                if lit:c.set_source(rad(X+11,Y+wh/2,34,(0,"#ffe3a0",1),(1,"#e8923a",1)))
                else:c.set_source_rgb(.09,.085,.13)
                c.rectangle(X,Y,22,wh);c.fill();c.set_source_rgba(.07,.045,.05,1);c.set_line_width(2.4);c.rectangle(X,Y,22,wh);c.stroke();c.move_to(X+11,Y);c.line_to(X+11,Y+wh);c.stroke()
                if lit:lights.append((X+11,Y+wh/2,26,.30,(90,170,255)))
        # silk lanterns under the eaves
        for k in range(r.randint(2,5)):
            X=x+bw*(k+.7)/5.4;Y=t+13;cc=r.choice([(.95,.25,.16),(1,.62,.16),(.95,.36,.42),(.98,.78,.3)]);c.save();c.translate(X,Y);c.scale(8,9.5);c.arc(0,0,1,0,7);c.restore();c.set_source_rgb(*cc);c.fill();lights.append((X,Y,16,.55,tuple(int(v*255) for v in cc[::-1])))
        x+=bw+r.choice([0,0,8,46]);i+=1
        if r.random()<.5 and x<w-120:palm(x-4,h,r.uniform(.9,1.35))
    c.set_source_rgb(.05,.05,.075);c.rectangle(0,h-16,w,16);c.fill()
    a=arr(s).astype(np.float32);gl=np.zeros((h,w,3),np.float32)
    for X,Y,R,k,cc in lights:
        q=np.zeros((h,w),np.float32) if False else None;x0,x1,y0,y1=int(max(0,X-70)),int(min(w,X+70)),int(max(0,Y-70)),int(min(h,Y+70));yy,xx=np.mgrid[y0:y1,x0:x1];gl[y0:y1,x0:x1]+=(np.exp(-((xx-X)**2+(yy-Y)**2)/(R*R))*k)[:,:,None]*np.array(cc,np.float32)
    a[:,:,:3]=np.clip(a[:,:,:3]+gl*.55*(.25+.75*a[:,:,3:]/255),0,255);a[:,:,3]=np.maximum(a[:,:,3],a[:,:,:3].max(2));
    a[:,:,:3]=blur(a[:,:,:3],.8);a[:,:,3]=blur(a[:,:,3],.8);save("town.png",np.clip(a,0,255).astype(np.uint8))
    for n,(c1,c2,c3) in enumerate([("#fff0b8","#ff9a3c","#c8421c"),("#ffe9d6","#ff7f8d","#b22a58"),("#fffbd0","#ffc53d","#c97a10")]):
        s,c=surf(260,250)
        for k,(x,yy,ro) in enumerate([(130,196,0)]):
            for j in range(9):
                an=math.pi+math.pi*j/8;c.save();c.translate(130,188);c.rotate((j-4)*.30);c.move_to(-17,16);c.curve_to(-34,-34,-10,-66-(4-abs(j-4))*3,0,-80-(4-abs(j-4))*4);c.curve_to(10,-66,34,-34,17,16);c.close_path();c.set_source(lin(0,16,0,-90,(0,c2,1),(.6,c2,1),(1,c3,1)));c.fill_preserve();c.set_source_rgba(.4,.08,.04,.25);c.set_line_width(1.4);c.stroke();c.restore()
        for j in range(7):
            c.save();c.translate(130,206);c.rotate((j-3)*.36);c.move_to(-18,10);c.curve_to(-32,-20,-9,-44,0,-56);c.curve_to(9,-44,32,-20,18,10);c.close_path();c.set_source(lin(0,10,0,-58,(0,c1,1),(.5,c1,1),(1,c2,1)));c.fill_preserve();c.set_source_rgba(.5,.12,.04,.22);c.set_line_width(1.2);c.stroke();c.restore()
        c.set_source(rad(130,176,34,(0,"#ffffff",.95),(.4,"#fff2b0",.6),(1,"#fff2b0",0)));c.arc(130,176,34,0,7);c.fill()
        c.save();c.translate(130,214);c.scale(92,15);c.arc(0,0,1,0,7);c.restore();c.set_source(lin(40,0,220,0,(0,"#1b2a1c",1),(.5,"#3f5b30",1),(1,"#152016",1)));c.fill();save(f"lamp{n}.png",arr(s))
    s,c=surf(1000,190) # raft with lotus leaves under a photo lantern
    c.save();c.translate(500,120);c.scale(486,44);c.arc(0,0,1,0,7);c.restore();c.set_source(lin(0,80,0,165,(0,"#6d4a2c",1),(.45,"#4a2f1c",1),(1,"#1f130c",1)));c.fill()
    c.save();c.translate(500,106);c.scale(478,34);c.arc(0,0,1,0,7);c.restore();c.set_source(lin(20,0,980,0,(0,"#6e4a2b",1),(.5,"#d49a57",1),(1,"#6e4a2b",1)));c.fill()
    for j in range(23):
        x=40+j*41.8;e=1-((x-500)/500)**2;y=112+26*math.sqrt(max(e,0));c.save();c.translate(x,y);c.rotate((x-500)/500*.6);c.move_to(-27,6);c.curve_to(-32,-26,-10,-42,0,-54);c.curve_to(10,-42,32,-26,27,6);c.close_path();c.set_source(lin(0,8,0,-54,(0,"#a32c4b",1),(.5,"#e8718a",1),(1,"#ffd9d8",1)));c.fill_preserve();c.set_source_rgba(.35,.05,.12,.35);c.set_line_width(1.5);c.stroke();c.restore()
    save("raft.png",tex(arr(s),4,4,30,2))
# ---------- 3 pop-up book
def book():
    w,h=900,1080;n=noise(h,w,5,4,octs=2);b=noise(h,w,140,5);a=np.array([44,34,118],np.float32)*(1+.10*n+.07*b)[:,:,None];e=np.minimum.reduce([np.arange(w)[None,:].repeat(h,0),w-1-np.arange(w)[None,:].repeat(h,0),np.arange(h)[:,None].repeat(w,1),h-1-np.arange(h)[:,None].repeat(w,1)]).astype(np.float32);a*=(.62+.38*np.clip(e/60,0,1))[:,:,None]
    a=np.dstack([np.clip(a,0,255),np.full((h,w),255.)]).astype(np.uint8).copy();s=C.ImageSurface.create_for_data(bytearray(np.ascontiguousarray(a).tobytes()),C.FORMAT_ARGB32,w,h,w*4);c=C.Context(s);c.set_source(lin(0,0,w,h,(0,"#f6dc9a",1),(.4,"#b98a3e",1),(.7,"#f3d58c",1),(1,"#a97a30",1)))
    for m,t in((46,7),(64,2)):c.set_line_width(t);rr(c,m,m,w-2*m,h-2*m,26);c.stroke()
    for X,Y,sx,sy in((82,82,1,1),(w-82,82,-1,1),(82,h-82,1,-1),(w-82,h-82,-1,-1)):
        c.save();c.translate(X,Y);c.scale(sx,sy);c.set_line_width(4)
        c.move_to(0,120);c.curve_to(0,40,40,0,120,0);c.stroke();c.move_to(14,86);c.curve_to(60,90,90,60,86,14);c.stroke();c.arc(30,30,12,0,7);c.fill();c.restore()
    save("cover.jpg",arr(s),88)
# ---------- 4 sketchbook
def sketch():
    s,c=surf(110,860) # tip at the bottom middle
    for k,(x0,x1,h1,h2) in enumerate([(27,42,"#c9931a","#e9b437"),(42,68,"#f4c84c","#ffd868"),(68,83,"#b57d12","#d69a22")]):poly(c,[(x0,90),(x1,90),(x1,690+(0 if k==1 else -8)),(x0,690+(0 if k==1 else -8))]);c.set_source(lin(x0,0,x1,0,(0,h1,1),(1,h2,1)));c.fill()
    poly(c,[(27,682),(42,694),(55,686),(68,694),(83,682),(60,812),(50,812)]);c.set_source(lin(27,0,83,0,(0,"#d9b283",1),(.5,"#f1d3a6",1),(1,"#c0935f",1)));c.fill();poly(c,[(48.5,796),(61.5,796),(56,838),(54,838)]);c.set_source_rgb(.17,.17,.19);c.fill()
    c.rectangle(26,58,58,36);c.set_source(lin(26,0,84,0,(0,"#8d8f94",1),(.4,"#eceef2",1),(1,"#83858a",1)));c.fill();c.set_source_rgba(.3,.3,.3,.5);c.set_line_width(2)
    for y in(66,74,82):c.move_to(26,y);c.line_to(84,y);c.stroke()
    rr(c,27,14,56,48,14);c.set_source(lin(27,0,83,0,(0,"#c96b72",1),(.4,"#f2a1a5",1),(1,"#b7565e",1)));c.fill();save("pencil.png",arr(s))
    for i,col in enumerate(["#e9c46a","#8fb8a8","#e2a08c"]):
        s,c=surf(300,92);r=random.Random(i);p=[(6+r.random()*5,y) for y in range(8,86,7)];q=[(294-r.random()*5,y) for y in range(84,6,-7)];poly(c,p+q);c.set_source_rgba(*rgb(col),.78);c.fill();c.set_operator(C.OPERATOR_ATOP);c.set_source_rgba(1,1,1,.32)
        for x in range(-90,300,34):poly(c,[(x,92),(x+13,92),(x+75,0),(x+62,0)]);c.fill()
        save(f"tape{i}.png",tex(arr(s),i,4,20,2))
# ---------- 5 train
def ridge(c,w,h,base,amp,seed,s,octs=4):
    n=noise(1,w,s,seed,True,octs)[0];c.move_to(0,h)
    for x in range(0,w+1,3):c.line_to(x,base-amp*n[x%w])
    c.line_to(w,h);c.close_path();return n
def train():
    w,h=2800,620;s,c=surf(w,h)
    n=ridge(c,w,h,250,70,21,330,5);c.set_source(lin(0,60,0,h,(0,"#8fa3c4",1),(.5,"#a9bdd4",1),(1,"#cfdde6",1)));c.fill()
    a=arr(s).astype(np.float32);sn=noise(h,w,46,8,True);yy=np.arange(h)[:,None];top=(250-70*n)[None,:];d=yy-top;m=np.clip((70+34*sn-d)/22,0,1)*(top<235)*np.clip((235-top)/50,0,1);sh=np.clip(noise(h,w,90,9,True)*.5+.5,0,1);a[:,:,:3]=a[:,:,:3]*(1-.0*sh[:,:,None]);sn2=np.array([250,246,243.])*(0.86+.14*sh[:,:,None]);a[:,:,:3]=a[:,:,:3]*(1-m[:,:,None]*(a[:,:,3:]/255))+sn2*m[:,:,None]*(a[:,:,3:]/255)
    light=cv2.Sobel(blur(noise(h,w,70,10,True),3),cv2.CV_32F,1,0,ksize=5);a[:,:,:3]*=np.clip(1+light[:,:,None]*.22,.86,1.1);a[:,:,:3]=np.minimum(a[:,:,:3],a[:,:,3:]);save("mount.png",a.astype(np.uint8))
    s,c=surf(w,h);
    for k,(b,am,sd,sz,c1,c2) in enumerate([(200,44,31,420,"#7fa37e","#a5be8c"),(300,40,32,360,"#67905c","#93b06a"),(410,34,33,460,"#7da04f","#a9bd66")]):
        nn=ridge(c,w,h,b,am,sd,sz,3);c.set_source(lin(0,b-90,0,b+190,(0,c1,1),(1,c2,1)));c.fill();r=random.Random(k+3)
        for i in range([170,120,60][k]): # woods and hedges
            x=r.random()*w;cl=math.sin(x/ [170,230,300][k]+k)*.5+.5
            if r.random()>cl*1.2:continue
            y=b-am*nn[int(x)%w]+r.uniform(0,[34,52,70][k]);R=r.uniform(6,13)*(1+k*.45)
            for j in range(4):
                c.arc(x+r.uniform(-R,R),y-R*.6+r.uniform(-R*.5,R*.5),R*r.uniform(.6,1),0,7);q=r.uniform(.7,1.05);c.set_source_rgb(.24*q,.42*q,.24*q);c.fill()
        if k==2:
            for i in range(7): # little houses
                x=120+i*395+r.uniform(-60,60);y=b-am*nn[int(x)%w]+46;c.rectangle(x,y-26,44,28);c.set_source_rgb(.97,.93,.86);c.fill();poly(c,[(x-6,y-26),(x+22,y-46),(x+50,y-26)]);c.set_source_rgb(.72,.33,.24);c.fill();c.set_source_rgb(.36,.32,.34);c.rectangle(x+8,y-18,8,9);c.rectangle(x+27,y-18,8,9);c.fill()
    a=arr(s).astype(np.float32);f=noise(h,w,120,12,True);a[:,:,:3]*=(1+.045*f+.02*noise(h,w,7,13,True,2))[:,:,None];a[:,:,:3]=np.minimum(np.clip(a[:,:,:3],0,255),a[:,:,3:]);save("hills.png",a.astype(np.uint8))
    g=np.array([72,158,138],np.float32)*(1+.10*noise(700,700,60,1)+.09*noise(700,700,5,2,octs=2))[:,:,None];save("grass.jpg",np.clip(g,0,255).astype(np.uint8),84)
    for i in range(3):
        s,c=surf(420,520);r=random.Random(40+i);c.set_line_width(20-i*3);c.set_source_rgb(.36,.25,.17);c.move_to(210,512);c.curve_to(204,420,216,380,210,280);c.stroke()
        for k in range(5):c.set_line_width(8);c.move_to(210,400-k*20);c.line_to(210+(-1)**k*r.randint(50,90),300-k*26);c.stroke()
        bl=[(r.gauss(210,58 if i!=1 else 34),r.gauss(200 if i!=1 else 210,55 if i!=1 else 88),r.uniform(26,54)) for _ in range(75)];bl.sort(key=lambda q:-q[1]);
        for x,y,R in bl:
            x=min(max(x,60),360);y=min(max(y,60),340);q=1.18-(y-60)/420;cc=[(.36,.55,.24),(.27,.50,.30),(.62,.62,.24)][i];u=q*r.uniform(.86,1.1)
            c.set_source_rgb(cc[0]*u,cc[1]*u,cc[2]*u);c.arc(x,y,R,0,7);c.fill()
            for j in range(9):an=r.random()*6.3;v=u*r.uniform(.85,1.22);c.set_source_rgba(cc[0]*v,cc[1]*v,cc[2]*v,.9);c.save();c.translate(x+math.cos(an)*R*.85,y+math.sin(an)*R*.85);c.rotate(an);c.scale(r.uniform(6,11),r.uniform(3.5,6));c.arc(0,0,1,0,7);c.restore();c.fill()
        save(f"tree{i}.png",tex(arr(s),i,5,14,4))
    # the carriage: window opening 250..1670 x 120..850
    W,H=1920,1080;X0,Y0,X1,Y1=210,96,1710,846;n=noise(H,W,6,2,octs=2);gr=cv2.resize(np.random.RandomState(3).randn(H,24).astype(np.float32),(W,H),interpolation=cv2.INTER_CUBIC);gr=blur(gr,1.2);base=np.array([38,70,118],np.float32)
    v=np.linspace(1.05,.68,H)[:,None];wood=base*(v*(1+.10*gr+.03*n))[:,:,None]
    s,c=surf(W,H);a0=np.dstack([np.clip(wood,0,255),np.full((H,W),255.)]).astype(np.uint8);s=C.ImageSurface.create_for_data(bytearray(np.ascontiguousarray(a0).tobytes()),C.FORMAT_ARGB32,W,H,W*4);c=C.Context(s)
    for m,al in((58,.35),(50,.25),(42,.2)):c.set_source_rgba(0,0,0,al*.5);rr(c,X0-m,Y0-m,X1-X0+2*m,Y1-Y0+2*m,52+m*.5);c.fill()
    rr(c,X0-34,Y0-34,X1-X0+68,Y1-Y0+68,66);c.set_source(lin(0,Y0-34,0,Y1+34,(0,"#e6c48b",1),(.12,"#a5703d",1),(.88,"#8a5a30",1),(1,"#e0b878",1)));c.fill();rr(c,X0-14,Y0-14,X1-X0+28,Y1-Y0+28,50);c.set_source(lin(0,Y0,0,Y1,(0,"#4a2d1a",1),(1,"#6b4426",1)));c.fill()
    c.set_operator(C.OPERATOR_CLEAR);rr(c,X0,Y0,X1-X0,Y1-Y0,38);c.fill();c.set_operator(C.OPERATOR_OVER)
    # curtains
    for side in(0,1):
        c.save()
        if side:c.translate(W,0);c.scale(-1,1)
        c.move_to(120,30);c.line_to(452,30);c.curve_to(420,330,330,520,232,640);c.curve_to(270,780,300,900,318,962);c.line_to(120,962);c.close_path();c.set_source(lin(120,0,452,0,(0,"#6e1d24",1),(.2,"#a8323a",1),(.32,"#7a2128",1),(.5,"#b93e44",1),(.64,"#86262d",1),(.82,"#c24a4d",1),(1,"#8f2a31",1)));c.fill_preserve();c.clip()
        for k in range(9):
            c.set_line_width(10+k%3*5);c.set_source_rgba(*( (0,0,0,.16) if k%2 else (1,.75,.7,.13)));x=140+k*38;c.move_to(x,20);c.curve_to(x-6,320,200+k*9,520,196+k*6,640);c.curve_to(210+k*8,780,x*.35+160+k*3,900,150+k*21,970);c.stroke()
        c.restore();c.save()
        if side:c.translate(W,0);c.scale(-1,1)
        c.set_source(lin(110,0,260,0,(0,"#b88a3c",1),(.5,"#f4d58c",1),(1,"#9c6f28",1)));rr(c,112,622,146,28,13);c.fill();c.restore()
    c.rectangle(96,18,W-192,20);c.set_source(lin(0,18,0,38,(0,"#f0d490",1),(.5,"#b88a3c",1),(1,"#6e4c1c",1)));c.fill()
    # table with cup and a small plant
    c.rectangle(0,958,W,122);c.set_source(lin(0,958,0,1080,(0,"#d9ab74",1),(.1,"#b9854d",1),(1,"#80552f",1)));c.fill();c.set_source_rgba(1,1,1,.25);c.rectangle(0,958,W,4);c.fill()
    def shadow(x,y,rx,ry,op):
        c.save();c.translate(x,y);c.scale(rx,ry);c.arc(0,0,1,0,7);c.restore();
        g=C.RadialGradient(x,y,0,x,y,rx);g.add_color_stop_rgba(0,0,0,0,op);g.add_color_stop_rgba(1,0,0,0,0);c.set_source(g);c.fill()
    shadow(1452,1010,150,26,.5);c.save();c.translate(1440,1000);c.scale(104,17);c.arc(0,0,1,0,7);c.restore();c.set_source_rgb(.95,.93,.88);c.fill();c.save();c.translate(1440,996);c.scale(74,10);c.arc(0,0,1,0,7);c.restore();c.set_source_rgb(.84,.81,.75);c.fill()
    c.move_to(1378,896);c.curve_to(1380,960,1400,994,1440,996);c.curve_to(1480,994,1500,960,1502,896);c.close_path();c.set_source(lin(1378,0,1502,0,(0,"#d9d4c8",1),(.35,"#ffffff",1),(1,"#c5bfb0",1)));c.fill();c.set_line_width(11);c.set_source_rgb(.91,.89,.83);c.arc(1514,930,23,-1.9,1.75);c.stroke();c.save();c.translate(1440,896);c.scale(62,11);c.arc(0,0,1,0,7);c.restore();c.set_source_rgb(.98,.97,.93);c.fill();c.save();c.translate(1440,898);c.scale(53,8);c.arc(0,0,1,0,7);c.restore();c.set_source_rgb(.62,.36,.14);c.fill()
    shadow(470,1012,120,24,.5);r=random.Random(3)
    for k in range(26):
        an=-math.pi/2+r.uniform(-1.05,1.05);L=r.uniform(70,136);x,y=460+r.uniform(-20,20),930;ex,ey=x+math.cos(an)*L,y+math.sin(an)*L;q=r.uniform(.75,1.15);c.set_source_rgb(.30*q,.50*q,.26*q);nx,ny=-math.sin(an)*13,math.cos(an)*13;c.move_to(x,y);c.curve_to(x+math.cos(an)*L*.5+nx,y+math.sin(an)*L*.5+ny,ex,ey,ex,ey);c.curve_to(ex,ey,x+math.cos(an)*L*.5-nx,y+math.sin(an)*L*.5-ny,x,y);c.fill()
    poly(c,[(406,920),(516,920),(500,1008),(422,1008)]);c.set_source(lin(406,0,516,0,(0,"#a4502f",1),(.4,"#d9805a",1),(1,"#8d4024",1)));c.fill();rr(c,398,908,126,24,6);c.set_source(lin(398,0,524,0,(0,"#b35a37",1),(.4,"#e59471",1),(1,"#994929",1)));c.fill()
    save("carriage.png",arr(s))
# ---------- 6 tree
def tree():
    for i,(c1,c2) in enumerate([("#6fa83f","#b5d46a"),("#4f8f45","#93c25c"),("#8fb83c","#dbe07a"),("#f3b6c4","#fff0f0")]):
        s,c=surf(150,150)
        if i<3:
            c.move_to(75,142);c.curve_to(10,104,22,36,75,8);c.curve_to(128,36,140,104,75,142);c.set_source(lin(20,20,130,130,(0,c2,1),(1,c1,1)));c.fill_preserve();c.set_source_rgba(.15,.3,.08,.25);c.set_line_width(2);c.stroke();c.set_source_rgba(1,1,.8,.55);c.set_line_width(2.5);c.move_to(75,140);c.line_to(75,16);c.stroke();c.set_line_width(1.3)
            for k in range(5):
                for d in(-1,1):c.move_to(75,120-k*20);c.line_to(75+d*(34-k*3),98-k*19);c.stroke()
        else:
            for k in range(5):c.save();c.translate(75,75);c.rotate(k*2*math.pi/5);c.move_to(0,0);c.curve_to(-38,-24,-26,-64,-4,-66);c.line_to(0,-58);c.line_to(4,-66);c.curve_to(26,-64,38,-24,0,0);c.set_source(lin(0,0,0,-66,(0,"#ef8fa9",1),(.5,c1,1),(1,c2,1)));c.fill();c.restore()
            for k in range(9):c.set_source_rgb(.95,.76,.3);c.arc(75+math.cos(k*.7)*13,75+math.sin(k*.7)*13,3.2,0,7);c.fill()
        save(f"leaf{i}.png",arr(s))
    w,h=2400,700;s,c=surf(w,h)
    for k,(b,am,sd,c1,c2) in enumerate([(120,34,51,"#b7cfa6","#cfe0b8"),(190,30,52,"#95ba7d","#b9d295"),(262,14,53,"#7dad55","#5d8f3f")]):ridge(c,w,h,b,am,sd,560,3);c.set_source(lin(0,b-60,0,b+300,(0,c2,1),(1,c1,1)));c.fill()
    r=random.Random(2);
    for i in range(3800):
        y=278+r.random()**1.4*400;x=r.random()*w;L=(8+(y-270)*.05)*r.uniform(.6,1.3);q=r.uniform(.8,1.2);c.set_source_rgba(.36*q,.58*q,.24*q,.7);c.set_line_width(1.6);c.move_to(x,y);c.curve_to(x+2,y-L*.5,x+r.uniform(-5,5),y-L,x+r.uniform(-8,8),y-L*1.1);c.stroke()
    for i in range(240):
        y=290+r.random()*380;x=r.random()*w;R=3+(y-270)*.010;cc=r.choice([(1,1,1),(1,.85,.35),(.96,.6,.7),(.75,.7,.96)])
        for k in range(5):c.set_source_rgb(*cc);c.arc(x+math.cos(k*1.257)*R,y+math.sin(k*1.257)*R*.8,R*.62,0,7);c.fill()
        c.set_source_rgb(.96,.72,.2);c.arc(x,y,R*.5,0,7);c.fill()
    save("meadow.png",tex(arr(s),9,4,60,2))
    s=np.zeros((260,620),np.float32);r=random.Random(4)
    for _ in range(34):x=r.gauss(310,110);x=min(max(x,90),530);R=r.uniform(26,62)*(1-abs(x-310)/420);cv2.circle(s,(int(x),int(168-R*.55)),int(R),1,-1,cv2.LINE_AA)
    s=np.clip(blur(s,12)*1.15,0,1);s[190:]*=np.linspace(1,0,70)[:,None];s=blur(s,4);sh=np.clip(1.04-.16*np.linspace(0,1,260)[:,None],0,1);save("cloud.png",(np.dstack([s*255*sh,s*252*sh,s*250*sh,s*255])*.92).astype(np.uint8))
# ---------- 7 stars
def stars():
    w,h=1700,1060;yy,xx=np.mgrid[0:h,0:w].astype(np.float32);a=np.zeros((h,w,3),np.float32)+np.array([46,20,12.]);d=((yy-h*.55)+(xx-w*.5)*.38)/h;n1,n2,n3=noise(h,w,420,61,octs=6),noise(h,w,260,62,octs=6),noise(h,w,300,63,octs=5)
    band=np.exp(-(d+.05*n1)**2/.045);a+=(band*np.clip(.55+.42*n1,0,2))[:,:,None]*np.array([86,46,44.]);a+=(np.exp(-(d+.1)**2/.02)*np.clip(n2,0,3))[:,:,None]*np.array([54,30,70.]);a+=np.clip(n3-.3,0,3)[:,:,None]*np.array([26,14,6.]);a*=(1-.42*np.clip(band*np.clip(-n2*.8,0,1),0,1))[:,:,None]
    r=np.random.RandomState(6);
    for _ in range(5200):
        x,y=r.randint(2,w-2),r.randint(2,h-2);b=r.pareto(2.2)*26+22;b*=.5+.9*band[y,x];c=np.array([[255,240,225],[235,245,255],[255,225,205]][r.randint(3)])/255.*min(b,235);a[y,x]+=c
        if b>120:a[y-1:y+2,x-1:x+2]+=c*.22
    a=np.clip(a+r.randn(h,w,1)*1.2,0,255);save("sky.jpg",a.astype(np.uint8),90)
# ---------- 8 slides
def slides():
    w,h=1600,900;yy,xx=np.mgrid[0:h,0:w].astype(np.float32);a=np.zeros((h,w,3),np.float32)+np.array([44,56,78.]);st=.5+.5*np.sin(xx/w*2*np.pi*34);a*=(.93+.07*(st>.5))[:,:,None]
    for i in range(18):
        for j in range(9):
            cx,cy=(i+.5+(j%2)*.5)*w/17.5,(j+.5)*h/9
            for k in range(6):cv2.ellipse(a,(int(cx+math.cos(k*1.047)*13),int(cy+math.sin(k*1.047)*13)),(11,4),math.degrees(k*1.047),0,360,(50,64,90),-1,cv2.LINE_AA)
    a*=(1+.05*noise(h,w,160,71)+.02*noise(h,w,3,72,octs=1))[:,:,None];save("paperwall.jpg",np.clip(a,0,255).astype(np.uint8),84)
    s,c=surf(900,420) # projector from behind
    rr(c,150,150,600,190,30);c.set_source(lin(0,150,0,340,(0,"#6d6258",1),(.12,"#3b342e",1),(1,"#151210",1)));c.fill();rr(c,176,176,548,120,16);c.set_source(lin(0,176,0,296,(0,"#2a2521",1),(1,"#1a1613",1)));c.fill()
    for k in range(13):rr(c,214+k*18,196,8,80,4);c.set_source_rgb(.06,.05,.045);c.fill()
    c.arc(610,236,38,0,7);c.set_source(rad(600,226,46,(0,"#8a7a66",1),(1,"#2a231d",1)));c.fill();c.arc(690,214,8,0,7);c.set_source_rgb(1,.42,.2);c.fill()
    c.save();c.translate(450,146);c.scale(210,40);c.arc(0,0,1,0,7);c.restore();c.set_source(lin(240,0,660,0,(0,"#26211c",1),(.45,"#75695c",1),(1,"#1d1814",1)));c.fill() # slide wheel
    for k in range(34):an=k/34*2*math.pi;x=450+math.cos(an)*196;y=138+math.sin(an)*33;c.set_source_rgba(.95,.92,.85,.75 if math.sin(an)>0 else .35);c.rectangle(x-3,y-15,6,17);c.fill()
    c.save();c.translate(450,134);c.scale(70,14);c.arc(0,0,1,0,7);c.restore();c.set_source_rgb(.13,.11,.10);c.fill();rr(c,210,336,40,34,6);rr(c,650,336,40,34,6);c.set_source_rgb(.05,.045,.04);c.fill();rr(c,40,368,820,46,8);c.set_source(lin(0,368,0,414,(0,"#7b5230",1),(1,"#3a2413",1)));c.fill();save("projector.png",tex(arr(s),3,3,20,2))
    b=np.zeros((900,1600),np.float32);cv2.fillConvexPoly(b,np.array([[770,900],[830,900],[1590,0],[10,0]]),1.,cv2.LINE_AA);v=np.linspace(.35,1,900)[:,None];b=blur(b*v,14)*np.clip(1+.16*noise(900,1600,240,74),.5,1.6)*.20;b=np.clip(b,0,.4);save("beam.png",(np.dstack([b*205,b*236,b*255,b*150])).clip(0,255).astype(np.uint8)[::2,::2])
# ---------- 9 gallery
def gallery():
    a=np.array([224,231,235],np.float32)*(1+.012*noise(900,900,200,81)+.010*noise(900,900,4,82,octs=2))[:,:,None];save("plaster.jpg",np.clip(a,0,255).astype(np.uint8),86)
    h,w=900,900;yy,xx=np.mgrid[0:h,0:w].astype(np.float32);u=(xx/w-.5);v=yy/h;wd=.10+.40*np.sqrt(v);g=np.exp(-(u/wd)**4*1.1)*np.exp(-((v-.34)/.42)**2);g=blur(g,16);g[-40:]*=np.linspace(1,0,40)[:,None];e=np.clip(np.minimum(u+.5,.5-u)/.08,0,1);g*=e;save("lightcone.png",np.dstack([g*150,g*186,g*205,g*120]).clip(0,255).astype(np.uint8)[::3,::3])
    def fig(n,coat,hair,trous,w0=1.,bag=None,long=False,skirt=False):
        s,c=surf(420,1120);c.translate(210,0);c.scale(w0,1)
        def leg(x,a0):
            c.move_to(x-34,620);c.line_to(x-27,1040);c.line_to(x+25,1040);c.line_to(x+36,620);c.close_path();c.set_source(lin(x-34,0,x+36,0,(0,trous,1),(.5,trous,1),(1,"#0d0d10",1)));c.fill();c.save();c.translate(x-1,1056);c.scale(33,22);c.arc(0,0,1,0,7);c.restore();c.set_source_rgb(.10,.085,.08);c.fill()
        leg(-40,0);leg(38,0)
        if skirt:poly(c,[(-74,560),(74,560),(112,860),(-112,860)]);c.set_source(lin(-110,0,110,0,(0,trous,1),(.4,"#5a5564",1),(1,trous,1)));c.fill()
        B=790 if long else 668
        c.move_to(-34,206);c.curve_to(-92,220,-122,240,-128,300);c.curve_to(-142,420,-150,520,-140,612);c.line_to(-104,612);c.curve_to(-104,520,-100,440,-92,380);c.curve_to(-92,500,-94,600,-100,B);c.curve_to(-40,B+12,40,B+12,100,B);c.curve_to(94,600,92,500,92,380);c.curve_to(100,440,104,520,104,612);c.line_to(140,612);c.curve_to(150,520,142,420,128,300);c.curve_to(122,240,92,220,34,206);c.close_path()
        d=rgb(coat);dk="#%02x%02x%02x"%tuple(int(v*150) for v in d);lt="#%02x%02x%02x"%tuple(min(255,int(v*300)) for v in d);c.set_source(lin(-150,0,150,0,(0,dk,1),(.32,lt,1),(.6,coat,1),(1,dk,1)));c.fill()
        c.set_source_rgba(0,0,0,.18);c.set_line_width(5);c.move_to(0,240);c.curve_to(4,400,-4,520,0,B-6);c.stroke();c.move_to(-94,370);c.curve_to(-86,330,-88,300,-78,280);c.stroke();c.move_to(94,370);c.curve_to(86,330,88,300,78,280);c.stroke()
        for x in(-122,122):c.save();c.translate(x,628);c.scale(17,25);c.arc(0,0,1,0,7);c.restore();c.set_source_rgb(.72,.52,.41);c.fill()
        c.rectangle(-27,160,54,56);c.set_source_rgb(.70,.50,.39);c.fill()
        c.save();c.translate(0,108);c.scale(60,74);c.arc(0,0,1,0,7);c.restore();c.set_source(rad(-16,80,92,(0,"#%02x%02x%02x"%tuple(min(255,int(v*400)) for v in rgb(hair)),1),(1,hair,1)));c.fill()
        if long:c.move_to(-60,100);c.curve_to(-76,200,-66,270,-52,300);c.curve_to(-20,312,20,312,52,300);c.curve_to(66,270,76,200,60,100);c.close_path();c.set_source(lin(-66,0,66,0,(0,hair,1),(.4,"#%02x%02x%02x"%tuple(min(255,int(v*380)) for v in rgb(hair)),1),(1,hair,1)));c.fill()
        if bag:c.set_line_width(9);c.set_source_rgb(*rgb(bag));c.move_to(-62,226);c.line_to(96,560);c.stroke();rr(c,64,540,104,96,14);c.fill()
        a=arr(s).astype(np.float32);a[:,:,:3]=np.minimum(a[:,:,:3]*(1+.05*noise(1120,420,40,n))[:,:,None],a[:,:,3:]);a=blur(np.clip(a,0,255),2.2);save(f"guest{n}.png",a[:1090:2,::2].astype(np.uint8))
    fig(0,"#39465a","#241c18","#2b2c33",1.0);fig(1,"#a2543f","#3a251a","#3b3843",.88,"#4a3626",True);fig(2,"#5f6b57","#6a6460","#33353c",1.06,None);fig(3,"#c2a77c","#1d1715","#4a4656",.86,None,True,True)
    s,c=surf(900,260);
    for x in(110,770):poly(c,[(x-8,90),(x+22,90),(x+16,246),(x-2,246)]);c.set_source_rgb(.17,.15,.14);c.fill()
    rr(c,30,40,840,60,14);c.set_source(lin(0,40,0,100,(0,"#d6a873",1),(.25,"#b17e4a",1),(1,"#6f4a28",1)));c.fill();save("bench.png",tex(arr(s),2,4,30,2))
import sys
for f in (sys.argv[1:] or ["garland","lanterns","book","sketch","train","tree","stars","slides","gallery"]):globals()[f]();print(f,flush=True)
