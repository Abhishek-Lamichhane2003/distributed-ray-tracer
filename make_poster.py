from pathlib import Path
from reportlab.lib import colors
from reportlab.lib.pagesizes import landscape, letter
from reportlab.lib.utils import ImageReader
from reportlab.pdfgen import canvas

R=Path(__file__).parent; W,H=landscape(letter); out=R/'poster.pdf'; c=canvas.Canvas(str(out),pagesize=(W,H))
navy=colors.HexColor('#073B70'); blue=colors.HexColor('#0B5A9C'); orange=colors.HexColor('#F6A800'); ink=colors.HexColor('#17202A')
c.setFillColor(colors.HexColor('#F2F6FA')); c.rect(0,0,W,H,fill=1,stroke=0); c.setFillColor(navy); c.rect(0,H-78,W,78,fill=1,stroke=0); c.setFillColor(orange); c.rect(0,H-82,W,4,fill=1,stroke=0)
c.setFillColor(colors.white); c.setFont('Helvetica-Bold',24); c.drawString(28,H-36,'Soft Shadows and Depth of Field'); c.setFont('Helvetica',12); c.drawString(30,H-57,'Distributed ray tracing in a student-built Rust renderer'); c.setFont('Helvetica-Bold',9); c.drawRightString(W-28,H-28,'CS116A FINAL PROJECT'); c.setFont('Helvetica',8); c.drawRightString(W-28,H-43,'Abhishek Lamichhane | Project D')
margin=28; gap=12; col=(W-2*margin-2*gap)/3
def box(x,y,w,h,title):
    c.setFillColor(colors.white); c.roundRect(x,y,w,h,6,fill=1,stroke=0); c.setFillColor(blue); c.rect(x,y+h-18,w,18,fill=1,stroke=0); c.setFillColor(colors.white); c.setFont('Helvetica-Bold',9); c.drawString(x+8,y+h-13,title.upper())
def para(s,x,y,w,size=8,leading=10):
    c.setFillColor(ink); c.setFont('Helvetica',size); words=s.split(); line=''
    for word in words:
        t=(line+' '+word).strip()
        if len(t)>int(w/(size*.47)) and line: c.drawString(x,y,line); y-=leading; line=word
        else: line=t
    if line: c.drawString(x,y,line)
def pic(p,x,y,w,h,label):
    c.drawImage(ImageReader(str(p)),x,y,w,h,preserveAspectRatio=True,anchor='c',mask='auto'); c.setFillColor(ink); c.setFont('Helvetica-Bold',7.5); c.drawCentredString(x+w/2,y-10,label)
box(margin,365,col,130,'Goal and idea'); para('A point-light Whitted renderer produces hard-edged shadows. I extend it with distributed samples: jittered pixel positions, a rectangular area light, and a thin-lens camera. Averaging samples creates anti-aliased edges, penumbrae, and depth-of-field blur.',margin+9,462,col-18); c.setFillColor(orange); c.setFont('Helvetica-Bold',8); c.drawString(margin+9,380,'Builds on: Sampling, Distributed Ray Tracing, Mesh Rendering')
box(margin+col+gap,365,col,130,'Core algorithm'); para('For each pixel, sample inside the pixel. For each camera ray, sample a point on the rectangular light and trace a shadow ray. Visible samples add cosine-weighted light; the pixel is their mean. The thin-lens ray starts on a sampled disk and aims through the focus plane. New rays start at p + EPS*n.',margin+col+gap+9,462,col-18)
box(margin+2*(col+gap),365,col,130,'Implementation and checks'); para('The code includes front/back-face normals, Moller-Trumbore triangles with a degenerate-area guard, reflection, Schlick Fresnel, refraction, total-internal-reflection fallback, and the epsilon fix. cargo test checks triangle, reflection, and TIR cases.',margin+2*(col+gap)+9,462,col-18)
pic(R/'renders/hero_soft_shadows_dof.png',margin,205,col*1.25,140,'HERO: 96 pixel samples + 12 light samples'); pic(R/'renders/baseline_hard_shadows.png',margin+col*1.25+gap,205,col*.65,140,'BASELINE: point light'); pic(R/'renders/bug_without_epsilon.png',margin,55,col*1.25,130,'BUG CASE: epsilon disabled'); pic(R/'renders/comparison_no_dof.png',margin+col*1.25+gap,55,col*.65,130,'NO DOF: aperture = 0')
bx=margin+2*(col+gap); by=55; bw=col; bh=280; box(bx,by,bw,bh,'Results and measurement'); c.setFillColor(ink); c.setFont('Helvetica-Bold',14); c.drawString(bx+12,by+bh-40,'39.42 s'); c.setFont('Helvetica',8); c.drawString(bx+12,by+bh-53,'full render set on this machine'); y=by+bh-78
for line in ['Resolution: 640 x 400 PNG','Hero: 96 camera samples/pixel','Area light: 12 samples/ray','Scene triangles: 1','Available threads: 8; renderer single-threaded','Compiler: cargo run --release','Hardware: Mac15,12']:
    c.setFillColor(ink); c.setFont('Helvetica',8); c.drawString(bx+12,y,'- '+line); y-=14
para('The area-light result softens the shadow boundary; the thin lens keeps the middle distance sharp and blurs objects away from the focus plane. More samples reduce noise but increase render time.',bx+12,y-20,bw-24,8,10)
box(margin,12,W-2*margin,30,'Academic grounding'); c.setFillColor(ink); c.setFont('Helvetica',7); c.drawString(margin+10,24,'Cook, Porter & Carpenter (SIGGRAPH 1984): distributed ray tracing. Cook (ACM TOG 1986): stochastic sampling. Pharr, Jakob & Humphreys (MIT Press 2023): cameras and light transport. Schlick (CGF 1994): Fresnel.')
c.save(); print(out)
