using System;
using System.IO;
using System.Collections.Generic;
using System.Linq;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Runtime.InteropServices;
using F=System.Windows.Forms;
partial class Sakura {
static Color dusk{get{return Pc(Dye.Base);}}
static Color rail{get{return Pc(Dye.Card);}}
static Color field{get{return Pc(Dye.Field);}}
static Color slate{get{return Pc(Dye.Divider);}}
static Color snow{get{return Pc(Dye.Main);}}
static Color quiet{get{return Pc(Dye.Muted);}}
static Color petal{get{return Pc(Dye.Primary);}}
static Color lavender{get{return Pc(Dye.Secondary);}}
static Color Rgb(int n){return Color.FromArgb(unchecked((int)0xff000000)|n);}
static void Box(Graphics g,int x,int y,int w,int h,int radius,Color fill,int border=0){
using(var path=Badge.Outline(x+.5f,y+.5f,w-1,h-1,radius))
using(var brush=new SolidBrush(fill)){
g.FillPath(brush,path);if(border!=0)using(var pen=new Pen(Rgb(border)))g.DrawPath(pen,path);}}
static void Mark(Graphics g,string icon,int x,int y,int size,Color c){
PaintType(g,icon,x-22,y-22,44,44,size,c,"Segoe Fluent Icons",true,true);}
static void RuleAt(Graphics g,int x,int y,int end){using(var pen=new Pen(slate))g.DrawLine(pen,x,y,end,y);}
static void Magnifier(Graphics g,int x,int y,Color ink,float size=1){
    var saved=g.Save();g.TranslateTransform(x,y);g.ScaleTransform(size,size);
    using(var pen=new Pen(ink,1.65f)){
        pen.StartCap=pen.EndCap=LineCap.Round;
        g.DrawEllipse(pen,-8.25f,-8.25f,13,13);g.DrawLine(pen,3,3,8.5f,8.5f);
    }g.Restore(saved);
}
static void Chevron(Graphics g,int x,int y,Color color,int direction=1){
    using(var p=new Pen(color,1.45f)){
        p.StartCap=p.EndCap=LineCap.Round;
        p.LineJoin=LineJoin.Round;
        g.DrawLines(p,new[]{new PointF(x-1.6f*direction,y-4),new PointF(x+2.4f*direction,y),new PointF(x-1.6f*direction,y+4)});
    }
}
static void ReturnKey(Graphics g,int x,int y,Color ink){
    using(var p=new Pen(ink,1.45f)){
        p.StartCap=p.EndCap=LineCap.Round;p.LineJoin=LineJoin.Round;
        g.DrawLines(p,new[]{new Point(x+6,y-5),new Point(x+6,y+1),new Point(x-6,y+1)});
        g.DrawLines(p,new[]{new Point(x-2,y-3),new Point(x-6,y+1),new Point(x-2,y+5)});
    }
}
static void Cross(Graphics g,int x,int y,Color ink){
    using(var p=new Pen(ink,1.45f)){
        p.StartCap=p.EndCap=LineCap.Round;
        g.DrawLine(p,x-5,y-5,x+5,y+5);g.DrawLine(p,x-5,y+5,x+5,y-5);
    }
}
static void Hairline(Graphics g,int x,int y,int w,Color ink){Flat(g,x,y,w,1,Color.FromArgb(150,ink));}
static void HorizontalEnd(Graphics g,string value,int right,int y,int width,int h,int px,Color ink,bool bold=false){
    if(String.IsNullOrEmpty(value))return;
    int w;
    using(var f=new Font(bold?"Segoe UI Semibold":"Segoe UI",px+1,GraphicsUnit.Pixel))
        w=Math.Min(width,3+(int)Math.Ceiling(g.MeasureString(value,f,2048,StringFormat.GenericTypographic).Width));
    Write(g,value,right-w,y,w,h,px,ink,bold);
}
static void Blossom(Graphics g,int x,int y,float scale){
var st=g.Save();g.TranslateTransform(x,y);g.ScaleTransform(scale,scale);
using(var p=new GraphicsPath())using(var b=new SolidBrush(petal)){p.AddBezier(0,-1,-5,-4,-7,-12,-2,-14);p.AddLine(-2,-14,0,-12);p.AddLine(0,-12,2,-14);p.AddBezier(2,-14,7,-12,5,-4,0,-1);p.CloseFigure();for(int i=0;i<5;i++){g.FillPath(b,p);g.RotateTransform(72);}}
using(var b=new SolidBrush(rail))g.FillEllipse(b,-3,-3,6,6);g.Restore(st);}
static void ScreenImage(Graphics g,Image image,Rectangle rect,int radius){
var s=g.Save();using(var p=Badge.Outline(rect.X,rect.Y,rect.Width,rect.Height,radius)){
g.SetClip(p,CombineMode.Intersect);g.InterpolationMode=InterpolationMode.HighQualityBicubic;g.PixelOffsetMode=PixelOffsetMode.Half;
float factor=Math.Max((float)rect.Width/image.Width,(float)rect.Height/image.Height);
float w=rect.Width/factor,h=rect.Height/factor;
g.DrawImage(image,rect,(image.Width-w)/2,(image.Height-h)/2,w,h,GraphicsUnit.Pixel);}g.Restore(s);}
// A single short-lived animation clock per open surface. No bitmap snapshots.
sealed class Feedback : IDisposable {
    readonly F.Control view;
    readonly F.Timer timer=new F.Timer{Interval=15};
    Rectangle target,pressed,area;
    long hoverAt=-1000,downAt=-1000,pageAt=-1000,switchedAt=-1000;
    int switchRow=-1;
    public void Toggle(int row){switchRow=row;switchedAt=Now;Start();}
    public float Slide(int row){
        if(!timer.Enabled||row!=switchRow)return 1f;
        float t=Math.Min(1f,(Now-switchedAt)/120f);
        return t*t*(3-2*t);
    }
    static long Now {get{return clock.ElapsedMilliseconds;}}
    public Feedback(F.Control owner){
        view=owner;owner.Disposed+=(s,e)=>Dispose();
        owner.VisibleChanged+=(s,e)=>{if(!view.Visible){timer.Stop();target=pressed=area=Rectangle.Empty;}};
        timer.Tick+=(s,e)=>{
            long t=Now;
            if(t-hoverAt>=100&&t-downAt>=75&&t-pageAt>=150&&t-switchedAt>=120)timer.Stop();
            if(!view.IsDisposed)view.Invalidate();
        };
    }
    void Start(){if(view.Visible&&!view.IsDisposed&&F.SystemInformation.IsMenuAnimationEnabled&&!timer.Enabled)timer.Start();}
    public void Hover(Rectangle r){target=r;hoverAt=Now;Start();}
    public void Press(Rectangle r){pressed=r;downAt=Now;Start();}
    public void Page(Rectangle r){switchRow=-1;target=pressed=Rectangle.Empty;area=r;pageAt=Now;Start();}
    public void Paint(Graphics g,Color surface,Color ink){
        if(!timer.Enabled)return;
        long t=Now;
        if(!area.IsEmpty&&t-pageAt<150){
            double f=1-(t-pageAt)/150.0;
            Flat(g,area.X,area.Y,area.Width,area.Height,Color.FromArgb((int)(115*f*f),surface));
        }
        if(!target.IsEmpty&&t-hoverAt<100)Light(g,target,ink,(int)(16*Math.Sin(Math.PI*(t-hoverAt)/100)));
        if(!pressed.IsEmpty&&t-downAt<75)Light(g,pressed,ink,(int)(28*(1-(t-downAt)/75.0)));
    }
    static void Light(Graphics g,Rectangle r,Color ink,int a){
        if(a<=0||r.Height<30||r.Width<26||r.Height>86)return;
        Box(g,r.X+1,r.Y+1,r.Width-2,r.Height-2,Math.Min(8,r.Height/3),Color.FromArgb(a,ink));
    }
    public void Dispose(){timer.Dispose();}
}
abstract class Sheet:F.Form {
protected readonly Feedback feedback;
protected int hoverId=-1;
List<Rectangle> hits=new List<Rectangle>();List<Action> actions=new List<Action>();
protected Graphics canvas;
protected Sheet(int w,int h,string title){
feedback=new Feedback(this);Text=title;BackColor=dusk;ForeColor=snow;KeyPreview=true;ClientSize=new Size(w,h);AutoScaleMode=F.AutoScaleMode.None;
Icon=tray.Icon;DoubleBuffered=true;StartPosition=F.FormStartPosition.Manual;FormBorderStyle=F.FormBorderStyle.None;
int corner=2,dark=1;DwmSetWindowAttribute(Handle,33,ref corner,4);DwmSetWindowAttribute(Handle,20,ref dark,4);Rounded(this,32);NoFrame(Handle);}
protected bool passive;protected bool Hot(int x,int y,int w,int h,Action a){if(passive)return false;bool on=hoverId==hits.Count;hits.Add(new Rectangle(x,y,w,h));actions.Add(a);return on;}
protected void Tool(int x,int y,string icon,Action a){
bool on=Hot(x-18,y-18,36,36,a);if(on)Box(canvas,x-18,y-18,36,36,7,field);
if(icon=="\uE8BB"||icon=="\uE711")Cross(canvas,x,y,on?snow:quiet);else Mark(canvas,icon,x,y,17,on?snow:quiet);}
protected override void OnPaint(F.PaintEventArgs e){
canvas=e.Graphics;canvas.SmoothingMode=SmoothingMode.AntiAlias;hits.Clear();actions.Clear();Render(canvas);feedback.Paint(canvas,BackColor,ForeColor);
canvas=null;}
protected abstract void Render(Graphics g);
protected override void OnMouseMove(F.MouseEventArgs e){int i=hits.FindIndex(r=>r.Contains(e.Location));if(i!=hoverId){feedback.Hover(i<0?Rectangle.Empty:hits[i]);hoverId=i;Cursor=i==-1?F.Cursors.Default:F.Cursors.Hand;Invalidate();}}
protected override void OnMouseLeave(EventArgs e){hoverId=-1;Invalidate();}
protected override void OnMouseDown(F.MouseEventArgs e){if(e.Button!=F.MouseButtons.Left)return;
int i=hits.FindIndex(r=>r.Contains(e.Location));if(i>=0){feedback.Press(hits[i]);actions[i]();if(!IsDisposed)Invalidate();}else if(e.Y<68){ReleaseCapture();IntPtr result;SendMessageTimeout(Handle,0xA1,(IntPtr)2,IntPtr.Zero,2,500,out result);}}
protected void ExitKey(F.KeyEventArgs e){if(e.KeyCode==F.Keys.Escape)Close();}
}
class SearchField:F.TextBox {
public string Hint;public int HintSize=15;
protected override void WndProc(ref F.Message m){base.WndProc(ref m);
if((m.Msg==15||m.Msg==0x318||m.Msg==0x317)&&TextLength==0&&Hint!=null&&IsHandleCreated){
using(var g=m.Msg==15||m.WParam==IntPtr.Zero?Graphics.FromHwnd(Handle):Graphics.FromHdc(m.WParam))Write(g,Hint,2,0,Width-4,Height,HintSize,quiet);}}
}
static void VolumeRail(Graphics g,int x,int y,int width,float pos,float r,Color track,Color accentColor,Color knob){
    using(var path=Badge.Outline(x-r,y-r,width+2*r,2*r,r))
    using(var bg=new SolidBrush(track))
    using(var fill=new SolidBrush(accentColor)){
        g.FillPath(bg,path);
        var state=g.Save();
        g.SetClip(path,CombineMode.Intersect);
        if(pos>x)g.FillRectangle(fill,x-r,y-r,pos-x+r,2*r);
        g.Restore(state);
    }
    float k=r-1;
    using(var b=new SolidBrush(knob))g.FillEllipse(b,pos-k,y-k,2*k,2*k);
}
static void ToggleShape(Graphics g,int x,int y,bool on,Color active,float progress=1f){
Box(g,x,y+1,40,20,10,on?active:Pc(Dye.Switch));
using(var b=new SolidBrush(on?dusk:snow))g.FillEllipse(b,x+3+20*(on?progress:1-progress),y+4,14,14);}
static void Flat(Graphics g,int x,int y,int w,int h,Color c){using(var brush=new SolidBrush(c))g.FillRectangle(brush,x,y,w,h);}
static void Stroke(Graphics g,int x,int y,int width,float ratio,Color color,int radius=6){
int pos=x+(int)Math.Round(width*Math.Min(1,Math.Max(0,ratio)));
using(var railPen=new Pen(slate,4))using(var active=new Pen(color,4)){
railPen.StartCap=railPen.EndCap=active.StartCap=active.EndCap=LineCap.Round;
g.DrawLine(railPen,x,y,x+width,y);if(pos>x)g.DrawLine(active,x,y,pos,y);}
using(var edge=new SolidBrush(rail))g.FillEllipse(edge,pos-radius-2,y-radius-2,2*radius+4,2*radius+4);
using(var knob=new SolidBrush(color))g.FillEllipse(knob,pos-radius,y-radius,2*radius,2*radius);}
static void KeyCap(Graphics g,string key,int right,int y,int w){
Box(g,right-w,y,w,25,4,field);Hairline(g,right-w+3,y+24,w-6,slate);
Write(g,key,right-w,y-1,w,26,12,snow,true,true);}
static void ShortcutKeys(Graphics g,string combo,int right,int y){
var keys=combo.Split('+');
for(int i=keys.Length-1;i>=0;i--){string key=T(keys[i].Trim());
if(key=="/"){Write(g,key,right-10,y,10,26,12,quiet,false,true);right-=15;continue;}
int width=key.Length==1?28:Math.Max(40,18+key.Length*8);
KeyCap(g,key,right,y,width);right-=width+5;}}
partial class PreferencesView:Sheet {
int page,adjust=-1;
static readonly int[] navOrder={0,10,9,1,8,7,2,3,5,4,6};

string[] sections={"Desktop","Media","Behavior","Focus","Shortcuts","Monitor","Language","Colors","Dynamic Island","Locations","Wallpaper"};
string[] symbols={"\uE7F4","\uE8D6","\uE713","\uE916","\uE765","\uE9D9","\uE774","\uE790","\uE91F","\uE707","\uE8B9"};
public PreferencesView():base(892,622,T("Yozakura settings")){
var a=F.Screen.FromPoint(F.Cursor.Position).WorkingArea;Location=new Point(a.X+(a.Width-Width)/2,a.Y+(a.Height-Height)/2);
Disposed+=(s,e)=>{foreach(var img in thumbs.Values)if(img!=null)img.Dispose();thumbs.Clear();};
KeyDown+=(s,e)=>{if(page==7&&e.KeyCode==F.Keys.Escape&&modeColors!=HomeColors){e.SuppressKeyPress=true;ColorMode(modeColors==NameColors?returnMode:HomeColors);return;}if((page==9||page==10)&&e.KeyCode==F.Keys.Escape){e.SuppressKeyPress=true;SetPage(0);return;}ExitKey(e);if(e.Control&&e.KeyCode==F.Keys.Tab){SetPage(navOrder[(Array.IndexOf(navOrder,page)+(e.Shift?10:1))%11]);e.SuppressKeyPress=true;}};}
void Commit(){if(setup){if(page==8)IslandOptions(true);Metrics(true);Preferences(true);SettingsIO(true);Invalidate();return;}if(page==8){IslandOptions(true);if(island!=null)island.Recolor();}Metrics(true);Preferences(true);WidgetVisibility();Apply();Invalidate();}
void Divide(int y){Hairline(canvas,248,y,612,slate);}
void Caption(int y,string label){Write(canvas,T(label),248,y,576,31,13,lavender,true);}
void Switch(int y,string label,string detail,bool enabled,Action<bool> set,int height=67){
    var g=canvas;
    bool hot=Hot(238,y,632,height,()=>{feedback.Toggle(y);set(!enabled);Commit();});
    if(hot)Box(g,238,y+2,632,height-4,6,rail);
    if(detail=="")Write(g,T(label),248,y,335,height,14,snow);
    else{
        int top=y+(height-44)/2;
        Write(g,T(label),248,top,526,22,14,snow,true);
        Write(g,T(detail),248,top+22,539,22,13,quiet);
    }
    ToggleShape(g,820,y+(height-22)/2,enabled,petal,feedback.Slide(y));
}
void Slider(int y,string label,int key,int val,int min,int max,string suffix){
    var g=canvas;
    bool on=Hot(455,y-19,326,38,()=>{Capture=true;adjust=key;Adjust(PointToClient(F.Cursor.Position).X);});
    Write(g,T(label),248,y-16,197,32,14,snow);
    HorizontalEnd(g,val+suffix,862,y-16,80,32,13,on||adjust==key?snow:quiet,true);
    Stroke(g,465,y,306,(val-min)/(float)(max-min),lavender,on||adjust==key?7:5);
}
void Adjust(int x){
double t=Math.Max(0,Math.Min(1,(x-465)/306.0));
if(adjust==5)islandWidth=90+(int)Math.Round(40*t);if(adjust==6)islandHeight=90+(int)Math.Round(40*t);if(adjust==7)islandAlpha=45+(int)Math.Round(55*t);if(adjust==0)zoom=75+(int)Math.Round(60*t);
if(adjust==1)opacity=55+(int)Math.Round(45*t);
if(adjust==2)focusMinutes=1+(int)Math.Round(89*t);
if(adjust==4)shade=(int)Math.Round(100*t);if(adjust==3)breakMinutes=1+(int)Math.Round(29*t);
if(!setup&&adjust<2){Position(X,Y);SetLayeredWindowAttributes(widget,0x3f200e,(byte)(255*opacity/100),3);}Invalidate();}
protected override void OnMouseMove(F.MouseEventArgs e){if(drag!=0)DragColor(e.X,e.Y);else if(adjust>=0)Adjust(e.X);else base.OnMouseMove(e);}
protected override void OnMouseCaptureChanged(EventArgs e){if(!Capture)drag=0;if(adjust>=0&&!Capture){adjust=-1;Commit();}}
protected override void OnMouseUp(F.MouseEventArgs e){if(drag!=0){drag=0;Capture=false;return;}if(adjust>=0){adjust=-1;Capture=false;Commit();}}
void Pill(int x,int y,int w,string label,Action a,bool bright=false){
bool on=Hot(x,y,w,38,a);Color fill=bright?petal:on?slate:field;
Box(canvas,x,y+2,w,34,6,fill);if(on&&bright)Box(canvas,x,y+2,w,34,6,Color.FromArgb(32,snow));
Write(canvas,T(label),x+4,y,w-8,38,13,Readable(bright?dusk:snow,fill),true,true);}
static readonly string[] navGroups={"Workspace","Personalization","System"};
void Nav(int i,int y){
    bool hot=Hot(10,y,196,34,()=>SetPage(i)),chosen=page==i;
    Color bg=chosen?Pc(Dye.Selected):hot?field:rail;
    if(chosen||hot)Box(canvas,10,y+1,196,32,6,bg);
    Color ink=chosen?petal:hot?snow:quiet;
    if(i==8){
        using(var path=Badge.Outline(23,y+12,18,10,5))using(var pen=new Pen(ink,1.35f))canvas.DrawPath(pen,path);
        Box(canvas,34,y+15,4,4,2,ink);
    }else Mark(canvas,symbols[i],32,y+17,15,ink);
    Write(canvas,i==6?langNames[lang]:T(sections[i]),52,y,149,34,13,Readable(chosen?petal:snow,bg),chosen);
    if(i==6)Chevron(canvas,185,y+17,ink);
}
void Navigation(Graphics g){
    Flat(g,0,0,216,Height,rail);
    Blossom(g,33,34,.76f);Write(g,"Yozakura",53,13,150,40,18,snow,true);
    int[] origins={62,198,334};int count=0;
    for(int k=0;k<3;k++){
        int y=origins[k];
        Write(g,T(navGroups[k]),23,y,180,24,11,quiet,true);
        for(int j=0;j<(k==2?4:3);j++)Nav(navOrder[count++],y+26+35*j);
    }
    Hairline(g,22,514,172,slate);Nav(6,527);
    if(setup){Pill(10,564,196,"Start Yozakura",()=>{DialogResult=F.DialogResult.OK;Close();},true);return;}
    bool q=Hot(10,564,196,36,()=>{Close();OpenDeck();});
    if(q)Box(g,10,565,196,34,6,field);
    Mark(g,"\uE9E9",32,582,15,quiet);Write(g,T("Quick settings"),52,564,144,36,13,snow);
}
void IslandSample(Graphics g){
    var bg=MovieThumb(selectedMovie);
    if(bg!=null)ScreenImage(g,bg,new Rectangle(248,91,612,102),8);
    else Box(g,248,91,612,102,8,rail);
    int w=300*islandWidth/100,h=56*islandHeight/100,x=554-w/2,y=142-h/2;
    int a=249*islandAlpha/100;
    Box(g,x,y,w,h,17,Color.FromArgb(a,Pc(Dye.Island)));
    if(artOn&&art!=null&&!String.IsNullOrEmpty(music))ScreenImage(g,art,new Rectangle(x+12,125,34,34),6);
    else Mark(g,"\uE8D6",x+28,142,17,Pc(Dye.Symbol));
    Write(g,String.IsNullOrEmpty(music)?T("Player"):music,x+57,118,w-165,26,13,Pc(Dye.Head),true);
    Write(g,String.IsNullOrEmpty(artist)?T("Music"):artist,x+57,142,w-165,20,12,Pc(Dye.Detail));
    for(int i=0;i<3;i++){
        var state=g.Save();g.TranslateTransform(x+w-85+30*i,142);
        using(var b=new SolidBrush(Pc(i==1?Dye.IslandPlay:Dye.IslandSkip))){
            if(i==1){if(playing){RoundBar(g,b,-3,13,3.8f);RoundBar(g,b,3,13,3.8f);}else PlayShape(g,b,0,.7f);}
            else{if(i==0)g.ScaleTransform(-1,1);PlayShape(g,b,-2,.54f);RoundBar(g,b,5,11,2.1f);}
        }g.Restore(state);
    }
}
void RenderDesktop(Graphics g){
    var background=MovieThumb(selectedMovie);
    var preview=new Rectangle(216,0,676,245);
    if(background!=null){
        var state=g.Save();
        g.SetClip(preview,CombineMode.Intersect);
        float scale=Math.Max(676f/background.Width,245f/background.Height);
        int w=(int)Math.Ceiling(background.Width*scale),h=(int)Math.Ceiling(background.Height*scale);
        g.InterpolationMode=InterpolationMode.HighQualityBicubic;
        g.DrawImage(background,new Rectangle(216+(676-w)/2,(245-h)/2,w,h));
        g.Restore(state);
    }else Flat(g,216,0,676,245,rail);
    using(var shade=new LinearGradientBrush(new Point(216,0),new Point(893,0),Color.FromArgb(217,Pc(Dye.Shade)),Color.FromArgb(12,Pc(Dye.Shade))))g.FillRectangle(shade,preview);
    Write(g,T("Desktop"),248,14,420,38,15,snow,true);
    if(!hideWidget){
        PaintType(g,time??DateTime.Now.ToString("HH:mm"),246,73,321,92,(int)Math.Round(zoom*.57),Color.FromArgb(255*opacity/100,snow),"Georgia",false,true);
        Write(g,date??LocalDate(),250,160,368,28,15,snow,true);
    }else Write(g,T("Widgets hidden"),248,105,322,32,15,snow);
    bool close=Hot(842,14,36,36,Close);
    using(var brush=new SolidBrush(Color.FromArgb(close?235:168,dusk)))g.FillEllipse(brush,845,17,30,30);
    Cross(g,860,32,snow);
    bool change=Hot(216,52,676,193,()=>SetPage(10));
    int linkWidth=lang==2?151:lang==1?101:130;
    Box(g,872-linkWidth,193,linkWidth,34,6,Color.FromArgb(change?242:185,dusk));
    Mark(g,"\uE8B9",892-linkWidth,210,14,snow);
    Write(g,T("Wallpaper"),907-linkWidth,193,linkWidth-40,34,13,snow,true);
    Write(g,T("Profile"),248,266,145,38,14,snow,true);
    for(int i=0;i<4;i++){
        int j=i,x=391+i*117;bool h=Hot(x,265,117,40,()=>{profile=j;Commit();});
        if(h)Box(g,x+3,268,111,34,6,profile==i?Pc(Dye.Profile):field);
        Write(g,T(profiles[i]),x,265,117,40,13,profile==i?petal:h?snow:quiet,profile==i,true);
        if(profile==i)Box(g,x+14,308,89,3,1,Pc(Dye.Primary));
    }
    Divide(312);
    Slider(352,"Widget size",0,zoom,75,135,"%");
    Slider(414,"Opacity",1,opacity,55,100,"%");
    Divide(454);
    Switch(462,"Dim after sunset","Use sunrise and sunset at the weather location.",night,v=>night=v);
    bool reset=Hot(238,556,225,38,()=>{DefaultPosition();SavePosition();});
    if(reset)Box(g,238,558,225,34,6,field);
    Mark(g,"\uE777",257,575,14,quiet);Write(g,T("Reset position"),276,556,194,38,13,reset?snow:quiet);
    if(!setup)Pill(758,556,102,"Done",Close,true);
}
protected override void Render(Graphics g){
    Navigation(g);
    if(page==0){RenderDesktop(g);return;}
    Write(g,T(sections[page]),248,17,380,46,22,page==7?Readable(snow,dusk):snow,true);
    Tool(856,40,"\uE8BB",Close);
    Hairline(g,248,73,612,slate);
if(page==1){
Caption(84,"Player");
Switch(117,"Album artwork","Show the cover on the desktop and in the player.",artOn,v=>artOn=v);Divide(184);
Switch(185,"Artwork colors","Use the cover colors in the desktop widget.",dynamicInk,v=>dynamicInk=v);Divide(252);
Switch(253,"Audio waveform","Follow the music as it plays.",viz,v=>viz=v);
Caption(342,"Dynamic island");
Switch(381,"Show island","Move to the top center of the screen to expand it.",islandOn,v=>islandOn=v);Divide(448);
Switch(449,"Notification names","Show the app name without the message.",notifyOn,v=>{notifyOn=v;baseline=false;});
Write(g,T("Notifications")+"  ·  "+T(notificationStatus),250,554,383,38,14,quiet);if(!setup)Pill(662,554,198,"Open mixer",()=>{Close();OpenDeck(1);});}
if(page==2){
Caption(84,"Desktop");
Switch(116,"Floating taskbar","Inset the taskbar and round its corners.",floating,v=>floating=v,58);
Switch(174,"Expand on hover","Widen the bar when the pointer reaches it.",hoverBar,v=>{hoverBar=v;if(!setup)HoverTask();},58);
Switch(232,"Hide desktop icons","Move to the screen edges to show them.",autoIcons,v=>{autoIcons=v;iconPinned=false;},58);
Switch(290,"Animated cursor","Use the rose pointer.",aniCursor,v=>{aniCursor=v;if(!setup)CursorStyle();},58);
Caption(354,"System");
Switch(388,"Gaming mode","Pause the wallpaper behind full-screen apps.",gaming,v=>gaming=v,62);
Switch(450,"Performance monitor","Show the selected readings in games.",overlayOn,v=>overlayOn=v,62);
Switch(512,"App launcher","Search apps from any window with Alt + Space.",altSpace,v=>{altSpace=v;if(!setup)ExtraKeys();},62);}
if(page==3){
float progressNow=session==0?1f:(float)Math.Max(.001,Math.Min(1,(timerSeconds>0?timerSeconds:(finish-DateTime.UtcNow).TotalSeconds)/(60.0*(focus?focusMinutes:breakMinutes))));
using(var marks=new Pen(quiet,1.5f))using(var small=new Pen(slate,1.2f)){
    var axis=g.Save();g.TranslateTransform(554,193);
    for(int tick=0;tick<60;tick++){
        bool major=tick%5==0;
        g.DrawLine(major?marks:small,0,-94,0,major?-86:-91);g.RotateTransform(6);
    }
    g.Restore(axis);
}
using(var outline=new Pen(field,3))using(var arc=new Pen(focus||session==0?petal:lavender,3)){
arc.StartCap=arc.EndCap=LineCap.Round;g.DrawEllipse(outline,449,88,210,210);g.DrawArc(arc,449,88,210,210,-90,360*progressNow);}
if(session!=0){
    double t=progressNow*Math.PI*2;
    float x=554+(float)(105*Math.Sin(t)),y=193-(float)(105*Math.Cos(t));
    using(var rim=new SolidBrush(dusk))g.FillEllipse(rim,x-7,y-7,14,14);
    using(var dot=new SolidBrush(focus?petal:lavender))g.FillEllipse(dot,x-4.5f,y-4.5f,9,9);
}
Write(g,T(session==0?"Ready":focus?"Focus":"Break"),444,145,220,28,13,quiet,true,true);
Write(g,session==0?focusMinutes.ToString("00")+":00":CountTime(),444,167,220,68,42,snow,true,true);
if(!setup)Pill(session==0?452:388,326,204,session==0?"Start focus":timerSeconds>0?"Resume":"Pause",()=>Shortcut(11),true);
if(session!=0)Pill(604,326,116,"Stop",()=>Session(0));
Divide(395);Caption(410,"Session length");Slider(481,"Focus",2,focusMinutes,1,90," min");Divide(513);Slider(545,"Break",3,breakMinutes,1,30," min");}
if(page==5){
Switch(84,"Always visible",T("Pin outside games")+"   ·   Ctrl + Alt + G",manualHud,v=>manualHud=v);
Divide(161);Caption(170,"Readings");
string[] names={"CPU usage","CPU temperature","RAM usage","GPU usage","GPU temperature"};
string[] readings={cpuPct+"%",cpuHeat=="—"?T("Waiting for Core Temp"):cpuHeat,ramPct+"%",gpuLoad,gpuHeat};
for(int i=0;i<5;i++){int j=i,y=204+i*52;
if(i!=0)Divide(y);Switch(y,names[i],"",stats[i],v=>stats[j]=v,52);
HorizontalEnd(g,readings[i],785,y,244,52,13,stats[i]?lavender:quiet,true);}
Slider(515,"Background",4,shade,0,100,"%");
if(!setup&&cpuHeat=="—"&&stats[1])Pill(648,560,212,"Start Core Temp",StartSensor);
Write(g,"0% "+T("Transparent")+"     ·     100% "+T("Solid"),248,560,375,38,13,quiet);}
if(page==4){
string[] labels={"Start menu","Search apps","Quick settings","Mixer","Clipboard","Window layouts","File preview","Cinema mode","Desktop widgets","Pause wallpaper","Music controls","Settings"};
string[] keys={"Win","Win+S","Win+A","Win+Ctrl+V","Win+V","Ctrl+Alt+K","Ctrl+Alt+U","Ctrl+Alt+J","Ctrl+Alt+W","Ctrl+Alt+P","Ctrl+Alt+←+/+Space+/+→","Ctrl+Alt+Y"};
for(int i=0;i<labels.Length;i++){int y=78+i*43;
if(i==5||i==8)Divide(y);
Write(g,T(labels[i]),248,y,282,42,14,snow);ShortcutKeys(g,keys[i],857,y+8);}}
if(page==8){
IslandSample(g);
Slider(227,"Island width",5,islandWidth,90,130,"%");
Slider(277,"Island height",6,islandHeight,90,130,"%");
Slider(327,"Opacity",7,islandAlpha,45,100,"%");
Divide(360);
Switch(367,"Show island","Move to the top center of the screen to expand it.",islandOn,b=>islandOn=b,58);
Switch(425,"Synced lyrics","Show lyrics when available.",islandLyrics,b=>islandLyrics=b,58);
Switch(483,"Device and download alerts","Audio, microphone, Wi-Fi, Bluetooth and downloads",islandEvents,b=>islandEvents=b,58);
Divide(554);
string[] actions={"Output","Clipboard","Focus","Stop"};
string[] glyphs={"\uE767","\uE77F","\uE916","\uE71A"};
int[] centers={248,402,575,752};
for(int j=0;j<4;j++){
    if(j==0)Badge.OutputGlyph(g,centers[j]+10,582,quiet);else Mark(g,glyphs[j],centers[j]+10,582,14,quiet);
    Write(g,T(actions[j]),centers[j]+28,565,125,34,12,quiet);
}
}
if(page==10)MovieView(g);if(page==9)LocationsView(g);if(page==7)ColorPage(g);
if(page==6){
Caption(84,"Interface language");
for(int i=0;i<3;i++){int k=i,y=118+i*72;bool hot=Hot(248,y,612,72,()=>SetLanguage(k));
if(i!=0)Divide(y);
if(hot)Box(g,238,y+3,632,66,7,rail);
Write(g,locales[i].Substring(0,2).ToUpperInvariant(),242,y,52,72,13,i==lang?petal:quiet,true,true);
Write(g,langNames[i],315,y,343,72,15,snow,i==lang);
if(i==lang)Mark(g,"\uE73E",816,y+36,19,petal);}
Write(g,T("Changes apply immediately to Yozakura."),252,350,582,32,14,quiet);}}
}
static IntPtr raisedBar;
static bool barWasTop,barWasVisible;
static int barOriginalY,barMovedY;
static void RevealBar(){
var bar=FindWindowEx(IntPtr.Zero,IntPtr.Zero,"Shell_TrayWnd",null);
RectI r;if(bar==IntPtr.Zero||!GetWindowRect(bar,out r))return;
var screen=F.Screen.PrimaryScreen.Bounds;
int height=r.b-r.t;if(height<12||height>150||r.r-r.l<600)return;
if(bar!=raisedBar){
raisedBar=bar;barWasTop=(GetWindowLong(bar,-20)&8)!=0;barWasVisible=IsWindowVisible(bar);
barOriginalY=r.t;barMovedY=r.t;}
int flags=0x4051;
int y=r.t;
if(r.b>screen.Bottom&&r.t>=screen.Bottom-height){y=barMovedY=screen.Bottom-height;}
else flags|=2;
SetWindowPos(bar,(IntPtr)(-1),r.l,y,0,0,flags);}
static void ResetBar(){
var bar=raisedBar;raisedBar=IntPtr.Zero;
if(bar==IntPtr.Zero||!IsWindow(bar))return;
int flags=0x4011|(barWasTop?4:0)|(barWasVisible?0:128);
RectI r;if(!GetWindowRect(bar,out r)||r.t!=barMovedY||barOriginalY==barMovedY)flags|=2;
SetWindowPos(bar,(IntPtr)(-2),r.l,barOriginalY,0,0,flags);}
class PopupMotion{
readonly F.Form form;
[DllImport("winmm.dll")]static extern uint timeBeginPeriod(uint ms);
[DllImport("winmm.dll")]static extern uint timeEndPeriod(uint ms);
System.Threading.Timer frames;
int queued;volatile int generation;bool precise;
void Halt(){
generation++;System.Threading.Interlocked.Exchange(ref queued,0);
if(frames!=null){frames.Dispose();frames=null;}
if(precise){timeEndPeriod(1);precise=false;}}
void BeginFrames(){
Halt();int current=generation;
precise=timeBeginPeriod(1)==0;
frames=new System.Threading.Timer(o=>{
if(current!=generation||System.Threading.Interlocked.CompareExchange(ref queued,current,0)!=0)return;
try{form.BeginInvoke((Action)(()=>{System.Threading.Interlocked.CompareExchange(ref queued,0,current);if(current==generation&&!form.IsDisposed)Step();}));}
catch(InvalidOperationException){System.Threading.Interlocked.CompareExchange(ref queued,0,current);}
},null,7,7);}

readonly bool start;
readonly System.Diagnostics.Stopwatch watch=new System.Diagnostics.Stopwatch();
Point anchor;double level,from,ms;
public bool exiting;public bool Busy{get{return frames!=null;}}
public PopupMotion(F.Form f,bool isStart){
form=f;start=isStart;
form.Disposed+=(s,e)=>{Halt();if(start)ResetBar();};}
public void Enter(Point target){
Halt();exiting=false;anchor=target;
if(start)RevealBar();
if(!form.Visible){level=.18;Paint();}
Bring(form);
if(!form.Visible||exiting)return;
form.Update();Run();}
public void Leave(){
if(form.IsDisposed||!form.Visible||exiting)return;
exiting=true;Run();}
void Run(){
from=level;ms=(exiting?120:180)*Math.Max(.35,Math.Min(1,Math.Abs((exiting?0:1)-from)/(exiting?1:.82)));
watch.Restart();BeginFrames();}
void Paint(){
int offset=(int)Math.Round((start?12:9)*(1-level));
if(form.Top!=anchor.Y+offset||form.Left!=anchor.X)form.Location=new Point(anchor.X,anchor.Y+offset);
double alpha=Math.Min(1,level*1.14);
form.Opacity=.012+.988*alpha;}
void Step(){
if(form.IsDisposed||!form.Visible){Halt();if(start)ResetBar();return;}
double t=Math.Min(1,watch.Elapsed.TotalMilliseconds/ms);
level=exiting?from*(1-t*t*(3-2*t)):1-(1-from)*Math.Pow(1-t,3);
Paint();
if(t<1)return;
Halt();watch.Stop();
if(exiting){if(start){form.Hide();ResetBar();}else form.Close();}
else NoFrame(form.Handle);}
}
class Hub:Sheet{
static Color lavender{get{return palette[(int)Dye.Secondary]??Pc(Dye.Primary);}}
static Color snow{get{return Pc(Dye.StartText);}}
static Color field{get{return Pc(Dye.StartField);}}
static Color rail{get{return Pc(Dye.StartFooter);}}
public void Recolor(){BackColor=Pc(Dye.StartBg);search.ForeColor=snow;search.BackColor=field;Invalidate(true);}
public PopupMotion motion;public void Dismiss(){motion.Leave();}
F.TextBox search;
List<Entry> found=new List<Entry>();
int cursor,first,tileCount;
bool all;
string lastStatus="";
bool Grid{get{return search.TextLength==0&&!all;}}
public Hub():base(520,510,T("Yozakura Start")){
ShowInTaskbar=false;TopMost=true;
LoadPins();search=new SearchField{Hint=T("Search applications"),HintSize=13,Left=71,Top=34,Width=373,Height=22,BorderStyle=F.BorderStyle.None,ForeColor=snow,BackColor=field,Font=new Font("Segoe UI",14,GraphicsUnit.Pixel)};
Controls.Add(search);Recolor();
search.TextChanged+=(s,e)=>{bool gridWasVisible=!all&&cursor<0;all=false;Filter();if(gridWasVisible!=Grid)feedback.Page(new Rectangle(0,77,520,360));};
search.GotFocus+=(s,e)=>Invalidate();search.LostFocus+=(s,e)=>Invalidate();
motion=new PopupMotion(this,true);Deactivate+=(s,e)=>Dismiss();KeyDown+=KeysIn;}
public bool searchMode,centered;
public async System.Threading.Tasks.Task Prime(){
var visibleApps=apps.Where(x=>Score(x)>=0).Take(12).Concat(apps.Take(6)).Distinct().Where(x=>x.icon==null&&!x.pending).ToList();
foreach(var a in visibleApps)VisibleIcon(a);
long began=clock.ElapsedMilliseconds;
while(!IsDisposed&&!Visible&&visibleApps.Any(x=>x.pending)&&clock.ElapsedMilliseconds-began<900)
await System.Threading.Tasks.Task.Delay(20);
if(IsDisposed)return;if(Visible){Invalidate();return;}
using(var preview=new Bitmap(Width,Height)){
Filter();DrawToBitmap(preview,ClientRectangle);
all=true;Filter();DrawToBitmap(preview,ClientRectangle);all=false;Filter();}}
public void Reload(){
var selected=cursor>=0&&cursor<found.Count?found[cursor]:null;
var topRow=first<found.Count?found[first]:null;
int oldFirst=first,oldCursor=cursor;
LoadPins();Filter();
if(found.Count==0)return;
int sel=selected==null?-1:found.FindIndex(x=>x.path==selected.path&&x.link==selected.link);
int topIndex=topRow==null?-1:found.FindIndex(x=>x.path==topRow.path&&x.link==topRow.link);
if(sel>=0)cursor=sel;else if(oldCursor>=0)cursor=Math.Min(oldCursor,found.Count-1);
if(!Grid){
first=Math.Max(0,Math.Min(Math.Max(0,found.Count-6),topIndex>=0?topIndex:oldFirst));
if(cursor<first)first=cursor;else if(cursor>=first+6)first=cursor-5;}}
public void Sync(){if(!Visible)return;if(!motion.Busy)RefreshCatalog();var state=session+" "+CountTime()+" "+timerSeconds;
if(lastStatus!=state){lastStatus=state;Invalidate();}}
static string[] fav={"File Explorer","Settings","Notepad","Calculator","Photos","Paint","Terminal","Microsoft Edge","Clock","Camera","Snipping Tool","Microsoft Store"};
string pinPath=Path.Combine(dir,"favorites.txt");
List<string> pins;
void LoadPins(){pins=new List<string>();
try{if(File.Exists(pinPath)){pins.AddRange(File.ReadAllLines(pinPath).Where(x=>apps.Any(a=>a.path==x)).Distinct().Take(12));return;}}catch{}
foreach(string name in fav){var a=apps.FirstOrDefault(x=>x.label==name);if(a!=null)pins.Add(a.path);}}
int Score(Entry a){return pins.IndexOf(a.path);}
void Pin(Entry app){if(pins.Contains(app.path))pins.Remove(app.path);
else{if(pins.Count==12)pins.RemoveAt(11);pins.Insert(0,app.path);}
try{SaveLines(pinPath,pins.ToArray());}catch{Notify("Could not save favorites");}
Filter();}

void Filter(){
string q=search.Text.Trim();
var seq=apps.Where(x=>AppName(x.label).IndexOf(q,StringComparison.CurrentCultureIgnoreCase)>=0||x.label.IndexOf(q,StringComparison.CurrentCultureIgnoreCase)>=0||x.label.Replace(" ","").IndexOf(q.Replace(" ",""),StringComparison.CurrentCultureIgnoreCase)>=0);
if(Grid){
    var tiles=seq.Where(x=>Score(x)>=0).OrderBy(Score).Take(12).ToList();
    tileCount=tiles.Count;
    seq=tiles.Concat(apps.Take(3));
}
else if(q.Length>0)seq=seq.OrderBy(x=>AppName(x.label).StartsWith(q,StringComparison.CurrentCultureIgnoreCase)?0:1);
found=seq.ToList();first=0;cursor=Grid?-1:0;hoverId=-1;Invalidate();}
[DllImport("user32.dll")] static extern bool LockWorkStation();
static readonly string[] powerNames={"Lock","Sleep","Sign out","Restart","Shut down"};

bool powerOpen,powerError;
int powerChoice=-1,powerIndex=-1;
void PowerPage(bool show,int choice=-1){
    if(show)feedback.Page(choice<0?new Rectangle(224,166,276,268):new Rectangle(47,126,426,166));
powerOpen=show;powerChoice=choice;powerIndex=-1;hoverId=-1;powerError=false;
    search.Visible=!show;if(!show)search.Focus();
    Invalidate();
}
void PowerBack(){PowerPage(powerChoice>=0);}
void PickPower(int id){
    if(id>=2)PowerPage(true,id);
    else ExecutePower(id);
}
void ExecutePower(int id){
    if(!powerOpen||id<0||id>=powerNames.Length||(id>=2&&powerChoice!=id))return;
    try{
        bool ok;
        if(id==0)ok=LockWorkStation();
        else if(id==1)ok=F.Application.SetSuspendState(F.PowerState.Suspend,false,false);
        else{
            string args=id==2?"/l":id==3?"/r /t 0":"/s /t 0";
            using(var proc=System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(
                Path.Combine(Environment.SystemDirectory,"shutdown.exe"),args){UseShellExecute=false,CreateNoWindow=true})){
                ok=proc!=null&&(!proc.WaitForExit(350)||proc.ExitCode==0);
            }
        }
        if(ok){Dismiss();return;}
    }catch(Exception ex){Log("Power: "+ex.GetType().Name);}
    PowerPage(true);powerError=true;
}
protected override bool ProcessCmdKey(ref F.Message msg,F.Keys key){
    if(!powerOpen)return base.ProcessCmdKey(ref msg,key);
    if(key==F.Keys.Escape||key==F.Keys.Back)PowerBack();
    else if(key==F.Keys.Enter||key==F.Keys.Space){
        if(powerChoice<0){if(powerIndex>=0)PickPower(powerIndex);}
        else if(powerIndex==1)ExecutePower(powerChoice);else PowerBack();
    }else if(key==F.Keys.Up||key==F.Keys.Down||key==F.Keys.Left||key==F.Keys.Right||key==F.Keys.Tab||key==(F.Keys.Shift|F.Keys.Tab)){
        int n=powerChoice<0?powerNames.Length:2;
        bool prev=key==F.Keys.Up||key==F.Keys.Left||key==(F.Keys.Shift|F.Keys.Tab);
        powerIndex=powerIndex<0?(prev?n-1:0):(powerIndex+n+(prev?-1:1))%n;
        hoverId=-1;Invalidate();
    }else return base.ProcessCmdKey(ref msg,key);
    return true;
}
void PowerGlyph(Graphics g,int id,int x,int y,Color color,float scale=1){
    var state=g.Save();g.TranslateTransform(x,y);g.ScaleTransform(scale,scale);
    using(var p=new Pen(color,1.55f){StartCap=LineCap.Round,EndCap=LineCap.Round,LineJoin=LineJoin.Round}){
        switch(id){
        case 0:
            g.DrawArc(p,-4,-8,8,8,180,180);g.DrawLine(p,-4,-4,-4,-2);g.DrawLine(p,4,-4,4,-2);
            using(var shape=Badge.Outline(-6.5f,-2,13,10,2.6f))g.DrawPath(p,shape);
            g.DrawLine(p,0,2,0,4);break;
        case 1:
            using(var moon=new GraphicsPath()){
                moon.AddBezier(1,-8,-11,-7,-10,9,1,8);
                moon.AddBezier(1,8,5,8,8,5,8,2);
                moon.AddBezier(8,2,2,3,-2,-3,1,-8);
                moon.CloseFigure();g.DrawPath(p,moon);
            }break;
        case 2:
            g.DrawLines(p,new[]{new Point(-2,-7),new Point(-7,-7),new Point(-7,7),new Point(-2,7)});
            g.DrawLine(p,-2,0,8,0);
            g.DrawLines(p,new[]{new Point(4,-4),new Point(8,0),new Point(4,4)});break;
        case 3:
            g.DrawArc(p,-7,-7,14,14,183,319);
            g.DrawLines(p,new[]{new Point(-7,-6),new Point(-7,-1),new Point(-2,-1)});break;
        default:g.DrawArc(p,-7,-6,14,14,-53,286);g.DrawLine(p,0,-8,0,0);break;
        }
    }
    g.Restore(state);
}
void PowerCard(Graphics g,int x,int y,int w,int h){
    for(int i=12;i>0;i-=3)Box(g,x-i,y+3-i,w+i*2,h+i*2,13+i,Color.FromArgb(24-i,Pc(Dye.StartBg)));
    Box(g,x,y,w,h,13,rail);
}
void DrawPower(Graphics g){
    Flat(g,0,0,Width,Height,Color.FromArgb(powerChoice<0?138:192,Pc(Dye.StartBg)));
    if(powerChoice<0){
        Box(g,448,458,42,42,6,field);PowerGlyph(g,4,469,479,petal);
        PowerCard(g,224,166,276,268);
        for(int i=0;i<5;i++){
            int id=i,y=176+47*i+(i>=3?13:0);
            bool on=Hot(233,y,258,45,()=>PickPower(id))||powerIndex==i;
            if(on)Box(g,233,y,258,45,6,field);
            PowerGlyph(g,i,259,y+22,i==4?petal:on?snow:lavender);
            Write(g,T(powerNames[i]),285,y,180,44,14,i==4?petal:snow,on);
            if(i>=2)Chevron(g,468,y+22,on?snow:quiet);
        }
        Hairline(g,244,322,231,slate);
        if(powerError)Write(g,T("Action unavailable"),200,120,300,40,14,petal,true,true);
        Hot(224,166,276,268,()=>{});
    }else{
        int action=powerChoice;
        PowerCard(g,47,126,426,166);
        PowerGlyph(g,action,82,166,petal,1.15f);
        Write(g,T(powerNames[action])+"?",106,145,340,40,19,snow,true);
        Write(g,T("Save your work before continuing."),69,185,385,30,14,quiet);
        for(int i=0;i<2;i++){
            int x=68+196*i;
            bool on=Hot(x,232,188,42,i==0?(Action)PowerBack:()=>ExecutePower(action))||powerIndex==i;
            Box(g,x,232,188,42,8,i==0?field:petal);
            if(on)Box(g,x,232,188,42,8,Color.FromArgb(38,i==0?snow:rail));
            Write(g,T(i==0?"Cancel":powerNames[action]),x,232,188,42,14,i==0?snow:PreferencesView.Readable(rail,petal),true,true);
        }
        Hot(47,126,426,166,()=>{});
    }
    Hot(0,0,Width,Height,PowerBack);
}
void KeysIn(object s,F.KeyEventArgs e){
if(powerOpen){e.SuppressKeyPress=true;return;}
if(e.KeyCode==F.Keys.Escape){if(!Grid&&(!searchMode||search.TextLength>0)){search.Clear();all=searchMode&&!centered;Filter();}else Dismiss();}
else if(e.KeyCode==F.Keys.Enter)RunEntry(Math.Max(0,cursor));
else if(e.KeyCode==F.Keys.Up||e.KeyCode==F.Keys.Down||(Grid&&(e.KeyCode==F.Keys.Left||e.KeyCode==F.Keys.Right))){
if(found.Count==0)cursor=-1;
else if(cursor<0)cursor=0;
else if(Grid&&e.KeyCode==F.Keys.Down&&cursor<tileCount)
    cursor=cursor+6<tileCount?cursor+6:Math.Min(tileCount,found.Count-1);
else if(Grid&&e.KeyCode==F.Keys.Up&&cursor<tileCount)
    cursor=Math.Max(0,cursor-6);
else cursor=Math.Min(found.Count-1,Math.Max(0,cursor+(e.KeyCode==F.Keys.Left||e.KeyCode==F.Keys.Up?-1:1)));
if(!Grid)first=Math.Max(0,Math.Min(cursor,Math.Max(first,cursor-5)));Invalidate();}
else return;e.SuppressKeyPress=true;}
protected override void OnMouseWheel(F.MouseEventArgs e){if(powerOpen||Grid)return;
first=Math.Max(0,Math.Min(found.Count-6,first-3*Math.Sign(e.Delta)));cursor=Math.Max(first,Math.Min(first+5,cursor));Invalidate();}
void RunEntry(int index){
if(index<0||index>=found.Count)return;var a=found[index];IntPtr pidl=IntPtr.Zero;
try{if(SHParseDisplayName(ShellPath(a),IntPtr.Zero,out pidl,0,IntPtr.Zero)!=0){Notify("App unavailable");return;}
var run=new ExecuteInfo{size=Marshal.SizeOf(typeof(ExecuteInfo)),mask=0x10c,pidl=pidl,show=1};
if(ShellExecuteEx(ref run))Dismiss();else Notify("Could not open this app");}
catch{Notify("Could not open this app");}finally{if(pidl!=IntPtr.Zero)Marshal.FreeCoTaskMem(pidl);}}
public void Localize(){
((SearchField)search).Hint=T("Search applications");search.Invalidate();
Text=T(searchMode?"Yozakura Search":"Yozakura Start");Reload();Invalidate();}
static string AppName(string s){
switch(s){case "File Explorer":case "Calculator":case "Settings":case "Photos":case "Notepad":return T(s);default:return s;}}
void AppRow(Graphics g,int index,int x,int y,int w,int h,bool compact){
    var app=found[index];bool selected=cursor==index;
    bool hover=Hot(x,y,w-40,h,()=>RunEntry(index));
    if(hover||selected)Box(g,x,y,w,h,6,Pc(Dye.Hover));
    var ico=VisibleIcon(app);int cy=y+h/2;
    int side=compact?23:26;
    if(ico!=null)g.DrawIcon(ico,new Rectangle(x+23-side/2,cy-side/2,side,side));
    else Mark(g,"\uE8A9",x+23,cy,17,quiet);
    bool hint=hover||selected;
    Write(g,AppName(app.label),x+54,y,w-(hint?136:103),h,compact?13:14,snow,selected);
    if(hint)ReturnKey(g,x+w-60,cy,lavender);
    bool on=Hot(x+w-40,y,40,h,()=>Pin(app));bool pinned=pins.Contains(app.path);
    Mark(g,pinned?"\uE735":"\uE734",x+w-20,cy,15,on?snow:pinned?petal:quiet);
}
void PinnedApp(Graphics g,int i){
    var app=found[i];
    int x=65+i%6*78,y=142+i/6*83;
    bool hover=Hot(x-38,y-26,76,80,()=>RunEntry(i));
    if(hover||cursor==i)Box(g,x-38,y-26,76,80,6,Pc(Dye.Hover));
    var ico=VisibleIcon(app);
    if(ico!=null)g.DrawIcon(ico,new Rectangle(x-16,y-16,32,32));
    string name=app.label=="Microsoft Edge"?"Edge":AppName(app.label);
    int split=name.Length>13?name.LastIndexOf(' ',Math.Min(11,name.Length-1)):-1;
    if(split>0){
        Write(g,name.Substring(0,split),x-38,y+20,76,16,11,snow,false,true);
        Write(g,name.Substring(split+1),x-38,y+35,76,16,11,snow,false,true);
    }else Write(g,name,x-39,y+19,78,28,11,snow,false,true);
}
void AppHeading(Graphics g,int cy){
    string target=T(Grid?"Show all":"Pinned");
    int w=Math.Max(93,39+target.Length*7);
    int x=482-w;
    bool h=Hot(x,cy-16,w,32,()=>{
        feedback.Page(new Rectangle(0,71,520,376));
        if(Grid)all=true;else{all=false;search.Clear();}
        Filter();search.Focus();
    });
    Box(g,x,cy-14,w,28,5,h?Pc(Dye.Hover):field);
    Write(g,target,x+4,cy-14,w-26,28,12,snow,false,true);
    Chevron(g,469,cy,snow,Grid?1:-1);
    Write(g,T(Grid||all?"All apps":"Results"),38,cy-17,273,34,14,snow,true);
}
protected override void Render(Graphics g){
    passive=powerOpen;
    Box(g,29,25,462,36,18,field);
    using(var shape=Badge.Outline(29.5f,25.5f,461,35,18))
    using(var pen=new Pen(Color.FromArgb(110,slate)))g.DrawPath(pen,shape);
    Magnifier(g,51,43,snow,.86f);
    Hot(29,25,418,36,()=>search.Focus());
    if(!search.Visible||powerOpen)Write(g,search.TextLength==0?T("Search applications"):search.Text,73,25,370,36,13,search.TextLength==0?quiet:snow);
    if(search.TextLength>0)Tool(469,43,"\uE711",()=>{search.Clear();search.Focus();});
    else Hot(447,25,44,36,()=>search.Focus());
    if(Grid){
        Write(g,T("Pinned"),38,77,300,34,14,snow,true);
        for(int i=0;i<tileCount;i++)PinnedApp(g,i);
        if(tileCount==0)Write(g,T("Choose stars in All apps to add favorites"),25,164,470,40,14,quiet,false,true);
        AppHeading(g,299);
        for(int j=tileCount;j<found.Count;j++)AppRow(g,j,28,317+(j-tileCount)*39,458,38,true);
    }else{
        AppHeading(g,94);
        for(int i=first;i<Math.Min(found.Count,first+6);i++)AppRow(g,i,28,119+(i-first)*53,458,50,false);
        if(found.Count>6){int thumb=Math.Max(22,6*305/found.Count);Box(g,501,123+first*(305-thumb)/(found.Count-6),3,thumb,1,Pc(Dye.Scroll));}
        if(found.Count==0){
            Magnifier(g,260,242,quiet,1.2f);
            Write(g,T("No matching applications"),20,263,480,44,14,quiet,false,true);
        }
    }
    Flat(g,0,449,520,61,rail);Hairline(g,0,449,520,slate);
    bool hover=Hot(28,458,225,42,()=>Shortcut(11));if(hover)Box(g,28,458,225,42,6,field);
    Mark(g,session==0?"\uE916":timerSeconds==0?"\uE769":"\uE768",49,479,18,session==0?snow:petal);
    Write(g,T(session==0||focus?"Focus":"Break"),70,458,125,42,13,snow);
    int minutesX=lang==2?181:lang==1?150:121;
    Write(g,session==0?focusMinutes+" min":CountTime(),minutesX,458,80,42,12,quiet);
    if(session!=0)Tool(278,479,"\uE71A",()=>Session(0));
    Tool(368,479,"\uE9E9",()=>{Dismiss();OpenDeck();});
    Tool(417,479,"\uE713",()=>{Dismiss();OpenSettings();});
    bool active=Hot(448,458,42,42,()=>PowerPage(true));
    if(active)Box(g,448,458,42,42,6,field);
    PowerGlyph(g,4,469,479,active?petal:snow);
    passive=false;if(powerOpen)DrawPower(g);
}
public void Open(bool center,bool direct=false){
var b=F.Screen.PrimaryScreen.WorkingArea;if(!center)b.Height=Math.Min(b.Height,F.Screen.PrimaryScreen.Bounds.Height-Math.Max(40,shellHeight));var dest=new Point(b.Left+(b.Width-Width)/2,center?b.Top+(b.Height-Height)/2:b.Bottom-Height-12);
if(powerOpen)PowerPage(false);hoverId=-1;centered=center;searchMode=center||direct;Text=T(searchMode?"Yozakura Search":"Yozakura Start");search.Clear();all=direct;Filter();ActiveControl=search;motion.Enter(dest);search.Focus();search.Invalidate();
if(direct&&Visible&&!motion.exiting)BeginInvoke((Action)(()=>{if(!IsDisposed&&Visible&&!motion.exiting&&searchMode&&!centered){ActiveControl=search;search.Focus();}}));}
}
}

partial class Sakura {
static int lang;
static readonly string[] langNames={"English","Polski","Français"};
static readonly string[] locales={"en","pl","fr"};
static string LanguagePath{get{return Path.Combine(dir,"language.txt");}}
static readonly Dictionary<string,string[]> words=LoadWords();
static Dictionary<string,string[]> LoadWords(){
var d=new Dictionary<string,string[]>(StringComparer.Ordinal);
foreach(string row in translations.Split(new[]{'\n','\r'},StringSplitOptions.RemoveEmptyEntries)){
var parts=row.Split('|');d.Add(parts[0],parts);}
return d;}
static string T(string key){string[] row;return key!=null&&words.TryGetValue(key,out row)?row[lang]:key;}
static string LocalDate(){
return DateTime.Now.ToString(lang==2?"dddd d MMMM":"dddd, d MMMM",System.Globalization.CultureInfo.GetCultureInfo(locales[lang]));}
static string LocalForecast(string s){
if(string.IsNullOrEmpty(s)||lang==0)return s;
int pos=s.LastIndexOf(' ');if(pos<0)return s;
int sep=s.LastIndexOf("    ",StringComparison.Ordinal);if(sep<0)return s;
return s.Substring(0,sep+4)+T(s.Substring(sep+4));}
static void TrayForecast(){
if(weatherPlace==null){tray.Text="Yozakura";return;}string line=weatherPlace.Name+"    "+LocalForecast(forecast);tray.Text="Yozakura  •  "+line.Substring(0,Math.Min(48,line.Length));}
static void ReadLanguage(){if(installed)lang=Math.Max(0,Array.IndexOf(locales,InstallSetting("Locale")));
foreach(string file in new[]{LanguagePath,LanguagePath+".bak"})try{
if(!File.Exists(file))continue;int i=Array.IndexOf(locales,File.ReadAllText(file).Trim());if(i>=0){lang=i;return;}}catch(IOException){}}
static void SetLanguage(int i){
if(i==lang||i<0||i>2)return;
try{AtomicSave(LanguagePath,locales[i]);}catch{Notify(T("Could not save language"));return;}
lang=i;FlushType();date=LocalDate();
if(settings!=null&&!settings.IsDisposed){settings.Text=T("Yozakura settings");settings.Invalidate();}
if(hubForm!=null&&!hubForm.IsDisposed)hubForm.Localize();
if(deck!=null&&!deck.IsDisposed)deck.Localize();
if(tray!=null){TrayForecast();if(tray.ContextMenuStrip!=null)TranslateTray(tray.ContextMenuStrip.Items);}
if(widget!=IntPtr.Zero){ShellLabels(lang);Draw();}}
static void ShellLabels(int language){
string[] ids={"00","01","02","03","04","05","10","11","12","13","14"};
string[] verbs={"settings","widgets","pause","icons","controls","mixer","start","launcher","focus","stop","gpu"};
string[] names={"Settings","Show or hide widgets","Pause or resume wallpaper","Toggle pinned icons","Controls","Volume mixer","Start menu","Search apps","Start or pause focus","End timer","Toggle GPU overlay"};
for(int j=0;j<ids.Length;j++)try{
using(var key=Microsoft.Win32.Registry.CurrentUser.OpenSubKey(@"Software\Classes\DesktopBackground\Shell\Yozakura\shell\"+ids[j],true)){
if(key==null)continue;using(var action=key.OpenSubKey("command")){
if(action==null||!String.Equals((string)action.GetValue(""),"\""+F.Application.ExecutablePath+"\" "+verbs[j],StringComparison.OrdinalIgnoreCase))continue;}
string label=key.GetValue("") as string;var row=words[names[j]];
if(row.Contains(label)&&label!=row[language])key.SetValue("",row[language]);}}
catch(Exception e){Log("Menu language "+e.GetType().Name);}}
static void TranslateTray(F.ToolStripItemCollection items){
foreach(F.ToolStripItem it in items){
var m=it as F.ToolStripMenuItem;if(m==null)continue;
var tag=m.Tag as string[];if(tag!=null){m.Text=T(tag[0]);if(tag[0]=="Search apps")tag[2]="Alt + "+T("Space");}
if(m.HasDropDownItems)TranslateTray(m.DropDownItems);}}
class MenuInk:F.ToolStripProfessionalRenderer {
public MenuInk():base(new Colors()){RoundedEdges=false;}
protected override void OnRenderToolStripBorder(F.ToolStripRenderEventArgs e){}
protected override void OnRenderImageMargin(F.ToolStripRenderEventArgs e){}
protected override void OnRenderItemCheck(F.ToolStripItemImageRenderEventArgs e){}
protected override void OnRenderMenuItemBackground(F.ToolStripItemRenderEventArgs e){
var g=e.Graphics;g.SmoothingMode=SmoothingMode.AntiAlias;
if(e.Item.Selected)Box(g,6,1,e.Item.Width-12,e.Item.Height-2,6,Pc(Dye.TrayHover));}
protected override void OnRenderSeparator(F.ToolStripSeparatorRenderEventArgs e){
Hairline(e.Graphics,17,e.Item.Height/2,e.Item.Width-34,slate);}
protected override void OnRenderItemText(F.ToolStripItemTextRenderEventArgs e){
var m=e.Item as F.ToolStripMenuItem;var tag=e.Item.Tag as string[];
if(m==null||tag==null){base.OnRenderItemText(e);return;}
int w=m.Width,h=m.Height;
Color symbol=m.Checked||m.Selected?petal:Pc(Dye.TrayIcon);
if(!m.Checked&&tag[0]=="Search apps")Magnifier(e.Graphics,24,h/2,symbol,.78f);
else Mark(e.Graphics,m.Checked?"\uE73E":tag[1],24,h/2,15,symbol);
Write(e.Graphics,m.Text,45,0,w-(tag[2]==""?(m.HasDropDownItems?82:62):151),h,13,Pc(Dye.TrayText),m.Checked);
if(tag[2]!="")HorizontalEnd(e.Graphics,tag[2],w-17,0,97,h,12,Pc(Dye.TrayHint));}
protected override void OnRenderArrow(F.ToolStripArrowRenderEventArgs e){
e.Graphics.SmoothingMode=SmoothingMode.AntiAlias;Chevron(e.Graphics,e.Item.Width-24,e.Item.Height/2,Pc(Dye.TrayHint));}
}
static F.ToolStripMenuItem TrayEntry(F.ToolStripDropDown m,string name,string glyph,Action action,string shortcut="",F.ToolStripMenuItem existing=null){
var entry=existing??new F.ToolStripMenuItem();
entry.AutoSize=false;entry.Size=new Size(m is F.ContextMenuStrip?356:270,32);
entry.Tag=new[]{name,glyph,shortcut};entry.Text=T(name);
if(action!=null)entry.Click+=(s,e)=>action();
if(existing==null)m.Items.Add(entry);return entry;}
static F.ToolStripDropDown TrayGroup(F.ContextMenuStrip m,string name,string glyph){
var sub=TrayEntry(m,name,glyph,null).DropDown;sub.MinimumSize=new Size(265,0);
sub.Renderer=m.Renderer;sub.BackColor=m.BackColor;
var list=sub as F.ToolStripDropDownMenu;if(list!=null)list.ShowImageMargin=false;
sub.Opened+=(s,e)=>Rounded(sub,18);return sub;}
static void MakeMenu(){
var m=new F.ContextMenuStrip{Renderer=new MenuInk(),ShowImageMargin=false,ShowCheckMargin=false,ForeColor=Color.LavenderBlush,BackColor=Pc(Dye.Tray),Font=new Font("Segoe UI",10)};
m.Padding=new F.Padding(1,6,1,6);m.MinimumSize=new Size(359,0);RoundMenu(m);tray.ContextMenuStrip=m;
tray.MouseClick+=(o,e)=>{if(e.Button==F.MouseButtons.Left)OpenDeck();};
TrayEntry(m,"Quick settings","\uE9E9",()=>OpenDeck(),"Win + A");
TrayEntry(m,"Start menu","\uE8A9",()=>OpenHub(false),"Win");
TrayEntry(m,"Search apps","\uE721",()=>OpenHub(true),"Alt + "+T("Space"));
TrayEntry(m,"Clipboard","\uE77F",()=>OpenDeck(2),"Win + V");
TrayEntry(m,"Volume mixer","\uE767",()=>OpenDeck(1),"Ctrl + Alt + B");
m.Items.Add(new F.ToolStripSeparator());
TrayEntry(m,"Focus / pause","\uE916",()=>Shortcut(11),"Ctrl + Alt + F");
TrayEntry(m,"End timer","\uE71A",()=>Session(0));
TrayEntry(m,"Cinema mode","\uE8B2",Cinema,"Ctrl + Alt + J");
TrayEntry(m,"Performance monitor","\uE9D9",()=>Shortcut(10),"Ctrl + Alt + G");
var sound=TrayGroup(m,"Music","\uE8D6");
TrayEntry(sound,"Volume","\uE767",()=>{volumeUntil=DateTime.UtcNow.AddSeconds(4);hoverUntil=DateTime.UtcNow.AddSeconds(4);});
TrayEntry(sound,"Previous track","\uE892",()=>ControlTrack(-1));
TrayEntry(sound,"Play / Pause","\uE768",()=>ControlTrack(0));
TrayEntry(sound,"Next track","\uE893",()=>ControlTrack(1));
m.Items.Add(new F.ToolStripSeparator());
var pause=pauseItem=TrayEntry(m,"Pause wallpaper","\uE769",null,"Ctrl + Alt + P");
pause.CheckOnClick=true;pause.CheckedChanged+=(o,e)=>{paused=pause.Checked;Tick();};
var hide=showWidgets=TrayEntry(m,"Hide widgets","\uE7B3",null,"Ctrl + Alt + W");
hide.CheckOnClick=true;hide.CheckedChanged+=(o,e)=>WidgetVisibility();
TrayEntry(m,"Reset clock position","\uE777",()=>{DefaultPosition();SavePosition();});
var src=TrayGroup(m,"Sources","\uE71B");
TrayEntry(src,"Weather","\uE753",()=>Launch("https://open-meteo.com/"),"Open-Meteo");
m.Items.Add(new F.ToolStripSeparator());
AddRouting(m);TrayEntry(m,"Use Yozakura for Windows controls","\uE7F4",null,"",routeItem);
TrayEntry(m,"Settings","\uE713",OpenSettings,"Ctrl + Alt + Y");
TrayEntry(m,"Exit","\uE7E8",()=>F.Application.Exit());
m.Opening+=(s,e)=>{var tag=(string[])m.Items[2].Tag;tag[2]="Alt + "+T("Space");};
}
const string translations=@"Start Yozakura|Uruchom Yozakura|Lancer Yozakura
Exit the other copy of Yozakura first.|Najpierw zamknij drugą kopię Yozakury.|Fermez d’abord l’autre copie de Yozakura.
Choose video|Wybierz film|Choisir une vidéo
Windows wallpaper|Tapeta Windows|Fond d’écran Windows
Original wallpaper|Oryginalna tapeta|Fond d’écran d’origine
Choose a local video. It stays in its current folder.|Wybierz film z dysku. Plik zostanie w swoim folderze.|Choisissez une vidéo locale. Le fichier reste dans son dossier.
Muted playback on repeat|Odtwarzanie w pętli bez dźwięku|Lecture en boucle sans son
Could not read the wallpaper list|Nie udało się odczytać listy tapet|Impossible de lire la liste des fonds d’écran
Cannot play this video|Nie można odtworzyć filmu. Spróbuj MP4 z kodekiem H.264.|Lecture impossible. Essayez un fichier MP4 en H.264.
Video not found|Nie znaleziono filmu. Wybierz plik ponownie.|Vidéo introuvable. Sélectionnez à nouveau le fichier.
Locations|Lokalizacje|Lieux
World clock|Zegar światowy|Horloge mondiale
Not set|Nie ustawiono|Non défini
City or country|Miasto lub kraj|Ville ou pays
Search|Szukaj|Rechercher
Clear location|Usuń lokalizację|Effacer le lieu
Searching…|Wyszukiwanie…|Recherche…
Select a result to save it.|Wybierz wynik, żeby go zapisać.|Sélectionnez un résultat pour l’enregistrer.
Enter at least two letters|Wpisz co najmniej dwie litery|Saisissez au moins deux lettres
No locations found|Nie znaleziono lokalizacji|Aucun lieu trouvé
Search unavailable. Try again.|Wyszukiwanie niedostępne. Spróbuj ponownie.|Recherche indisponible. Réessayez.
Search and weather by Open-Meteo|Wyszukiwanie i pogoda z Open-Meteo|Recherche et météo par Open-Meteo
Use sunrise and sunset at the weather location.|Według wschodu i zachodu słońca w miejscu prognozy.|Selon les heures de lever et de coucher du soleil.
Player volume unavailable|Głośność odtwarzacza niedostępna|Volume du lecteur indisponible
Waiting for Spotify or Spotifast|Czekam na Spotify lub Spotifast|En attente de Spotify ou Spotifast
Dynamic Island|Wyspa|Îlot dynamique
Island width|Szerokość wyspy|Largeur de l’îlot
Island height|Wysokość wyspy|Hauteur de l’îlot
Synced lyrics|Tekst piosenki|Paroles synchronisées
Show lyrics when available.|Pokazuj tekst, jeśli jest dostępny.|Afficher les paroles disponibles.
Follow the output volume during playback.|Reaguj na dźwięk podczas odtwarzania.|Suivre le son pendant la lecture.
Device and download alerts|Urządzenia i pobieranie|Appareils et téléchargements
Audio, microphone, Wi-Fi, Bluetooth and downloads|Dźwięk, mikrofon, Wi-Fi, Bluetooth i pobrane pliki|Son, microphone, Wi-Fi, Bluetooth et téléchargements
Output   ·   Clipboard   ·   Focus / pause   ·   Stop|Wyjście audio   ·   Schowek   ·   Skupienie / pauza   ·   Stop|Sortie   ·   Presse-papiers   ·   Concentration / pause   ·   Arrêt
Audio output|Wyjście audio|Sortie audio
Audio switch unavailable|Nie można zmienić wyjścia|Sortie indisponible
Download complete|Pobrano|Téléchargé
Microphone muted|Mikrofon wyciszony|Micro coupé
Microphone on|Mikrofon włączony|Micro activé
Audio disconnected|Odłączono audio|Audio déconnecté
Wi-Fi disconnected|Rozłączono Wi-Fi|Wi-Fi déconnecté
Low battery|Słaba bateria|Batterie faible
Disconnected|Rozłączono|Déconnecté
Advanced|Zaawansowane|Avancé
Presets|Palety|Palettes
Customize|Dostosuj|Personnaliser
Accent|Akcent|Accent
Buttons and fields|Przyciski i pola|Boutons et champs
Text|Tekst|Texte
Default|Domyślna|Par défaut
Save as preset|Zapisz paletę|Enregistrer sous
Preset name|Nazwa palety|Nom de la palette
Enter a name|Wpisz nazwę|Saisissez un nom
Name already in use|Ta nazwa jest już zajęta|Ce nom est déjà utilisé
Save|Zapisz|Enregistrer
Select a preset, then apply.|Wybierz paletę i kliknij „Zastosuj”.|Choisissez une palette, puis appliquez-la.
Preset saved|Zapisano paletę|Palette enregistrée
Applied|Zastosowano|Modifications appliquées
Colors|Kolory|Couleurs
Brightness|Jasność|Luminosité
Reset|Przywróć|Rétablir
Reset all|Przywróć wszystko|Tout réinitialiser
Output|Wyjście audio|Sortie audio
Power|Zasilanie|Alimentation
Lock|Zablokuj|Verrouiller
Sleep|Uśpij|Mettre en veille
Sign out|Wyloguj się|Se déconnecter
Restart|Uruchom ponownie|Redémarrer
Shut down|Zamknij system|Arrêter
Action unavailable|Akcja niedostępna|Action indisponible
Save your work before continuing.|Zapisz swoją pracę przed kontynuowaniem.|Enregistrez votre travail avant de continuer.
Cancel|Anuluj|Annuler
Apply|Zastosuj|Appliquer
Default color|Kolor domyślny|Couleur par défaut
Custom color|Kolor własny|Couleur personnalisée
Saved|Zapisano|Enregistré
Save failed|Błąd zapisu|Échec de l’enregistrement
Use #RRGGBB|Użyj #RRGGBB|Utilisez #RRGGBB
Workspace|Przestrzeń robocza|Espace de travail
Personalization|Personalizacja|Personnalisation
Desktop|Pulpit|Bureau
Media|Multimedia|Médias
Behavior|Zachowanie|Comportement
Focus|Skupienie|Concentration
Shortcuts|Skróty|Raccourcis
Monitor|Wydajność|Performances
Language|Język|Langue
Interface language|Język interfejsu|Langue de l’interface
Changes apply immediately to Yozakura.|Zmiana od razu obejmie całą Yozakurę.|La langue de Yozakura change immédiatement.
Could not save language|Nie udało się zapisać języka|Impossible d’enregistrer la langue
Yozakura settings|Ustawienia Yozakury|Paramètres de Yozakura
Quick settings|Szybkie ustawienia|Réglages rapides
Settings|Ustawienia|Paramètres
Widgets hidden|Widżety ukryte|Widgets masqués
Profile|Profil|Profil
Automatic|Auto|Auto
Day|Dzień|Jour
Night|Noc|Nuit
Gaming|Gry|Jeu
Widget size|Rozmiar widżetu|Taille du widget
Opacity|Krycie|Opacité
Dim after sunset|Przyciemnij po zachodzie|Assombrir au crépuscule
Reset position|Przywróć pozycję|Réinitialiser la position
Done|Gotowe|Terminé
Player|Odtwarzacz|Lecteur
Album artwork|Okładki albumów|Pochettes d’album
Show the cover on the desktop and in the player.|Pokaż okładkę na pulpicie i w odtwarzaczu.|Afficher la pochette sur le bureau et dans le lecteur.
Artwork colors|Kolory z okładki|Couleurs de la pochette
Use the cover colors in the desktop widget.|Dopasuj kolory widżetu do okładki.|Adapter les couleurs du widget à la pochette.
Audio waveform|Wizualizacja dźwięku|Visualisation audio
Follow the music as it plays.|Animuj falę w rytm muzyki.|Animer l’onde au rythme de la musique.
Dynamic island|Dynamiczna wyspa|Îlot dynamique
Move to the top center of the screen to expand it.|Najedź na środek górnej krawędzi ekranu, aby ją rozwinąć.|Survolez le centre du bord supérieur de l’écran pour le déployer.
Notification names|Nazwy aplikacji|Noms des applications
Show the app name without the message.|Pokazuj nazwę aplikacji bez treści wiadomości.|Afficher le nom de l’application sans le message.
Notifications|Powiadomienia|Notifications
Open mixer|Otwórz mikser|Ouvrir le mixeur
Floating taskbar|Pływający pasek zadań|Barre des tâches flottante
Inset the taskbar and round its corners.|Dodaj margines i zaokrąglij rogi paska.|Ajouter une marge et arrondir les angles de la barre.
Expand on hover|Rozszerzaj po najechaniu|Agrandir au survol
Widen the bar when the pointer reaches it.|Rozszerz pasek, gdy najedziesz na niego kursorem.|Élargir la barre au passage du pointeur.
Hide desktop icons|Ukrywaj ikony pulpitu|Masquer les icônes du bureau
Move to the screen edges to show them.|Przesuń kursor do krawędzi ekranu, aby je pokazać.|Déplacez le pointeur vers les bords pour les afficher.
Animated cursor|Animowany kursor|Curseur animé
Use the rose pointer.|Użyj różowego wskaźnika.|Utiliser le pointeur rose.
Gaming mode|Tryb gry|Mode jeu
Pause the wallpaper behind full-screen apps.|Wstrzymuj tapetę w trybie pełnoekranowym.|Mettre le fond d’écran en pause en plein écran.
Performance monitor|Monitor wydajności|Moniteur de performances
Show the selected readings in games.|Pokazuj wybrane odczyty w grach.|Afficher les mesures choisies en jeu.
App launcher|Wyszukiwarka aplikacji|Lanceur d’applications
Search apps from any window with Alt + Space.|Szukaj aplikacji w dowolnym oknie przez Alt + Spacja.|Rechercher une application avec Alt + Espace.
Session length|Czas sesji|Durée des sessions
Break|Przerwa|Pause
Ready|Gotowe|Prêt
Start focus|Rozpocznij sesję|Démarrer la session
Resume|Wznów|Reprendre
Pause|Wstrzymaj|Suspendre
Stop|Zakończ|Arrêter
Always visible|Zawsze widoczny|Toujours visible
Pin outside games|Przypnij poza grami|Afficher hors des jeux
CPU usage|Obciążenie CPU|Utilisation CPU
CPU temperature|Temperatura CPU|Température CPU
RAM usage|Użycie RAM|Utilisation RAM
GPU usage|Obciążenie GPU|Utilisation GPU
GPU temperature|Temperatura GPU|Température GPU
Waiting for Core Temp|Czekam na Core Temp|En attente de Core Temp
Background|Tło|Arrière-plan
Start Core Temp|Uruchom Core Temp|Lancer Core Temp
Transparent|Przezroczyste|Transparent
Solid|Pełne|Opaque
Start menu|Menu Start|Menu Démarrer
Mixer|Mikser|Mixeur
Clipboard|Schowek|Presse-papiers
Window layouts|Układy okien|Disposition des fenêtres
File preview|Podgląd pliku|Aperçu du fichier
Cinema mode|Tryb kinowy|Mode cinéma
Desktop widgets|Widżety pulpitu|Widgets du bureau
Pause wallpaper|Wstrzymaj tapetę|Suspendre le fond d’écran
Music controls|Sterowanie muzyką|Lecture audio
Space|Spacja|Espace
Search applications|Szukaj aplikacji|Rechercher une application
Could not save favorites|Nie zapisano ulubionych|Favoris non enregistrés
App unavailable|Aplikacja niedostępna|Application indisponible
Could not open this app|Nie można uruchomić aplikacji|Ouverture impossible
Favorites|Ulubione|Favoris
Pinned|Przypięte|Épinglées
Show all|Pokaż wszystkie|Tout afficher
All apps|Wszystkie aplikacje|Toutes les applications
Results|Wyniki|Résultats
Choose stars in All apps to add favorites|Dodaj aplikacje do ulubionych, klikając gwiazdki na liście.|Cliquez sur une étoile pour ajouter un favori.
No matching applications|Brak pasujących aplikacji|Aucune application trouvée
Yozakura Search|Wyszukiwarka Yozakury|Recherche Yozakura
Yozakura Start|Start Yozakury|Démarrer Yozakura
File Explorer|Eksplorator|Explorateur
Notepad|Notatnik|Bloc-notes
Calculator|Kalkulator|Calculatrice
Photos|Zdjęcia|Photos
Controls|Panel|Réglages
Tools|Narzędzia|Outils
Yozakura controls|Panel Yozakury|Commandes Yozakura
Seeking unavailable for this track|Nie można przewinąć utworu|Avance impossible sur ce titre
Unavailable on this device|Funkcja niedostępna|Fonction indisponible
Spotifast not found|Nie znaleziono Spotifast|Spotifast introuvable
Widgets restored|Widżety przywrócone|Widgets restaurés
Select an app, then press Ctrl + Alt + K|Wybierz okno i użyj Ctrl + Alt + K|Fenêtre puis Ctrl + Alt + K
Window layout unavailable|Nie można ułożyć okna|Disposition indisponible
Select a file in Explorer first|Wybierz plik w Eksploratorze|Choisissez un fichier
Preview unavailable|Podgląd niedostępny|Aperçu indisponible
Text and image files up to 32 MB|Tekst i obrazy do 32 MB|Textes et images de 32 Mo max.
Preview unavailable for this file|Nie można wyświetlić pliku|Aperçu impossible
System sounds|Dźwięki systemu|Sons système
Search copied text|Szukaj w schowku|Rechercher dans le presse-papiers
Reading Windows history…|Wczytywanie historii…|Lecture de l’historique…
Enable Clipboard history in Windows Settings|Włącz historię schowka w Windows|Activez l’historique dans Windows
Windows history unavailable|Historia schowka niedostępna|Historique indisponible
No matching text|Brak pasujących wpisów|Aucun résultat
Refresh to check the adapter|Odśwież, aby sprawdzić kartę|Actualisez pour vérifier la carte
No adapter found|Nie znaleziono karty|Aucune carte détectée
Turn on to see available networks|Włącz Wi-Fi, aby zobaczyć sieci|Activez le Wi-Fi pour voir les réseaux
Turn on to see available devices|Włącz Bluetooth, aby wykryć urządzenia|Activez Bluetooth pour voir les appareils
Adapter unavailable|Karta niedostępna|Carte indisponible
Wi-Fi scan needs location access|Zezwól na dostęp do lokalizacji|Autorisez l’accès à la localisation
Bluetooth access denied|Brak dostępu do Bluetooth|Accès Bluetooth refusé
Scan unavailable. Try refreshing.|Nie udało się wyszukać. Odśwież listę.|Recherche impossible. Actualisez.
Windows blocked radio control|Windows blokuje przełącznik|Commande bloquée par Windows
Could not change the radio state|Nie udało się przełączyć modułu|Changement d’état impossible
Open|Otwarta|Ouvert
Secured|Zabezpieczona|Sécurisé
Connected|Połączono|Connecté
Wi-Fi adapter unavailable|Karta Wi-Fi niedostępna|Carte Wi-Fi indisponible
Paired|Sparowano|Associé
Nearby|W pobliżu|À proximité
On|Wł.|Activé
Off|Wył.|Désactivé
Mute|Wyc.|Muet
Updating…|Aktualizowanie…|Mise à jour…
Scanning…|Wyszukiwanie…|Recherche…
Available networks|Dostępne sieci|Réseaux disponibles
Bluetooth devices|Urządzenia Bluetooth|Appareils Bluetooth
Looking for networks…|Szukam sieci…|Recherche de réseaux…
Looking for devices…|Szukam urządzeń…|Recherche d’appareils…
Wi-Fi is off|Wi-Fi jest wyłączone|Wi-Fi désactivé
Bluetooth is off|Bluetooth jest wyłączony|Bluetooth désactivé
No networks found|Nie znaleziono sieci|Aucun réseau trouvé
No devices found|Nie znaleziono urządzeń|Aucun appareil trouvé
Display settings|Ustawienia ekranu|Paramètres d’affichage
Open player|Otwórz odtwarzacz|Ouvrir le lecteur
Exit cinema|Wyłącz kino|Quitter le cinéma
Cinema|Kino|Cinéma
Master volume|Głośność główna|Volume général
No active audio sessions|Żadna aplikacja nie odtwarza dźwięku|Aucune session audio active
Windows mixer|Mikser Windows|Mixeur Windows
History settings|Historia schowka|Historique
Arrange active window|Ułóż aktywne okno|Placer la fenêtre active
Left half|Lewa połowa|Moitié gauche
Right half|Prawa połowa|Moitié droite
Center|Środek|Centre
Left third|Lewa ⅓|Tiers gauche
Middle|Środek ⅓|Tiers central
Right third|Prawa ⅓|Tiers droit
Volume mixer|Mikser głośności|Mixeur de volume
Clipboard search|Szukaj w schowku|Recherche de texte
Copied|Skopiowano|Copié
Clipboard busy|Schowek jest zajęty|Presse-papiers occupé
Play a track in Spotifast|Włącz utwór w Spotifast|Lancez un titre dans Spotifast
Playback controls unavailable|Sterowanie niedostępne|Commandes indisponibles
Check Spotifast|Sprawdź Spotifast|Vérifiez Spotifast
Waiting for Spotifast|Czekam na Spotifast|En attente de Spotifast
Clear sky|Bezchmurnie|Ciel dégagé
Partly cloudy|Małe zachmurzenie|Éclaircies
Overcast|Pochmurno|Ciel couvert
Fog|Mgła|Brouillard
Drizzle|Mżawka|Bruine
Rain|Deszcz|Pluie
Snow|Śnieg|Neige
Rain showers|Przelotny deszcz|Averses
Thunderstorms|Burze|Orages
offline|brak połączenia|hors ligne
Checking|Sprawdzanie|Vérification
Focus started|Sesja rozpoczęta|Session démarrée
Time for a break|Czas na przerwę|Place à la pause
Timer stopped|Minutnik zatrzymany|Minuteur arrêté
Access unavailable|Brak dostępu|Accès refusé
New notification|Powiadomienie|Notification
Unavailable|Niedostępne|Indisponible
Core Temp not started|Nie uruchomiono Core Temp|Échec du lancement de Core Temp
Paused|Wstrzymano|En pause
In progress|W toku|En cours
Muted|Wyciszono|Son coupé
Volume|Głośność|Volume
Focus complete  ·  Take a break|Koniec sesji. Czas na przerwę|Session terminée. Faites une pause
Break complete|Koniec przerwy|Fin de la pause
Search apps|Szukaj aplikacji|Rechercher une application
Focus / pause|Rozpocznij lub wstrzymaj|Démarrer ou suspendre
End timer|Zatrzymaj minutnik|Arrêter le minuteur
Hide widgets|Ukryj widżety|Masquer les widgets
Reset clock position|Przywróć pozycję zegara|Replacer l’horloge
Previous track|Poprzedni utwór|Titre précédent
Play / Pause|Odtwórz lub wstrzymaj|Lecture ou pause
Next track|Następny utwór|Titre suivant
Weather|Pogoda|Météo
Wallpaper|Tapeta|Fond d’écran
Exit|Zamknij Yozakurę|Quitter Yozakura
Use Yozakura for Windows controls|Używaj menu Yozakury|Utiliser les menus Yozakura
Show or hide widgets|Pokaż lub ukryj widżety|Afficher ou masquer les widgets
Pause or resume wallpaper|Wstrzymaj lub wznów tapetę|Suspendre ou reprendre le fond d’écran
Toggle pinned icons|Przypnij lub odepnij ikony|Épingler ou détacher les icônes
Start or pause focus|Rozpocznij lub wstrzymaj sesję|Démarrer ou suspendre la session
Toggle GPU overlay|Pokaż lub ukryj monitor wydajności|Afficher ou masquer les performances
Sources|Źródła|Sources
Clock and widgets|Zegar i widżety|Horloge et widgets
App volume|Głośność aplikacji|Volume des applications
Widget|Widżet|Widget
Sound|Dźwięk|Son
Display|Ekran|Écran
System|System|Système
Timer|Minutnik|Minuteur
Readings|Odczyty|Mesures
Music|Muzyka|Musique
Window|Okno|Fenêtre
Focus timer|Minutnik skupienia|Minuteur de concentration
Show island|Pokazuj wyspę|Afficher l’îlot";
}

partial class Sakura {
enum Dye {Base,Card,Field,Divider,Main,Muted,Primary,Secondary,Selected,Profile,Switch,Hover,Scroll,Shade,StartBg,StartText,StartField,StartFooter,Panel,PanelText,PanelMuted,PanelField,PanelIcon,Accent,Soft,Paper,Rule,Slider,Knob,Seek,PlayerA,PlayerB,PanelHover,Active,ActiveHover,Clock,Date,Weather,Sun,Metrics,Shadow,Song,Artist,SongShadow,Position,Timeline,Play,Skip,MusicHover,Music,Night,WaveA,WaveB,WaveC,WaveD,WaveE,Echo,Island,Rim,Head,Detail,Tile,Symbol,IslandPlay,IslandSkip,IslandHover,Sound,Track,Level,Silence,Thumb,Hud,HudText,HudShadow,Tray,TrayHover,TrayText,TrayIcon,TrayHint,Preview,PreviewText}
static readonly Color[] originalColors={Rgb(0x191720),Rgb(0x211E2A),Rgb(0x2A2734),Rgb(0x383440),Rgb(0xF6F3FB),Rgb(0xB6B0C5),Rgb(0xF2B2CE),Rgb(0xC8B7EF),Rgb(0x403143),Rgb(0x453747),Rgb(0x534E5F),Rgb(0x4A3152),Rgb(0x74677F),Rgb(0x101022),Rgb(0x1D1628),Rgb(0xFFEFF7),Rgb(0x2F233E),Rgb(0x251B32),Rgb(0x1A1524),Rgb(0xFFEFF7),Rgb(0xBCB2C9),Rgb(0x2F233E),Rgb(0xFBB4D4),Rgb(0xFFC3D3),Rgb(0x2F233E),Rgb(0xFFEFF7),Rgb(0x3E354B),Rgb(0x3E354B),Rgb(0xFFEFF7),Rgb(0x4A3152),Rgb(0x383440),Rgb(0x251B32),Rgb(0x493D57),Rgb(0x46424D),Rgb(0x5A5562),Rgb(0xFFF5ED),Rgb(0xFFDAE6),Rgb(0xFFFFFF),Rgb(0xF3F6FF),Rgb(0xF3F6FF),Rgb(0x030917),Rgb(0xFFFFFF),Rgb(0xFFC3D3),Rgb(0x030715),Rgb(0xFFC3D3),Rgb(0x91A5C8),Rgb(0xFFF4F6),Rgb(0xF3F4FF),Rgb(0xFFC3D3),Rgb(0xFFC3D3),Rgb(0xC1AAF8),Rgb(0x869AC5),Rgb(0xC2AFFC),Rgb(0xFFDEE6),Rgb(0xFFC3D3),Rgb(0x94A2C8),Rgb(0xA8A7CD),Rgb(0x131217),Rgb(0xFFFFFF),Rgb(0xFFFFFF),Rgb(0xCCCCD4),Rgb(0x27272D),Rgb(0xDCDCDC),Rgb(0xFFFFFF),Rgb(0xD8D8E0),Rgb(0xFFFFFF),Rgb(0xB6B6C1),Rgb(0x414148),Rgb(0xE8E8ED),Rgb(0x808080),Rgb(0xFFFFFF),Rgb(0x1D1628),Rgb(0xFFD7E8),Rgb(0x0A0715),Rgb(0x1E172A),Rgb(0x513453),Rgb(0xF6F3FB),Rgb(0xC8B7EF),Rgb(0xB6B0C5),Rgb(0x1D1628),Rgb(0xFFEFF7)};
static readonly int[] groups={0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,2,2,2,2,2,2,2,2,2,2,2,2,2,2,3,3,3,3,3,3,3,3,4,4,4,4,4,4,4,4,4,4,4,4,4,4,5,5,5,5,5,5,5,5,5,5};
static readonly string[][] colorNames={
    "Background|Tło|Fond".Split('|'),
    "Sidebar & cards|Panel boczny i karty|Barre latérale et cartes".Split('|'),
    "Fields & buttons|Pola i przyciski|Champs et boutons".Split('|'),
    "Lines & tracks|Linie i suwaki|Lignes et pistes".Split('|'),
    "Main text|Tekst główny|Texte principal".Split('|'),
    "Secondary text|Tekst pomocniczy|Texte secondaire".Split('|'),
    "Primary accent|Akcent główny|Accent principal".Split('|'),
    "Second accent|Drugi akcent|Accent secondaire".Split('|'),
    "Selected page|Wybrana strona|Page active".Split('|'),
    "Active profile|Aktywny profil|Profil actif".Split('|'),
    "Inactive switch|Nieaktywny przełącznik|Interrupteur inactif".Split('|'),
    "App hover|Podświetlenie aplikacji|Survol des applis".Split('|'),
    "Scrollbar|Pasek przewijania|Défilement".Split('|'),
    "Preview shade|Cień podglądu|Ombre de l’aperçu".Split('|'),
    "Start background|Tło menu Start|Fond de Démarrer".Split('|'),
    "Start text|Tekst menu Start|Texte de Démarrer".Split('|'),
    "Search field|Pole wyszukiwania|Champ de recherche".Split('|'),
    "Start footer|Stopka menu Start|Bas de Démarrer".Split('|'),
    "Panel background|Tło panelu|Fond du panneau".Split('|'),
    "Main text|Tekst główny|Texte principal".Split('|'),
    "Secondary text|Tekst pomocniczy|Texte secondaire".Split('|'),
    "Tabs & tiles|Zakładki i kafelki|Onglets et tuiles".Split('|'),
    "Wireless icons|Ikony łączności|Icônes de connexion".Split('|'),
    "Panel accent|Akcent panelu|Accent du panneau".Split('|'),
    "Hover base|Baza podświetlenia|Base du survol".Split('|'),
    "Icons & labels|Ikony i etykiety|Icônes et libellés".Split('|'),
    "Separators|Separatory|Séparateurs".Split('|'),
    "Slider track|Tło suwaka|Piste du curseur".Split('|'),
    "Slider handle|Uchwyt suwaka|Poignée".Split('|'),
    "Playback track|Tło paska postępu|Piste de lecture".Split('|'),
    "Player gradient start|Początek gradientu|Début du dégradé".Split('|'),
    "Player gradient end|Koniec gradientu|Fin du dégradé".Split('|'),
    "Button hover|Po najechaniu|Survol du bouton".Split('|'),
    "Active button|Aktywny przycisk|Bouton actif".Split('|'),
    "Active hover|Aktywny po najechaniu|Survol actif".Split('|'),
    "Clock|Zegar|Horloge".Split('|'),
    "Date|Data|Date".Split('|'),
    "Weather|Pogoda|Météo".Split('|'),
    "Sun & world clock|Słońce i czas na świecie|Soleil et heure locale".Split('|'),
    "System readings|Parametry komputera|Mesures système".Split('|'),
    "Text shadow|Cień tekstu|Ombre du texte".Split('|'),
    "Song title|Tytuł utworu|Titre du morceau".Split('|'),
    "Artist & lyrics|Wykonawca i tekst|Artiste et paroles".Split('|'),
    "Title shadow|Cień tytułu|Ombre du titre".Split('|'),
    "Song progress|Postęp utworu|Progression".Split('|'),
    "Progress track|Tło postępu|Piste de progression".Split('|'),
    "Play & pause|Odtwarzanie i pauza|Lecture et pause".Split('|'),
    "Previous & next|Zmiana utworu|Piste précédente et suivante".Split('|'),
    "Control hover|Wyróżnienie przycisku|Survol des commandes".Split('|'),
    "Music accent|Akcent muzyki|Accent musical".Split('|'),
    "Night tint|Odcień nocny|Teinte nocturne".Split('|'),
    "Wave start|Początek fali|Début de l’onde".Split('|'),
    "Left crest|Lewa część|Crête gauche".Split('|'),
    "Wave center|Środek fali|Centre de l’onde".Split('|'),
    "Right crest|Prawa część|Crête droite".Split('|'),
    "Wave end|Koniec fali|Fin de l’onde".Split('|'),
    "Second wave|Druga fala|Seconde onde".Split('|'),
    "Island background|Tło wyspy|Fond de l’îlot".Split('|'),
    "Outline|Obrys|Contour".Split('|'),
    "Headline|Nagłówek|Titre".Split('|'),
    "Subtitle|Podtytuł|Sous-titre".Split('|'),
    "Icon background|Tło ikony|Fond de l’icône".Split('|'),
    "Icon|Ikona|Icône".Split('|'),
    "Play & pause|Odtwarzanie i pauza|Lecture et pause".Split('|'),
    "Previous & next|Zmiana utworu|Piste précédente et suivante".Split('|'),
    "Hover highlight|Podświetlenie|Survol".Split('|'),
    "Speaker|Głośnik|Haut-parleur".Split('|'),
    "Volume track|Tło głośności|Piste du volume".Split('|'),
    "Volume level|Poziom głośności|Niveau du volume".Split('|'),
    "Muted volume|Wyciszenie|Volume coupé".Split('|'),
    "Volume handle|Uchwyt głośności|Poignée du volume".Split('|'),
    "Monitor background|Tło monitora|Fond du moniteur".Split('|'),
    "Monitor text|Tekst monitora|Texte du moniteur".Split('|'),
    "Monitor shadow|Cień monitora|Ombre du moniteur".Split('|'),
    "Tray background|Tło menu w zasobniku|Fond du menu système".Split('|'),
    "Tray highlight|Wyróżnienie w menu|Survol du menu".Split('|'),
    "Tray text|Tekst w zasobniku|Texte du menu".Split('|'),
    "Tray icons|Ikony w zasobniku|Icônes du menu".Split('|'),
    "Shortcut labels|Etykiety skrótów|Libellés des raccourcis".Split('|'),
    "File preview|Podgląd pliku|Aperçu du fichier".Split('|'),
    "Preview text|Tekst podglądu|Texte de l’aperçu".Split('|'),
};
static Color?[] palette=new Color?[originalColors.Length];
static Color Pc(Dye id){return Resolve(id,palette);}
static Color Resolve(Dye id,Color?[] colors){
    Color? chosen=colors[(int)id];
    if(chosen.HasValue)return chosen.Value;
    switch(id){
        // Inherit the active Quick Settings palette until an island color is overridden.
        case Dye.Island:return Resolve(Dye.Panel,colors);
        case Dye.Rim:case Dye.IslandPlay:case Dye.Level:return Resolve(Dye.Accent,colors);
        case Dye.Head:case Dye.IslandHover:return Resolve(Dye.PanelText,colors);
        case Dye.Detail:case Dye.Silence:return Resolve(Dye.PanelMuted,colors);
        case Dye.Tile:return Resolve(Dye.PanelField,colors);
        case Dye.Symbol:case Dye.IslandSkip:case Dye.Sound:return Resolve(Dye.PanelIcon,colors);
        case Dye.Track:return Resolve(Dye.Slider,colors);
        case Dye.Thumb:return Resolve(Dye.Knob,colors);
        case Dye.StartBg:return colors[(int)Dye.Base]??originalColors[(int)id];
        case Dye.StartText:return colors[(int)Dye.Main]??originalColors[(int)id];
        case Dye.StartField:return colors[(int)Dye.Field]??originalColors[(int)id];
        case Dye.StartFooter:return colors[(int)Dye.Card]??originalColors[(int)id];
        case Dye.Panel:return colors[(int)Dye.Base]??originalColors[(int)id];
        case Dye.PanelText:return colors[(int)Dye.Main]??originalColors[(int)id];
        case Dye.PanelMuted:return colors[(int)Dye.Muted]??originalColors[(int)id];
        case Dye.PanelField:return colors[(int)Dye.Field]??originalColors[(int)id];
        case Dye.PanelIcon:return colors[(int)Dye.Secondary]??originalColors[(int)id];
        case Dye.Knob:return Resolve(Dye.Paper,colors);
        case Dye.Artist:return Resolve(Dye.Music,colors);
        case Dye.Position:return Resolve(Dye.Music,colors);
        case Dye.TrayText:return Resolve(Dye.Main,colors);
        case Dye.TrayIcon:return Resolve(Dye.Secondary,colors);
        case Dye.TrayHint:return Resolve(Dye.Muted,colors);
        case Dye.PreviewText:return Resolve(Dye.Paper,colors);
        case Dye.PlayerA:return Blend(Resolve(Dye.Panel,colors),Resolve(Dye.Accent,colors),.153f);
        case Dye.PanelHover:return Blend(Resolve(Dye.Soft,colors),Resolve(Dye.Accent,colors),.14f);
        case Dye.Active:case Dye.ActiveHover:return Blend(Resolve(Dye.Panel,colors),Resolve(Dye.Accent,colors),id==Dye.Active?.22f:.32f);
        case Dye.Music:return !dynamicInk?originalColors[(int)id]:nightActive?Blend(accent,Resolve(Dye.Night,colors),.32f):accent;
        case Dye.WaveC:return Blend(Resolve(Dye.WaveD,colors),Color.White,.45f);
        case Dye.WaveD:case Dye.MusicHover:return Blend(originalColors[(int)Dye.Music],Resolve(Dye.Music,colors),id==Dye.WaveD?.56f:.48f);
        case Dye.Echo:return Blend(Rgb(0x869DCC),Resolve(Dye.Music,colors),.28f);
    }
    return originalColors[(int)id];
}
static string Hex(Color c){return "#"+(c.ToArgb()&0xffffff).ToString("X6");}
static bool TryHex(string s,out Color color){
    color=Color.Empty;
    s=s.Trim();if(s.StartsWith("#"))s=s.Substring(1);
    int rgb;
    if(s.Length!=6||!s.All(Uri.IsHexDigit)||!int.TryParse(s,System.Globalization.NumberStyles.HexNumber,System.Globalization.CultureInfo.InvariantCulture,out rgb))return false;
    color=Rgb(rgb);return true;
}
static string PalettePath{get{return Path.Combine(dir,"colors.txt");}}
static Color?[] ParsePalette(IEnumerable<string> lines){
            var colors=new Color?[originalColors.Length];
            foreach(string row in lines){
                if(row.Trim()=="")continue;
                string[] cells=row.Split('=');
                Dye id;Color c;
                if(cells.Length!=2||!Enum.TryParse(cells[0],out id)||!Enum.IsDefined(typeof(Dye),id)||!TryHex(cells[1],out c))throw new FormatException();
                colors[(int)id]=c;
            }
    return colors;
}
static void ReadPalette(){
    foreach(string file in new[]{PalettePath,PalettePath+".bak"}){
        if(!File.Exists(file))continue;
        try{
            var colors=ParsePalette(File.ReadAllLines(file));
            palette=colors;
            if(file!=PalettePath)recoveredFiles.Add(PalettePath);
            return;
        }catch(Exception e){Log("Palette "+e.GetType().Name);}
    }
}
static string[] PaletteLines(Color?[] colors){
    var lines=new List<string>();
    for(int i=0;i<colors.Length;i++)if(colors[i].HasValue)lines.Add((Dye)i+"="+Hex(colors[i].Value));
    return lines.ToArray();
}
static void SavePalette(Color?[] colors){
    SaveLines(PalettePath,PaletteLines(colors));
    palette=(Color?[])colors.Clone();
}
static void ColorMenu(F.ToolStripDropDown menu){
    menu.BackColor=Pc(Dye.Tray);
    foreach(var item in menu.Items.OfType<F.ToolStripMenuItem>())if(item.HasDropDownItems)ColorMenu(item.DropDown);
    menu.Invalidate();
}
static void RefreshPalette(){
    FlushType();
    if(tray!=null&&tray.ContextMenuStrip!=null)ColorMenu(tray.ContextMenuStrip);
    if(hubForm!=null&&!hubForm.IsDisposed)hubForm.Recolor();
    if(deck!=null&&!deck.IsDisposed)deck.Recolor();
    if(settings!=null&&!settings.IsDisposed){settings.BackColor=dusk;settings.ForeColor=snow;settings.Invalidate();}
    if(hud!=null)hud.Recolor();
    if(island!=null)island.Recolor();
    lastTitle=lastArtist=null;stripOffset=-1;Draw();
}

static Color Hsv(double hue,double saturation,double value){
    double h=((hue%360)+360)%360/60.0, c=value*saturation, m=value-c;
    double x=c*(1-Math.Abs(h%2-1));
    int q=(int)h;
    double r=q==0||q==5?c:q==1||q==4?x:0;
    double g=q==1||q==2?c:q==0||q==3?x:0;
    double b=q==3||q==4?c:q==2||q==5?x:0;
    return Color.FromArgb((int)Math.Round((r+m)*255),(int)Math.Round((g+m)*255),(int)Math.Round((b+m)*255));
}
partial class PreferencesView {
    const int cx=714,cy=265,radius=103,rows=8;
    static readonly string[][] tabs={
        new[]{"Menus","Menu","Menus"},new[]{"Panel","Panel","Panneau"},
        new[]{"Desktop","Pulpit","Bureau"},new[]{"Music","Muzyka","Musique"},
        new[]{"Island","Wyspa","Îlot"},new[]{"HUD & tray","HUD i zasobnik","HUD et zone"}
    };
    Color?[] draft;
    int tab,firstColor,selected,drag;
    int[] visibleColors;
    double hue,sat,value;
    F.TextBox hexBox;
    Bitmap wheel;
    bool updating,invalid,failed,savedColors;
    public static Color Readable(Color text,Color bg){
        int l=(bg.R*299+bg.G*587+bg.B*114)/1000;
        int diff=(text.R*299+text.G*587+text.B*114)/1000-l;
        if(Math.Abs(diff)>=78)return text;
        return l>140?Color.Black:Color.White;
    }
    void SetPage(int index){
        if(index!=page)feedback.Page(new Rectangle(216,0,676,622));if(index==9)EnterPlaces();else if(city!=null){city.Visible=false;lookupId++;foundPlaces.Clear();placeHint="";}
        if(index==7&&hexBox==null)InitPicker();
        if(hexBox!=null){hexBox.Visible=index==7&&(modeColors==SimpleColors||modeColors==AdvancedColors);presetName.Visible=index==7&&modeColors==NameColors;}
        if(page==7&&index!=7){drag=0;Capture=false;}
        page=index;hoverId=-1;Invalidate();
    }
    void InitPicker(){
        draft=(Color?[])palette.Clone();
        hexBox=new F.TextBox{Left=641,Top=454,Width=110,BorderStyle=F.BorderStyle.None,
            Font=new Font("Consolas",18,GraphicsUnit.Pixel),CharacterCasing=F.CharacterCasing.Upper,
            AccessibleName="HEX",BackColor=field,ForeColor=snow,TextAlign=F.HorizontalAlignment.Center};
        Controls.Add(hexBox);
        hexBox.TextChanged+=(s,e)=>{
            if(updating)return;
            savedColors=false;Color c;invalid=!TryHex(hexBox.Text,out c);
            if(!invalid){ChangeColor(c);SyncHsv(c);failed=false;}
            Invalidate();
        };
        hexBox.KeyDown+=(s,e)=>{
            if(e.KeyCode==F.Keys.Enter){
                e.SuppressKeyPress=true;
                if(!invalid)SyncHex();hexBox.SelectAll();
            }
        };
        int width=radius*2+3;
        wheel=new Bitmap(width,width);
        for(int y=0;y<width;y++)for(int x=0;x<width;x++){
            int dx=x-radius-1,dy=y-radius-1;
            double distance=Math.Sqrt(dx*dx+dy*dy);
            if(distance>radius+0.5)continue;
            var col=Hsv(Math.Atan2(dy,dx)*180/Math.PI,Math.Min(1,distance/radius),1);
            wheel.SetPixel(x,y,Color.FromArgb((int)(255*Math.Min(1,radius+0.5-distance)),col));
        }
        Disposed+=(s,e)=>wheel.Dispose();
        presetName=new F.TextBox{Left=386,Top=322,Width=336,BorderStyle=F.BorderStyle.None,Font=new Font("Segoe UI",16,GraphicsUnit.Pixel),AccessibleName=T("Preset name"),BackColor=field,ForeColor=Readable(snow,field),MaxLength=22,Visible=false};
        Controls.Add(presetName);presetName.KeyDown+=(s,e)=>{if(e.KeyCode==F.Keys.Enter){e.SuppressKeyPress=true;StorePreset();}};
        LoadPresets();ColorMode(HomeColors);
    }
    void SyncHsv(Color c){
        double max=Math.Max(c.R,Math.Max(c.G,c.B)),min=Math.Min(c.R,Math.Min(c.G,c.B));
        value=max/255;sat=max==0?0:1-min/max;
        if(max!=min)hue=c.GetHue();
    }
    void SyncHex(){
        updating=true;
        hexBox.Text=Hex(Resolve((Dye)selected,draft));
        updating=false;invalid=failed=savedColors=false;
    }
    void SelectGroup(int group){
        if(group!=tab)feedback.Page(new Rectangle(242,130,620,403));
        tab=group;firstColor=0;
        visibleColors=Enumerable.Range(0,groups.Length).Where(i=>groups[i]==tab).ToArray();
        Pick(visibleColors[0]);
    }
    void Pick(int index){
        selected=index;SyncHsv(Resolve((Dye)index,draft));SyncHex();Invalidate();
    }
    void ScrollColors(int amount){
        firstColor=Math.Max(0,Math.Min(visibleColors.Length-rows,firstColor+amount));Invalidate();
    }
    protected override void OnMouseWheel(F.MouseEventArgs e){
        if(page==7&&modeColors==HomeColors)MovePresets(-Math.Sign(e.Delta));else if(page==7&&modeColors==AdvancedColors)ScrollColors(-Math.Sign(e.Delta)*2);else base.OnMouseWheel(e);
    }
    protected override void OnMouseDown(F.MouseEventArgs e){
        if(page==7&&(modeColors==SimpleColors||modeColors==AdvancedColors)&&e.Button==F.MouseButtons.Left){
            int dx=e.X-cx,dy=e.Y-cy;
            if(dx*dx+dy*dy<=(radius+4)*(radius+4))drag=1;
            else if(new Rectangle(595,384,238,32).Contains(e.Location))drag=2;
            if(drag!=0){Capture=true;DragColor(e.X,e.Y);return;}
        }
        base.OnMouseDown(e);
    }
    void DragColor(int x,int y){
        if(drag==1){
            double dx=x-cx,dy=y-cy;
            hue=Math.Atan2(dy,dx)*180/Math.PI;
            sat=Math.Min(1,Math.Sqrt(dx*dx+dy*dy)/radius);
            if(value==0)value=1;
        }else value=Math.Min(1,Math.Max(0,(x-604)/220.0));
        ChangeColor(Hsv(hue,sat,value));
        SyncHex();Invalidate();
    }
    void ApplyColors(){
        if(invalid){hexBox.Focus();hexBox.SelectAll();return;}
        try{SavePalette(draft);}catch(Exception e){failed=true;Log("Save colors "+e.GetType().Name);Invalidate();return;}
        RefreshPalette();presetName.BackColor=field;presetName.ForeColor=Readable(snow,field);Pick(selected);justStored=false;savedColors=true;
    }
    static void Marker(Graphics g,float x,float y,float r){
        using(var halo=new Pen(Color.FromArgb(190,0,0,0),4))
        using(var outline=new Pen(Color.White,2)){
            g.DrawEllipse(halo,x-r,y-r,2*r,2*r);g.DrawEllipse(outline,x-r,y-r,2*r,2*r);
        }
    }
    void Arrow(int x,string icon,Action a){
        bool on=Hot(x-18,490,36,36,a);
        if(on)Box(canvas,x-18,490,36,36,10,field);
        Mark(canvas,icon,x,508,17,Readable(on?snow:quiet,on?field:rail));
    }

    class Preset {
        public string Name;
        public Color?[] Values;
        public Preset(string name,Color?[] values){Name=name;Values=values;}
    }
    static string PresetFolder{get{return Path.Combine(dir,"Color presets");}}
    readonly List<Preset> presets=new List<Preset>();
    static readonly Dye[] basics={Dye.Primary,Dye.Base,Dye.Field,Dye.Main};
    static readonly string[] basicNames={"Accent","Background","Buttons and fields","Text"};
    const int HomeColors=0,SimpleColors=1,AdvancedColors=2,NameColors=3;
    int modeColors,presetOffset,returnMode,preferredPreset=-1;
    bool justStored;
    F.TextBox presetName;
    string nameError="";
    static void SetFamily(Color?[] target,Dye id,Color? color){
        Dye[] linked;
        switch(id){
            case Dye.Primary:linked=new[]{Dye.Primary,Dye.Accent,Dye.PanelIcon,Dye.Secondary,Dye.TrayIcon,Dye.HudText};break;
            case Dye.Base:linked=new[]{Dye.Base,Dye.StartBg,Dye.Panel,Dye.Tray,Dye.Preview,Dye.Hud,Dye.Island};break;
            case Dye.Field:linked=new[]{Dye.Field,Dye.Soft,Dye.StartField,Dye.PanelField,Dye.StartFooter,Dye.Card,Dye.PlayerB};break;
            case Dye.Main:linked=new[]{Dye.Main,Dye.StartText,Dye.PanelText,Dye.Paper,Dye.TrayText,Dye.PreviewText,Dye.Head};break;
            default:target[(int)id]=color;return;
        }
        foreach(var d in linked)target[(int)d]=color;
        if(id==Dye.Primary){
            target[(int)Dye.Selected]=color.HasValue?(Color?)Blend(Resolve(Dye.Base,target),color.Value,.22f):null;
            target[(int)Dye.Hover]=target[(int)Dye.Selected];
            target[(int)Dye.TrayHover]=target[(int)Dye.Selected];
        }
    }
    void ChangeColor(Color? color){
        preferredPreset=-1;
        if(modeColors==SimpleColors)SetFamily(draft,(Dye)selected,color);
        else draft[selected]=color;
        savedColors=false;
    }
    static Preset Theme(string title,int background,int surface,int highlight,int text,int second){
        var colors=new Color?[groups.Length];
        SetFamily(colors,Dye.Base,Rgb(background));SetFamily(colors,Dye.Field,Rgb(surface));
        SetFamily(colors,Dye.Primary,Rgb(highlight));SetFamily(colors,Dye.Main,Rgb(text));
        colors[(int)Dye.Secondary]=Rgb(second);
        colors[(int)Dye.PanelIcon]=Rgb(second);
        colors[(int)Dye.Muted]=colors[(int)Dye.PanelMuted]=Blend(Rgb(text),Rgb(surface),.29f);
        colors[(int)Dye.Card]=Blend(Rgb(background),Rgb(surface),.53f);
        colors[(int)Dye.Divider]=colors[(int)Dye.Slider]=Blend(Rgb(surface),Rgb(second),.19f);
        colors[(int)Dye.Music]=colors[(int)Dye.Date]=Rgb(highlight);
        colors[(int)Dye.WaveB]=colors[(int)Dye.Clock]=Rgb(second);
        return new Preset(title,colors);
    }
    static Preset NightPreset(string title,int background,int surface,int highlight,int text,int second){
        var preset=Theme(title,background,surface,highlight,text,second);
        var colors=preset.Values;
        Color bg=Rgb(background),tile=Rgb(surface),accentColor=Rgb(highlight),ink=Rgb(text),light=Rgb(second);
        Color mutedInk=Blend(ink,tile,.29f),track=Blend(tile,light,.19f);
        colors[(int)Dye.Profile]=Blend(bg,accentColor,.24f);
        colors[(int)Dye.Switch]=Blend(tile,ink,.24f);
        colors[(int)Dye.Scroll]=Blend(tile,light,.42f);
        colors[(int)Dye.Shade]=bg;
        colors[(int)Dye.Rule]=colors[(int)Dye.Seek]=colors[(int)Dye.Track]=track;
        colors[(int)Dye.Weather]=colors[(int)Dye.Metrics]=colors[(int)Dye.Sun]=ink;
        colors[(int)Dye.Song]=colors[(int)Dye.Play]=colors[(int)Dye.Skip]=ink;
        colors[(int)Dye.Timeline]=Blend(tile,light,.53f);
        colors[(int)Dye.MusicHover]=light;
        colors[(int)Dye.WaveA]=Blend(tile,light,.68f);
        colors[(int)Dye.WaveC]=Blend(accentColor,ink,.5f);
        colors[(int)Dye.WaveD]=accentColor;
        colors[(int)Dye.WaveE]=Blend(tile,accentColor,.65f);
        colors[(int)Dye.Echo]=Blend(tile,light,.58f);
        colors[(int)Dye.Detail]=colors[(int)Dye.Sound]=mutedInk;
        colors[(int)Dye.Tile]=tile;
        colors[(int)Dye.Symbol]=colors[(int)Dye.IslandSkip]=light;
        colors[(int)Dye.Level]=colors[(int)Dye.IslandPlay]=accentColor;
        colors[(int)Dye.IslandHover]=colors[(int)Dye.Thumb]=ink;
        return preset;
    }
    void LoadPresets(){
        presets.Add(new Preset("Yozakura",new Color?[groups.Length]));
        presets.Add(Theme("Rose",0x21151D,0x3E2533,0xFF9FB5,0xFFF3F4,0xFFD4C8));
        presets.Add(Theme("Iris",0x191322,0x322340,0xCE9AF4,0xFAF2FF,0xF5C4E4));
        presets.Add(NightPreset("Cherry",   0x200F16,0x46202D,0xFF809F,0xFFF2F6,0xFFBBC5));
        presets.Add(NightPreset("Wisteria", 0x21172C,0x402D57,0xE2B8FF,0xFFF5FF,0xFFA8D6));
        presets.Add(NightPreset("Camellia", 0x231418,0x442524,0xFF9385,0xFFF4EC,0xFFD696));
        presets.Add(NightPreset("Peach",    0x271A18,0x49302A,0xFFBC91,0xFFF6F0,0xFFB7CF));
        presets.Add(NightPreset("Amber",    0x1B150C,0x3D2B16,0xFFC660,0xFFF6DA,0xFF9D71));
        presets.Add(NightPreset("Mocha",    0x1D1615,0x392D2A,0xDFAF91,0xFFF2E5,0xEFD4B9));
        presets.Add(NightPreset("Champagne",0x211E1B,0x393532,0xF9DDA8,0xFFFAEE,0xE1C7C4));
        presets.Add(NightPreset("Matcha",   0x181D13,0x303C25,0xBDDE8A,0xF4FAE8,0xFFE0A2));
        presets.Add(NightPreset("Bamboo",   0x101D18,0x213B2C,0x8DE4AA,0xEEFFF5,0xDAEFA6));
        presets.Add(NightPreset("Jade",     0x0C1A1B,0x1A3536,0x6CE1CF,0xE9FFFA,0xCDBFFF));
        presets.Add(NightPreset("Moonstone",0x19191E,0x313139,0xD2CEE3,0xF8F7FF,0xECAED4));
        presets.Add(NightPreset("Noir",     0x090909,0x222222,0xEAEAEA,0xFAFAFA,0xBDBDBD));
        try{
            if(!Directory.Exists(PresetFolder))return;
            foreach(string file in Directory.GetFiles(PresetFolder,"*.yzpalette").OrderBy(File.GetCreationTimeUtc)){
                try{
                    string[] lines=File.ReadAllLines(file);
                    if(lines.Length==0||String.IsNullOrWhiteSpace(lines[0]))continue;
                    presets.Add(new Preset(lines[0],ParsePalette(lines.Skip(1))));
                }catch(Exception e){Log("Preset "+e.GetType().Name);}
            }
        }catch(Exception e){Log("Presets "+e.GetType().Name);}
        int current=SelectedPreset();
        if(current>=5)presetOffset=current-4;
    }
    int SelectedPreset(){
        if(preferredPreset>=0&&preferredPreset<presets.Count&&presets[preferredPreset].Values.SequenceEqual(draft))return preferredPreset;
        return presets.FindIndex(p=>p.Values.SequenceEqual(draft));}
    void ChoosePreset(int index){
        preferredPreset=index;draft=(Color?[])presets[index].Values.Clone();Pick((int)Dye.Primary);
    }
    void ColorMode(int mode){
        if(mode!=modeColors)feedback.Page(new Rectangle(220,70,665,482));modeColors=mode;hoverId=-1;drag=0;
        hexBox.Visible=page==7&&(mode==AdvancedColors||mode==SimpleColors);
        presetName.Visible=page==7&&mode==NameColors;
        if(mode==HomeColors){Pick((int)Dye.Primary);int chosen=SelectedPreset();if(chosen>=0&&(chosen<presetOffset||chosen>=presetOffset+5))presetOffset=Math.Max(0,chosen-4);}
        if(mode==AdvancedColors)SelectGroup(0);
        if(mode==NameColors){presetName.Focus();}
        Invalidate();
    }
    void SaveAs(){
        if(invalid){hexBox.Focus();hexBox.SelectAll();return;}
        returnMode=modeColors;nameError="";presetName.Clear();ColorMode(NameColors);
    }
    void StorePreset(){
        string name=presetName.Text.Trim();
        if(name.Length==0||name.Any(Char.IsControl))nameError="Enter a name";
        else if(presets.Any(p=>String.Equals(p.Name,name,StringComparison.OrdinalIgnoreCase)))nameError="Name already in use";
        else try{
            Directory.CreateDirectory(PresetFolder);
            string file=Path.Combine(PresetFolder,Guid.NewGuid().ToString("N")+".yzpalette");
            SaveLines(file,new[]{name}.Concat(PaletteLines(draft)).ToArray());
            presets.Add(new Preset(name,(Color?[])draft.Clone()));
            preferredPreset=presets.Count-1;presetOffset=Math.Max(0,presets.Count-5);ColorMode(HomeColors);savedColors=true;justStored=true;
        }catch(Exception e){Log("Preset "+e.GetType().Name);nameError="Save failed";}
        Invalidate();
    }
    void PreviewColors(Graphics g,int x,int y,int width){
        Color bg=Resolve(Dye.Panel,draft),card=Resolve(Dye.PanelField,draft);
        Color ink=Resolve(Dye.PanelText,draft),a=Resolve(Dye.Accent,draft);
        Box(g,x,y,width,130,9,bg);
        using(var frame=Badge.Outline(x,y,width,130,9))using(var edge=new Pen(slate))g.DrawPath(edge,frame);
        using(var disc=new SolidBrush(card))g.FillEllipse(disc,x+18,y+15,34,34);
        Mark(g,"\uE701",x+35,y+32,17,Resolve(Dye.PanelIcon,draft));
        Write(g,"Wi-Fi",x+63,y+11,width-112,42,14,ink,true);
        Chevron(g,x+width-30,y+32,Resolve(Dye.PanelMuted,draft));
        Hairline(g,x+18,y+64,width-36,Resolve(Dye.Rule,draft));
        SpeakerOutline(g,x+34,y+96,ink,false,true);
        int start=x+64,length=width-138;
        VolumeRail(g,start,y+96,length,start+length*.66f,9,Resolve(Dye.Slider,draft),a,Resolve(Dye.Knob,draft));
        HorizontalEnd(g,"66%",x+width-14,y+80,45,32,12,ink);
    }
    void BasicRows(Graphics g,int x,int y,int w){
        for(int i=0;i<basics.Length;i++){
            int id=(int)basics[i],top=y+i*53;
            bool active=modeColors==SimpleColors&&selected==id;
            bool over=Hot(x,top,w,51,()=>{ColorMode(SimpleColors);Pick(id);});
            Color bg=active?Pc(Dye.Selected):over?field:rail;
            if(active||over)Box(g,x,top,w,51,7,bg);
            using(var b=new SolidBrush(Resolve((Dye)id,draft)))
            using(var p=new Pen(Color.FromArgb(78,Readable(snow,bg)))){
                g.FillEllipse(b,x+14,top+14,23,23);g.DrawEllipse(p,x+14,top+14,23,23);
            }
            Write(g,T(basicNames[i]),x+51,top,w-84,51,14,Readable(active?petal:snow,bg),active);
            Mark(g,"\uE76C",x+w-19,top+26,12,Readable(active?petal:quiet,bg));
        }
    }
    void PresetList(Graphics g){
        int matched=SelectedPreset();
        Dye[] pigments={Dye.Panel,Dye.PanelField,Dye.Accent,Dye.Secondary,Dye.Main};
        for(int i=0;i<5&&i+presetOffset<presets.Count;i++){
            int index=i+presetOffset,top=128+i*68;
            var preset=presets[index];
            bool current=index==matched,over=Hot(244,top,293,62,()=>ChoosePreset(index));
            Color bg=current?Pc(Dye.Selected):over?field:dusk;
            if(current||over)Box(g,244,top,293,62,7,bg);
            int x=256;
            var state=g.Save();
            using(var shape=Badge.Outline(x,top+14,80,34,5)){
                g.SetClip(shape,CombineMode.Intersect);
                for(int j=0;j<pigments.Length;j++)Flat(g,x+j*16,top+14,16,34,Resolve(pigments[j],preset.Values));
            }
            g.Restore(state);
            using(var p=new Pen(Color.FromArgb(35,snow)))using(var path=Badge.Outline(x,top+14,80,34,5))g.DrawPath(p,path);
            Write(g,preset.Name,351,top+(index==0?7:17),145,28,14,Readable(current?petal:snow,bg),current);
            if(index==0)Write(g,T("Default"),351,top+31,145,22,12,Readable(quiet,bg));
            if(current)Mark(g,"\uE73E",513,top+31,15,Readable(petal,bg));
        }
        if(presets.Count>5){
            if(presetOffset>0)Arrow(468,"\uE70E",()=>MovePresets(-5));
            if(presetOffset+5<presets.Count)Arrow(513,"\uE70D",()=>MovePresets(5));
        }
        bool hover=Hot(240,488,207,40,SaveAs);
        if(hover)Box(g,240,488,207,40,6,field);
        Mark(g,"\uE710",258,508,13,Readable(petal,hover?field:dusk));
        Write(g,T("Save as preset"),276,488,168,40,13,Readable(petal,hover?field:dusk),true);
    }
    void MovePresets(int n){presetOffset=Math.Max(0,Math.Min(presets.Count-5,presetOffset+n));Invalidate();}
    void PresetHome(Graphics g){
        Write(g,T("Presets"),248,83,272,36,14,Readable(snow,dusk),true);
        Write(g,T("Customize"),574,83,278,36,14,Readable(snow,dusk),true);
        PresetList(g);
        Flat(g,554,95,1,433,Color.FromArgb(140,slate));
        Divide(541);
        PreviewColors(g,575,133,285);
        BasicRows(g,572,287,280);
        if(failed||savedColors)Write(g,T(failed?"Save failed":justStored?"Preset saved":"Applied"),251,557,318,38,14,Readable(petal,dusk),true);
        else Write(g,T("Select a preset, then apply."),251,557,325,38,14,Readable(quiet,dusk));
        ColorFooter();
    }
    void ColorFooter(){
        Pill(588,557,122,"Cancel",()=>{preferredPreset=-1;draft=(Color?[])palette.Clone();Pick(selected);ColorMode(HomeColors);presetOffset=Math.Max(0,SelectedPreset()-4);});
        Pill(720,557,140,"Apply",ApplyColors,true);
    }
    void NameView(Graphics g){
        
        PreviewColors(g,373,117,362);
        Write(g,T("Preset name"),373,268,362,34,16,Readable(snow,rail),true);
        Box(g,373,310,362,47,10,field);
        Hot(373,310,362,47,()=>presetName.Focus());
        if(!presetName.Visible)Write(g,presetName.Text,386,310,336,47,15,Readable(snow,field));
        Write(g,T(nameError),373,363,362,33,14,Readable(petal,rail));
        Pill(373,432,169,"Cancel",()=>ColorMode(returnMode));
        Pill(553,432,182,"Save",StorePreset,true);
    }
    void ColorPage(Graphics g){
        if(modeColors==NameColors){NameView(g);return;}
        if(modeColors==HomeColors){Pill(660,22,153,"Advanced",()=>ColorMode(AdvancedColors));PresetHome(g);return;}
        Pill(660,22,153,"Presets",()=>ColorMode(HomeColors));
        Color note=Readable(quiet,rail);
        if(modeColors==SimpleColors){
            Write(g,T("Customize"),249,80,293,38,16,Readable(snow,dusk),true);
            Write(g,T(basicNames[Array.IndexOf(basics,(Dye)selected)]),570,80,290,38,16,Readable(snow,dusk),true);
            PreviewColors(g,248,138,286);BasicRows(g,241,289,297);
        }else{
        int[] xs={248,338,426,526,620,702,860};
        Hairline(g,248,125,612,slate);
        for(int i=0;i<tabs.Length;i++){
            int j=i,x=xs[i]+3,w=xs[i+1]-x-3;
            bool hover=Hot(x,82,w,36,()=>SelectGroup(j));
            if(hover)Box(g,x,82,w,36,6,field);if(i==tab)Box(g,x+9,122,w-18,3,1,petal);
            Write(g,tabs[i][lang],x,82,w,36,13,Readable(i==tab?petal:snow,hover?field:dusk),i==tab,true);
        }
        Flat(g,553,145,1,379,Color.FromArgb(140,slate));
        for(int i=0;i<rows&&i+firstColor<visibleColors.Length;i++){
            int id=visibleColors[i+firstColor],y=146+i*42;
            bool hover=Hot(256,y,286,42,()=>Pick(id));
            if(id==selected||hover)Box(g,256,y+1,286,40,6,id==selected?Pc(Dye.Selected):field);
            var col=Resolve((Dye)id,draft);
            using(var swatch=new SolidBrush(col))
            using(var edge=new Pen(Color.FromArgb(55,snow))){
                g.FillEllipse(swatch,269,y+11,20,20);g.DrawEllipse(edge,269,y+11,20,20);
            }
            Write(g,colorNames[id][lang],301,y,id==selected?210:225,42,14,Readable(id==selected?petal:snow,id==selected?Pc(Dye.Selected):hover?field:rail),id==selected);
            if(id==selected)Mark(g,"\uE76C",523,y+21,12,Readable(petal,Pc(Dye.Selected)));
            else if(draft[id].HasValue)Box(g,523,y+18,6,6,3,petal);
        }
        RuleAt(g,265,485,532);
        Write(g,(firstColor+1)+" – "+Math.Min(visibleColors.Length,firstColor+rows)+"   /   "+visibleColors.Length,270,487,144,42,13,note);
        if(firstColor>0)Arrow(476,"\uE70E",()=>ScrollColors(-rows));
        if(firstColor+rows<visibleColors.Length)Arrow(518,"\uE70D",()=>ScrollColors(rows));
        }
        Box(g,568,138,292,395,15,rail);
        g.DrawImageUnscaled(wheel,cx-radius-1,cy-radius-1);
        Marker(g,cx+(float)(radius*sat*Math.Cos(hue*Math.PI/180)),cy+(float)(radius*sat*Math.Sin(hue*Math.PI/180)),6);
        using(var gradient=new LinearGradientBrush(new Point(604,0),new Point(824,0),Color.Black,Hsv(hue,sat,1)))
        using(var path=Badge.Outline(604,396,220,8,4))g.FillPath(gradient,path);
        Marker(g,604+(float)(220*value),400,7);
        Write(g,T("Brightness"),601,411,145,26,13,note);
        Write(g,Math.Round(value*100)+"%",768,411,71,26,13,note,false,true);
        bool edit=Hot(588,443,171,43,()=>{hexBox.Focus();hexBox.SelectAll();});
        Box(g,588,443,171,43,10,field);
        Color current=Resolve((Dye)selected,draft);
        Box(g,597,451,29,27,6,current);
        if(hexBox.BackColor!=field)hexBox.BackColor=field;
        Color input=Readable(snow,field);
        if(hexBox.ForeColor!=input)hexBox.ForeColor=input;
        if(edit||hexBox.Focused||invalid)Box(g,602,483,143,2,1,invalid?petal:lavender);
        if(!hexBox.Visible)PaintType(g,hexBox.Text,641,443,110,43,18,input,"Consolas",true,false);
        Pill(766,445,82,"Reset",()=>{ChangeColor(null);Pick(selected);});
        Write(g,T(savedColors?"Saved":failed?"Save failed":invalid?"Use #RRGGBB":draft[selected].HasValue?"Custom color":"Default color"),581,490,266,34,13,invalid||failed||savedColors?Readable(petal,rail):note,false,true);
        Pill(248,557,156,"Reset all",()=>{preferredPreset=0;Array.Clear(draft,0,draft.Length);Pick(selected);});
        Pill(411,557,162,"Save as preset",SaveAs);
        ColorFooter();
    }
}
}
