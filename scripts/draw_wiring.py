#!/usr/bin/env python3
# /// script
# requires-python = ">=3.10"
# dependencies = ["pillow==12.0.0", "cairosvg"]
# ///
"""Draw the screen's wiring to a Raspberry Pi Zero and to an ESP32-C3 SuperMini.

Usage: uv run scripts/draw_wiring.py [--png]

Writes docs/images/wiring-*.svg, and PNG copies next to them with --png.
"""
import base64,io,itertools,html,pathlib,sys
from PIL import Image
ROOT=pathlib.Path(__file__).resolve().parent.parent
IMG=ROOT/'scripts/img'; DOCS=ROOT/'docs/images'
W=1840; G='#5a5a57'; OUT='#1b1b22'
# signal, wire colour name, line colour, text colour on it; connector order, top to bottom
SIG=[('BUSY','purple','#6b3fc4','#fff'),('RST','white','#ffffff','#111'),('DC','green','#0f7f5c','#fff'),('CS','orange','#f26a2e','#111'),
     ('CLK','yellow','#f5cf1b','#111'),('DIN','blue','#2348b8','#fff'),('GND','brown','#8a5a3c','#fff'),('VCC','grey','#a9adb3','#111')]
IDX={s[0]:i for i,s in enumerate(SIG)}
CY=[433,453,473,493,512,532,551,572]           # where each wire enters the plug, in photo pixels
def uri(im,fmt='PNG'):
    b=io.BytesIO(); im.save(b,fmt,**({'quality':88} if fmt=='JPEG' else {})); return f'data:image/{fmt.lower()};base64,'+base64.b64encode(b.getvalue()).decode()
class D:
    def __init__(s): s.o=[]
    def a(s,x): s.o.append(x)
    def T(s,x,y,t,z=26,w=400,c='#111',an='start'): s.a(f'<text x="{x:.1f}" y="{y:.1f}" font-size="{z}" font-weight="{w}" fill="{c}" text-anchor="{an}">{html.escape(t)}</text>')
    def P(s,pts,c,w): s.a('<path d="M'+' L'.join(f'{x:.1f} {y:.1f}' for x,y in pts)+f'" fill="none" stroke="{c}" stroke-width="{w}" stroke-linejoin="round" stroke-linecap="round"/>')
    def wire(s,pts,i,halo=True):
        if halo: s.P(pts,'#fff',18)
        s.P(pts,OUT,11.5); s.P(pts,SIG[i][2],8)
    def img(s,im,x,y,k,fmt='PNG'): s.a(f'<image x="{x:.1f}" y="{y:.1f}" width="{im.width*k:.1f}" height="{im.height*k:.1f}" xlink:href="{uri(im,fmt)}"/>')
    def dot(s,x,y,i,t,r=19): s.a(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{r}" fill="{SIG[i][2]}" stroke="{OUT}" stroke-width="2.5"/>'); s.T(x,y+7.5,t,21,700,SIG[i][3],'middle')
    def plate(s,x,y,i,t,w=320):
        s.a(f'<rect x="{x}" y="{y-19}" width="{w}" height="38" rx="7" fill="#fff" stroke="{OUT}" stroke-width="2.2"/><rect x="{x+1.5}" y="{y-17.5}" width="88" height="35" rx="6" fill="{SIG[i][2]}"/>')
        s.T(x+45,y+8,SIG[i][0],22,700,SIG[i][3],'middle'); s.T(x+104,y+8.5,t,24,600)
    def note(s,x,y,w,title,lines):
        s.a(f'<rect x="{x}" y="{y}" width="{w}" height="{62+len(lines)*36}" rx="10" fill="#f6f6f4" stroke="#c9c9c4" stroke-width="2"/>'); s.T(x+22,y+42,title,26,700)
        for k,l in enumerate(lines): s.T(x+22,y+80+k*36,l,25)
SX,SY,SK=300,165,1.0
LX=[70+i*27 for i in range(8)]                  # vertical lanes at the left, one per signal
PLX=335
def screen(d,title,sub):
    d.T(70,84,title,48,700); d.T(70,130,sub,27,400,G)
    im=Image.open(IMG/'screen_back.jpg').convert('RGB'); d.img(im,SX,SY,SK,'JPEG')
def ends(i): return (SX+31*SK,SY+CY[i]*SK)
def save(d,H,name,label):
    s=f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 {W} {H}" width="{W}" height="{H}" font-family="Inter, Helvetica, Arial, sans-serif" role="img" aria-label="{html.escape(label)}"><title>{html.escape(name)}</title><rect width="{W}" height="{H}" fill="#fff"/>'+''.join(d.o)+'</svg>'
    (DOCS/(name+'.svg')).write_text(s)
    if '--png' in sys.argv:
        import cairosvg
        cairosvg.svg2png(bytestring=s.encode(),write_to=str(DOCS/(name+'.png')))
def route(i,ly,px,py,via=None):
    x,y=ends(i); p=[(x,y),(LX[i],y),(LX[i],ly),(px,ly)]
    return p+(via or [])+[(px,py)] if not via else p[:-1]+via

def pi():
    d=D(); screen(d,'5.65inch e-Paper Module (F) to a Raspberry Pi Zero','The screen board is seen from the back, the Pi from the top. Wire colours are those of the cable that came with the screen.')
    NET=dict(VCC=(1,'pin 1, 3.3 V'),GND=(6,'pin 6, ground'),RST=(11,'pin 11, GPIO 17'),BUSY=(18,'pin 18, GPIO 24'),DIN=(19,'pin 19, GPIO 10'),DC=(22,'pin 22, GPIO 25'),CLK=(23,'pin 23, GPIO 11'),CS=(24,'pin 24, GPIO 8'))
    k=1.2; X=545; L0=1262; LP=46; Y=L0+7*LP+84
    im=Image.open(IMG/'pi.png').convert('RGBA'); d.img(im,X,Y,k)
    pin=lambda n:(X+(134+39.25*((n-1)//2))*k, Y+(77 if n%2 else 37)*k)
    half=39.25*k/2
    side={1:-1,11:-1,19:-1,23:1}                # an inner-row wire drops between two outer-row pins
    dx=lambda n:pin(n)[0]+(side[n]*half if n%2 else 0)
    S=list(NET); best=None
    for perm in itertools.permutations(range(8)):    # perm[k] is the lane of signal k
        c=0
        for a in range(8):
            for b in range(8):
                if a==b: continue
                ia,ib=IDX[S[a]],IDX[S[b]]
                if perm[a]<perm[b]:                    # a's lane is above b's
                    if dx(NET[S[a]][0])<dx(NET[S[b]][0]): c+=1
                    if LX[ib]>LX[ia]: c+=1
        if best is None or c<best[0]: best=(c,perm)
    lane={s:L0+best[1][k_]*LP for k_,s in enumerate(S)}
    for s in sorted(S,key=lambda s:-lane[s]):
        n=NET[s][0]; i=IDX[s]; x,y=ends(i); px,py=pin(n); q=dx(n)
        p=[(x,y),(LX[i],y),(LX[i],lane[s]),(q,lane[s])]
        p+= [(q,py),(px,py)] if n%2 else [(px,py)]
        d.wire(p,i)
    for s in S: d.dot(*pin(NET[s][0]),IDX[s],str(NET[s][0]))
    for s in S: d.plate(PLX,lane[s],IDX[s],NET[s][1])
    by=Y+im.height*k
    d.T(PLX-265,Y+90,'Raspberry Pi',34,700); d.T(PLX-265,Y+130,'Zero or Zero W',34,700)
    for j,l in enumerate(('Odd pin numbers are','the inner row. Pin 1 is','the square pad, at the','microSD card end.')): d.T(PLX-265,Y+186+j*36,l,25)
    d.note(70,by+44,1700,'Before you power it',['Wire it with the Pi off, and check each wire against the printing beside the plug.','Turn on SPI on the Pi. Waveshare’s own example, epd_5in65f_test.py, uses exactly these pins.','The driver HAT and the ribbon adapter aren’t used. Leave the BS link on the screen board at 0.'])
    d.T(70,by+272,'Pins: Waveshare’s manual for this screen. Screen photo: the real board, straightened. Pi photo: a Pi Zero W product picture.',23,400,G)
    d.T(70,by+304,'Drawn 25 Dec 2026. Not tested on the real screen yet.',23,400,G)
    save(d,round(by+336),'wiring-pi-zero','Screen to Pi Zero header: '+', '.join(f'{s} to {NET[s][1]}' for s in S))
    return NET

def esp():
    d=D(); screen(d,'5.65inch e-Paper Module (F) to an ESP32-C3 SuperMini','The screen board is seen from the back, the ESP32 from the top. Wire colours are those of the cable that came with the screen.')
    top=['5V','G','3.3','4','3','2','1','0']; bot=['5','6','7','8','9','10','20','21']
    NET=dict(VCC=('3.3','pin 3.3, 3.3 V out'),GND=('G','pin G, ground'),DIN=('3','pin 3, GPIO 3'),CLK=('4','pin 4, GPIO 4'),CS=('5','pin 5, GPIO 5'),DC=('6','pin 6, GPIO 6'),RST=('7','pin 7, GPIO 7'),BUSY=('10','pin 10, GPIO 10'))
    k=.95; X=700; L0=1262; LP=46; Y=L0+3*LP+110
    im=Image.open(IMG/'esp32_top.png').convert('RGB'); d.img(im.crop((40,0,936,632)),X+40*k,Y,k,'JPEG')
    P={}
    for j,(t,b) in enumerate(zip(top,bot)): P[t]=(X+(189+88.2*j)*k,Y+50*k,j,0); P[b]=(X+(189+88.2*j)*k,Y+578*k,j,1)
    B=Y+632*k
    lane=dict(VCC=L0,GND=L0+LP,DIN=L0+2*LP,CLK=L0+3*LP,CS=B+78,DC=B+78+LP,RST=B+78+2*LP,BUSY=B+78+3*LP)
    for s in ('CLK','DIN','GND','VCC','CS','DC','RST','BUSY'):
        i=IDX[s]; x,y=ends(i); px,py,_,_=P[NET[s][0]]
        d.wire([(x,y),(LX[i],y),(LX[i],lane[s]),(px,lane[s]),(px,py)],i)
    used={v[0] for v in NET.values()}
    for n,(x,y,j,r) in P.items():
        if n not in used: d.T(x,(Y-14) if not r else (B+32),n,24,600,'#8a8a86','middle')
    for s in NET: x,y,_,_=P[NET[s][0]]; d.dot(x,y,IDX[s],NET[s][0],22)
    for s in NET: d.plate(PLX,lane[s],IDX[s],NET[s][1])
    tx=340
    d.T(tx,Y+150,'ESP32-C3 SuperMini',32,700)
    for j,l in enumerate(('USB-C at the left, chip','side up. Pads 5V, 2, 1, 0,','8, 9, 20 and 21 stay','empty.')): d.T(tx,Y+196+j*36,l,25)
    by=lane['BUSY']
    d.note(70,by+54,1700,'Before you power it',['Wire it with the USB cable out, and check each wire against the printing beside the plug.','Use the 3.3 pad, not 5V, so the screen and the ESP32 signals are at the same voltage.','The firmware uses these six GPIOs. They avoid 2, 8 and 9, which the chip reads as it starts.','The driver HAT and the ribbon adapter aren’t used. Leave the BS link on the screen board at 0.'])
    d.T(70,by+318,'Screen signals: Waveshare’s manual. Pad order: the esp32-to-gps repo. Screen photo: the real board, straightened. ESP32 photo: a product picture.',23,400,G)
    d.T(70,by+350,'Drawn 25 Dec 2026. Not tested on the real screen yet.',23,400,G)
    save(d,round(by+382),'wiring-esp32-c3-supermini','Screen to ESP32-C3 SuperMini: '+', '.join(f'{s} to {NET[s][1]}' for s in NET))
if __name__=='__main__': pi(); esp()
