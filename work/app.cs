using System;
using System.IO;
using System.Collections.Generic;
using System.Net;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Drawing;
using Windows.Media.Control;
using F=System.Windows.Forms;
partial class Sakura {

static Bitmap art,cache,coverSmall,panelCover;
static Bitmap AlbumImage(Image img,int size){
var b=new Bitmap(size,size,System.Drawing.Imaging.PixelFormat.Format32bppPArgb);
using(var gfx=Graphics.FromImage(b))using(var attr=new System.Drawing.Imaging.ImageAttributes()){
attr.SetWrapMode(System.Drawing.Drawing2D.WrapMode.TileFlipXY);
gfx.InterpolationMode=System.Drawing.Drawing2D.InterpolationMode.HighQualityBicubic;
gfx.PixelOffsetMode=System.Drawing.Drawing2D.PixelOffsetMode.Half;
int side=Math.Min(img.Width,img.Height);
gfx.DrawImage(img,new Rectangle(0,0,size,size),(img.Width-side)/2,(img.Height-side)/2,side,side,GraphicsUnit.Pixel,attr);}
return b;}
static string lastTrack="",sunrise="",sunset="",gpu="GPU  —";
static Color pink=Color.FromArgb(255,195,211),accent=pink;
static DateTime trackStart;
static bool scrolling;
static async System.Threading.Tasks.Task LoadArt(GlobalSystemMediaTransportControlsSessionMediaProperties p){
string key=p.Title+"\n"+p.Artist;
if(key==lastTrack&&(art!=null||p.Thumbnail==null))return;
lastTrack=key;trackStart=DateTime.UtcNow;accent=pink;
if(panelCover!=null){panelCover.Dispose();panelCover=null;}if(art!=null){art.Dispose();art=null;}if(coverSmall!=null){coverSmall.Dispose();coverSmall=null;}
if(p.Thumbnail==null)return;
try{
using(var stream=await WaitOp(p.Thumbnail.OpenReadAsync())){
if(stream.Size==0||stream.Size>6000000)return;
using(var reader=new Windows.Storage.Streams.DataReader(stream.GetInputStreamAt(0))){
var bytes=new byte[await WaitOp(reader.LoadAsync((uint)stream.Size))];reader.ReadBytes(bytes);
using(var ms=new MemoryStream(bytes))using(var img=Image.FromStream(ms)){
art=AlbumImage(img,54);coverSmall=AlbumImage(img,40);panelCover=AlbumImage(img,112);double best=0;
for(int y=3;y<54;y+=5)for(int x=3;x<54;x+=5){
var c=art.GetPixel(x,y);double score=c.GetSaturation()*(1-Math.Abs(c.GetBrightness()-.56));
if(score>best&&score>.24){best=score;accent=Color.FromArgb(184+c.R*71/255,180+c.G*75/255,196+c.B*59/255);}}}}}}
catch(Exception e){Log("Artwork: "+e.Message);}}
[DllImport("nvml.dll",CallingConvention=CallingConvention.Cdecl)]static extern int nvmlInit_v2();
[DllImport("nvml.dll",CallingConvention=CallingConvention.Cdecl)]static extern int nvmlShutdown();
[DllImport("nvml.dll",CallingConvention=CallingConvention.Cdecl)]static extern int nvmlDeviceGetHandleByIndex_v2(uint i,out IntPtr dev);
[DllImport("nvml.dll",CallingConvention=CallingConvention.Cdecl)]static extern int nvmlDeviceGetUtilizationRates(IntPtr dev,out long rates);
[DllImport("nvml.dll",CallingConvention=CallingConvention.Cdecl)]static extern int nvmlDeviceGetTemperature(IntPtr dev,int sensor,out uint temp);
static IntPtr gpuHandle;
static bool gpuInit;
static DateTime nextGpu;
static void DropGpu(){
gpuHandle=IntPtr.Zero;
if(gpuInit)try{nvmlShutdown();}catch{}
gpuInit=false;}
static void Gpu(){
if(DateTime.UtcNow<nextGpu)return;
gpuLoad=gpuHeat="—";gpu="GPU  —";
try{
if(!gpuInit)gpuInit=nvmlInit_v2()==0;
long u;uint t;
if(gpuInit&&(gpuHandle!=IntPtr.Zero||nvmlDeviceGetHandleByIndex_v2(0,out gpuHandle)==0)){
if(nvmlDeviceGetUtilizationRates(gpuHandle,out u)==0)gpuLoad=(int)u+"%";
if(nvmlDeviceGetTemperature(gpuHandle,0,out t)==0)gpuHeat=t+"°C";
gpu="GPU "+gpuLoad+"   "+gpuHeat;
if(gpuLoad!="—"||gpuHeat!="—")return;}
}catch{}
DropGpu();nextGpu=DateTime.UtcNow.AddSeconds(5);}
[ComImport,Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface Devices{void Enumerate(int flow,int state,out Outputs list);void Default(int flow,int role,out Device device);}
[ComImport,Guid("D666063F-1587-4E43-81F1-B948E807363F"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface Device{void Activate(ref Guid id,int ctx,IntPtr p,[MarshalAs(UnmanagedType.IUnknown)]out object obj);void Properties(int mode,out PropertyBag bag);void Id([MarshalAs(UnmanagedType.LPWStr)]out string value);}
[ComImport,Guid("C02216F6-8C67-4B5B-9D00-D008E73E0064"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface Meter{void Peak(out float peak);}
static Meter meter;static DateTime meterRetry;

static string outputId;
static DateTime readVolume;
static void FreeCom(object o){if(o!=null&&Marshal.IsComObject(o))try{Marshal.ReleaseComObject(o);}catch{}}
static void ResetOutput(){
StopBands();FreeCom(audio);FreeCom(meter);audio=null;meter=null;
meterRetry=retryStream=readVolume=DateTime.MinValue;outputId=null;}
static void CheckOutput(bool force=false){
if(!force&&DateTime.UtcNow<deviceCheck)return;
deviceCheck=DateTime.UtcNow.AddSeconds(2);
Devices devices=null;Device dev=null;
try{
devices=(Devices)Activator.CreateInstance(System.Type.GetTypeFromCLSID(new Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")));
devices.Default(0,1,out dev);string id;dev.Id(out id);
if(outputId!=id){ResetOutput();outputId=id;}
if(audio==null){object o;Guid iid=typeof(Endpoint).GUID;dev.Activate(ref iid,23,IntPtr.Zero,out o);audio=(Endpoint)o;}
if(meter==null&&DateTime.UtcNow>=meterRetry){
try{object o;Guid iid=typeof(Meter).GUID;dev.Activate(ref iid,23,IntPtr.Zero,out o);meter=(Meter)o;}
catch{meterRetry=DateTime.UtcNow.AddSeconds(5);}}
}catch{ResetOutput();volume=-1;}
finally{FreeCom(dev);FreeCom(devices);}}
static void Sample(){
CheckOutput();float level=0;
try{if(meter!=null)meter.Peak(out level);}catch{FreeCom(meter);meter=null;}
Pulse(level,sampleTime);}
static Bitmap target;
static void ReleaseSurface(){if(target!=null){target.Dispose();target=null;}}
static void Present(){
if(frame==null||widget==IntPtr.Zero)return;
int w=Scale(360),h=Scale(350);
if(target==null||target.Width!=w||target.Height!=h){
ReleaseSurface();target=new Bitmap(w,h,System.Drawing.Imaging.PixelFormat.Format32bppRgb);}
using(var g=Graphics.FromImage(target)){
g.Clear(Color.FromArgb(14,32,63));
if(zoom==100)g.DrawImageUnscaled(frame,0,0);
else{g.InterpolationMode=System.Drawing.Drawing2D.InterpolationMode.HighQualityBicubic;g.PixelOffsetMode=System.Drawing.Drawing2D.PixelOffsetMode.Half;g.DrawImage(frame,new Rectangle(0,0,w,h),0,0,360,350,GraphicsUnit.Pixel);}}
InvalidateRect(widget,IntPtr.Zero,false);}
static Bitmap titleLine,artistLine;
static string lastTitle,lastArtist;
static Bitmap LineImage(string text,int px,bool bold,Color ink,int limit){
using(var font=new Font(bold?"Segoe UI Semibold":"Segoe UI",px,GraphicsUnit.Pixel))
using(var fmt=new StringFormat(StringFormat.GenericTypographic){FormatFlags=StringFormatFlags.NoWrap,Trimming=StringTrimming.EllipsisCharacter})
using(var brush=new SolidBrush(ink))
using(var shadow=new SolidBrush(Color.FromArgb(188,Pc(Dye.SongShadow)))){
int w;using(var g=Graphics.FromImage(large)){g.TextRenderingHint=System.Drawing.Text.TextRenderingHint.AntiAlias;w=Math.Max(4,Math.Min(limit,(int)Math.Ceiling(g.MeasureString(text,font,4096,fmt).Width)+4));}
using(var temp=new Bitmap(w*3,84,System.Drawing.Imaging.PixelFormat.Format32bppPArgb)){
using(var g=Graphics.FromImage(temp)){
g.ScaleTransform(3,3);g.TextRenderingHint=System.Drawing.Text.TextRenderingHint.AntiAlias;
g.DrawString(text,font,shadow,new RectangleF(1,1.3f,w-2,27),fmt);
g.DrawString(text,font,brush,new RectangleF(0,0,w-2,27),fmt);}
var output=new Bitmap(w,28,System.Drawing.Imaging.PixelFormat.Format32bppPArgb);
using(var gfx=Graphics.FromImage(output)){
gfx.InterpolationMode=System.Drawing.Drawing2D.InterpolationMode.HighQualityBicubic;gfx.PixelOffsetMode=System.Drawing.Drawing2D.PixelOffsetMode.Half;
gfx.DrawImage(temp,new Rectangle(0,0,w,28),0,0,w*3,84,GraphicsUnit.Pixel);}
return output;}}}
// Reuse a premultiplied strip. Only soften the edge where the title continues.
static Bitmap titleStrip;
static byte[] stripBytes;
static int stripOffset=-1;
static void FadeColumn(int x,int stride,int a){
for(int i=x*4;i<stripBytes.Length;i+=stride)
for(int c=0;c<4;c++)stripBytes[i+c]=(byte)((stripBytes[i+c]*a+127)/255);}
static void ScrolledTitle(Graphics g,int left,int width,int offset){
if(titleStrip==null||titleStrip.Width!=width){
if(titleStrip!=null)titleStrip.Dispose();
titleStrip=new Bitmap(width,28,System.Drawing.Imaging.PixelFormat.Format32bppPArgb);
stripBytes=new byte[width*28*4];stripOffset=-1;}
if(offset!=stripOffset){
int stride=width*4;
var src=titleLine.LockBits(new Rectangle(offset,0,width,28),System.Drawing.Imaging.ImageLockMode.ReadOnly,titleLine.PixelFormat);
try{for(int y=0;y<28;y++)Marshal.Copy(IntPtr.Add(src.Scan0,y*src.Stride),stripBytes,y*stride,stride);}
finally{titleLine.UnlockBits(src);}
int l=Math.Min(16,offset),r=Math.Min(16,titleLine.Width-width-offset);
for(int k=0;k<16;k++){
int fade=(int)(255*(.5+.5*Math.Cos(Math.PI*k/16)));
if(l>0)FadeColumn(k,stride,255-(fade*l)/16);
if(r>0)FadeColumn(width-1-k,stride,255-(fade*r)/16);}
var dst=titleStrip.LockBits(new Rectangle(0,0,width,28),System.Drawing.Imaging.ImageLockMode.WriteOnly,titleStrip.PixelFormat);
try{Marshal.Copy(stripBytes,0,dst.Scan0,stripBytes.Length);}finally{titleStrip.UnlockBits(dst);}
stripOffset=offset;}
g.DrawImageUnscaled(titleStrip,left,196);}
static void Song(Graphics g){
bool cover=art!=null&&artOn&&spot!=null;
int left=cover?113:50,width=cover?198:260;
if(cover){
var save=g.Save();g.SmoothingMode=System.Drawing.Drawing2D.SmoothingMode.AntiAlias;
using(var path=new System.Drawing.Drawing2D.GraphicsPath())using(var texture=new TextureBrush(art)){
for(int i=0;i<4;i++)path.AddArc(new[]{48,86,86,48}[i],new[]{197,197,235,235}[i],16,16,180+i*90,90);
texture.TranslateTransform(48,197);path.CloseFigure();g.FillPath(texture,path);}g.Restore(save);}
string title=string.IsNullOrEmpty(music)?(playerName==""?"Spotifast":playerName):music;
string sub=info!=""?T(info):Lyric()??artist??"";
string token=title+width+playing,token2=sub+width+Pc(Dye.Artist).ToArgb();
if(lastTitle!=token){stripOffset=-1;lastTitle=token;if(titleLine!=null)titleLine.Dispose();titleLine=LineImage(title,20,true,Pc(Dye.Song),playing?1800:width);}
if(lastArtist!=token2){lastArtist=token2;if(artistLine!=null)artistLine.Dispose();artistLine=LineImage(sub,17,true,Pc(Dye.Artist),width);}
var state=g.Save();g.SetClip(new Rectangle(left,196,width,56));
scrolling=titleLine.Width>width&&playing;float x=left;
if(scrolling){double sec=(DateTime.UtcNow-trackStart).TotalSeconds;double delta=titleLine.Width-width,travel=delta/28;
double phase=sec%(travel*2+3);x-=(float)Math.Max(0,Math.Min(delta,Math.Min((phase-1.5)*28,(2*travel+3-phase)*28)));}
else if(!cover)x+=Math.Max(0,(width-titleLine.Width)/2);
if(scrolling)ScrolledTitle(g,left,width,Math.Max(0,Math.Min(titleLine.Width-width,left-(int)Math.Round(x))));
else g.DrawImageUnscaled(titleLine,(int)Math.Round(x),196);
g.DrawImageUnscaled(artistLine,cover?left:left+(width-artistLine.Width)/2,225);
g.Restore(state);
using(var p=new Pen(Pc(Dye.Timeline),1))g.DrawLine(p,49,264,310,264);
using(var p=new Pen(Pc(Dye.Position),2))if(progress>0)g.DrawLine(p,49,264,49+(int)(261*progress),264);}
static double sampleTime=.03;
static readonly Color keyColor=Color.Transparent;
static readonly System.Diagnostics.Stopwatch clock=System.Diagnostics.Stopwatch.StartNew();
static double lastFrame,phase;
static float power,trail,transient,slow,playMix=-1,mean=.15f;
static float[] hover=new float[3],press=new float[3];
static bool moving,dirty=true;
static F.Timer anim;
static Bitmap buttons=new Bitmap(492,132);
static PointF[] frontWave=new PointF[97],backWave=new PointF[97];
static Color Blend(Color a,Color b,float t){
t=Math.Min(1,Math.Max(0,t));return Color.FromArgb((int)(a.R+(b.R-a.R)*t),(int)(a.G+(b.G-a.G)*t),(int)(a.B+(b.B-a.B)*t));}
static float Ease(float a,float b,double dt,double seconds){
float n=(float)(b+(a-b)*Math.Exp(-dt/seconds));
return Math.Abs(n-b)<.002f?b:n;}
static void Pulse(float level,double dt){
float v=(float)Math.Max(0,Math.Min(1,level-.002f));
mean=Ease(mean,Math.Max(.035f,v),dt,1.35);
float target=(float)Math.Tanh(1.05*v/Math.Max(.09,mean*1.35));
power=Ease(power,target,dt,target>power?.054:.25);
slow=Ease(slow,power,dt,.32);
transient=Ease(transient,Math.Max(0,target-slow),dt,target-slow>transient?.04:.19);
trail=Ease(trail,power,dt,.145);
phase=(phase+dt*(2.3+power*3.1+transient*2.7))%(Math.PI*200);}
static void Ribbon(Graphics g){
if(!viz||Math.Max(trail,power)<.006f)return;
float amp=Math.Min(14,15*power+8*transient);
for(int i=0;i<frontWave.Length;i++){
double x=(i-48)/48.0,env=1-x*x;env*=env;
double a=9.0*x-phase,b=16*x+phase*.67;
double y=env*amp*((.57+.32*bass)*Math.Sin(a)+(.13+.24*middle)*Math.Sin(b)+.19*treble*Math.Sin(28*x-phase*1.35));
double z=env*trail*10.6*(.72*Math.Sin(8*x+phase*.83+.85)+.28*Math.Cos(13*x-phase));
frontWave[i]=new PointF(180+i*2-96,330+(float)y);
backWave[i]=new PointF(180+i*2-96,330+(float)z);}
var state=g.Save();
g.SmoothingMode=System.Drawing.Drawing2D.SmoothingMode.AntiAlias;
g.PixelOffsetMode=System.Drawing.Drawing2D.PixelOffsetMode.HighQuality;
Color violet=Pc(Dye.WaveB),rose=Pc(Dye.WaveD);
using(var light=new System.Drawing.Drawing2D.LinearGradientBrush(new Point(83,0),new Point(277,0),violet,rose))
using(var echo=new Pen(Pc(Dye.Echo),1.25f)){
var stops=new System.Drawing.Drawing2D.ColorBlend(5);
stops.Positions=new float[]{0,.26f,.5f,.74f,1};
stops.Colors=new[]{Pc(Dye.WaveA),violet,Pc(Dye.WaveC),rose,Pc(Dye.WaveE)};
light.InterpolationColors=stops;
using(var ink=new Pen(light,2f)){
ink.StartCap=ink.EndCap=echo.StartCap=echo.EndCap=System.Drawing.Drawing2D.LineCap.Round;
ink.LineJoin=echo.LineJoin=System.Drawing.Drawing2D.LineJoin.Round;
g.DrawLines(echo,backWave);g.DrawLines(ink,frontWave);}}
g.Restore(state);}
static void Wake(){
if(anim==null||hideWidget||hidden)return;
if(!anim.Enabled){lastFrame=clock.Elapsed.TotalSeconds-.02;anim.Start();}
dirty=moving=true;}
static void Animate(){
if(frame==null||hidden||hideWidget){anim.Stop();return;}
double now=clock.Elapsed.TotalSeconds,dt=Math.Min(.09,Math.Max(.001,now-lastFrame));lastFrame=now;
moving=false;
for(int i=0;i<3;i++){
float h=hot==i-1?1:0,p=down==i-1?1:0;
hover[i]=Ease(hover[i],h,dt,h==1?.064:.093);press[i]=Ease(press[i],p,dt,p==1?.032:.08);
moving|=hover[i]!=h||press[i]!=p;}
float goal=playing?1:0;
playMix=Ease(playMix,goal,dt,.058);moving|=playMix!=goal;
bool waveform=playing&&viz;
sampleTime=dt;if(waveform){Sample();Bands(dt);}else Pulse(0,dt);
bool song=(scrolling||lyrics.Count>0)&&playing;
using(var g=Graphics.FromImage(frame)){
if(song){g.TextRenderingHint=System.Drawing.Text.TextRenderingHint.AntiAliasGridFit;g.TextContrast=3;
g.CompositingMode=System.Drawing.Drawing2D.CompositingMode.SourceCopy;g.DrawImageUnscaled(cache,0,0);g.CompositingMode=System.Drawing.Drawing2D.CompositingMode.SourceOver;Song(g);}
else using(var blank=new SolidBrush(keyColor)){g.CompositingMode=System.Drawing.Drawing2D.CompositingMode.SourceCopy;g.FillRectangle(blank,78,316,204,33);g.CompositingMode=System.Drawing.Drawing2D.CompositingMode.SourceOver;}
if(playing&&lengthSec>0){progress=Fraction;using(var pen=new Pen(Pc(Dye.Position),2))g.DrawLine(pen,49,264,49+(int)(261*progress),264);}if(moving||dirty){RenderButtons();PasteButtons(g);dirty=moving;}
else if(song)PasteButtons(g);Ribbon(g);}
Present();
if(!waveform&&!song&&!moving&&trail==0&&power==0)anim.Stop();}
[DllImport("user32.dll")]static extern bool RegisterHotKey(IntPtr h,int id,uint mods,uint key);
[DllImport("user32.dll")]static extern bool UnregisterHotKey(IntPtr h,int id);
[DllImport("user32.dll")]static extern bool IsWindowVisible(IntPtr h);
[DllImport("user32.dll")]static extern int GetWindowRgn(IntPtr h,IntPtr r);
[DllImport("user32.dll")]static extern int SetWindowRgn(IntPtr h,IntPtr r,bool repaint);
[DllImport("gdi32.dll")]static extern IntPtr CreateRoundRectRgn(int x,int y,int r,int b,int w,int h);
[DllImport("gdi32.dll")]static extern bool DeleteObject(IntPtr ob);
[DllImport("user32.dll")]static extern int SetWindowCompositionAttribute(IntPtr h,ref Wca attr);
[DllImport("dwmapi.dll")]static extern int DwmSetWindowAttribute(IntPtr h,int attr,ref int value,int sz);
[DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern int GetClassName(IntPtr h,System.Text.StringBuilder s,int size);
[DllImport("user32.dll")]static extern int GetWindowThreadProcessId(IntPtr h,out int pid);
[StructLayout(LayoutKind.Sequential)]struct Wca{public int attr;public IntPtr data;public int size;}
[DllImport("user32.dll")]static extern int GetWindowLong(IntPtr h,int id);
static bool ownLayer;
static IntPtr task,icons,dim;
static int shellWidth, shellHeight;
static bool iconsOurs,iconPinned,shellChanged,nightActive;
static DateTime reveal=DateTime.Now.AddSeconds(12);
static int ApplyGlass(IntPtr h,bool on){
var p=Marshal.AllocHGlobal(16);
try{Marshal.Copy(new int[]{on?4:0,on?2:0,on?unchecked((int)0x94312425):0,0},0,p,4);
var a=new Wca{attr=19,data=p,size=16};return SetWindowCompositionAttribute(h,ref a);}
finally{Marshal.FreeHGlobal(p);}}
static void RestoreTask(){barStep=-1;
if(shellChanged&&IsWindow(task)){SetWindowRgn(task,IntPtr.Zero,true);ApplyGlass(task,false);if(ownLayer)SetWindowLong(task,-20,GetWindowLong(task,-20)&~0x80000);ownLayer=false;}
shellChanged=false;task=IntPtr.Zero;}
static void StyleTask(){
if(!floating){RestoreTask();return;}
var h=FindWindowEx(IntPtr.Zero,IntPtr.Zero,"Shell_TrayWnd",null);RectI r;
if(h==IntPtr.Zero||!GetWindowRect(h,out r))return;
int w=r.r-r.l,b=r.b-r.t;
if(w<800||b<36||b>120)return;
if(task==h&&shellWidth==w&&shellHeight==b)return;
RestoreTask();task=h;shellWidth=w;shellHeight=b;
var region=CreateRoundRectRgn(7,3,w-6,b-3,24,24);
if(region==IntPtr.Zero)return;
if(SetWindowRgn(h,region,true)==0){DeleteObject(region);Log("Taskbar region unavailable");return;}
shellChanged=true;int style=GetWindowLong(h,-20);if((style&0x80000)==0){SetWindowLong(h,-20,style|0x80000);ownLayer=true;SetLayeredWindowAttributes(h,0,222,2);}ApplyGlass(h,false);}
static void Icons(bool show){
if(icons==IntPtr.Zero||!IsWindow(icons))return;
if(show&&iconsOurs){ShowWindow(icons,4);iconsOurs=false;}
if(!show&&!iconsOurs&&IsWindowVisible(icons)){ShowWindow(icons,0);iconsOurs=true;}}
static void Night(){
DateTime local=weatherPlace==null?DateTime.Now:weatherPlace.Now;int m=local.Hour*60+local.Minute;
TimeSpan rise,set;
bool dark=TimeSpan.TryParse(sunrise,out rise)&&TimeSpan.TryParse(sunset,out set)?m<rise.TotalMinutes||m>=set.TotalMinutes:m<7*60||m>=20*60;
dark=player!=null&&(profile==2||(profile==0&&dark&&night));
if(dark!=nightActive){SetLayeredWindowAttributes(dim,0,(byte)(dark?43:0),2);nightActive=dark;}}
static void Extras(){
Point p=F.Cursor.Position;
if(p.X<88||p.X>F.Screen.PrimaryScreen.Bounds.Width-90||p.Y>F.Screen.PrimaryScreen.WorkingArea.Height-22||F.Control.MouseButtons!=F.MouseButtons.None)reveal=DateTime.Now.AddSeconds(5);
Icons(!autoIcons||iconPinned||DateTime.Now<reveal);
Night();StyleTask();
}
static void StylePopup(){
var h=GetForegroundWindow();if(h==IntPtr.Zero||h==root||h==lastPopup)return;lastPopup=h;
int pid;GetWindowThreadProcessId(h,out pid);
var sb=new System.Text.StringBuilder(128);GetClassName(h,sb,128);
string cls=sb.ToString();
if(cls!="Windows.UI.Core.CoreWindow"&&cls!="XamlExplorerHostIslandWindow"&&cls!="#32768"&&cls!="Microsoft.UI.Content.PopupWindowSiteBridge")return;
try{using(var proc=System.Diagnostics.Process.GetProcessById(pid)){
if(proc.ProcessName=="StartMenuExperienceHost"){RedirectNative(h);}
else if(proc.ProcessName=="explorer"&&(cls=="#32768"||cls.Contains("Popup"))){int c=2;DwmSetWindowAttribute(h,33,ref c,4);}}}catch{}}
static IntPtr lastPopup;
static int Scale(int n){return (int)Math.Round(n*zoom/100.0);}
static int Local(int n){return (int)Math.Round(n*100.0/zoom);}
static bool setup;
static string InstallSetting(string key){
    try{
        using(var sub=Microsoft.Win32.Registry.CurrentUser.OpenSubKey(@"Software\Yozakura\Setup")){
            if(sub!=null&&String.Equals((string)sub.GetValue("Path"),F.Application.ExecutablePath,StringComparison.OrdinalIgnoreCase))
                return Convert.ToString(sub.GetValue(key,""));
        }
    }catch{}
    return "";
}
static readonly bool installed=InstallSetting("Path")!="";
static string dir=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),installed?"YozakuraInstalled":"YozakuraPublic")+Path.DirectorySeparatorChar;
static string config=Path.Combine(dir,"preferences.txt");
static int zoom=100,opacity=100;
static bool artOn=true,dynamicInk=true,viz=true,autoIcons=false,floating=false,night=true,gaming=true;
static void SettingsIO(bool write){
try{
if(write){SaveLines(config,new[]{zoom.ToString(),opacity.ToString(),artOn.ToString(),dynamicInk.ToString(),viz.ToString(),autoIcons.ToString(),floating.ToString(),night.ToString(),gaming.ToString()});}
else if(File.Exists(config)||File.Exists(config+".bak")){
var a=ReadSettings(config,"iibbbbbbb");zoom=Math.Max(75,Math.Min(135,int.Parse(a[0])));opacity=Math.Max(55,Math.Min(100,int.Parse(a[1])));
artOn=bool.Parse(a[2]);dynamicInk=bool.Parse(a[3]);viz=bool.Parse(a[4]);autoIcons=bool.Parse(a[5]);floating=bool.Parse(a[6]);night=bool.Parse(a[7]);gaming=bool.Parse(a[8]);}
}catch{Log("Settings unavailable");}}
static void Apply(){
Position(X,Y);SetLayeredWindowAttributes(widget,0x3f200e,(byte)(255*opacity/100),3);
Extras();Draw();SettingsIO(true);}
class Colors:F.ProfessionalColorTable{
static Color baseColor{get{return Pc(Dye.Tray);}}
static Color glow{get{return Pc(Dye.TrayHover);}}
public override Color ToolStripDropDownBackground{get{return baseColor;}}
public override Color ImageMarginGradientBegin{get{return baseColor;}}
public override Color ImageMarginGradientMiddle{get{return baseColor;}}
public override Color ImageMarginGradientEnd{get{return baseColor;}}
public override Color MenuItemSelected{get{return glow;}}
public override Color MenuItemSelectedGradientBegin{get{return glow;}}
public override Color MenuItemSelectedGradientEnd{get{return glow;}}
public override Color MenuBorder{get{return glow;}}
public override Color MenuItemBorder{get{return glow;}}
public override Color CheckBackground{get{return glow;}}
public override Color CheckSelectedBackground{get{return glow;}}
public override Color SeparatorDark{get{return glow;}}
public override Color SeparatorLight{get{return baseColor;}}
}
static F.Form settings;
static F.ToolStripMenuItem showWidgets,pauseItem;
static string shortcuts="";
static void Shortcut(int id){
if(id>=20&&id<=25){DeckAction(id);return;}switch(id){
case 1:ControlTrack(-1);break;case 2:ControlTrack(0);break;case 3:ControlTrack(1);break;
case 4:showWidgets.Checked=!showWidgets.Checked;break;
case 5:if(player==null)break;pauseItem.Checked=!pauseItem.Checked;break;
case 6:iconPinned=!iconPinned;reveal=DateTime.MinValue;Extras();break;
case 7:OpenSettings();break;
case 8:OpenHub(true);break;case 9:OpenHub(false);break;case 10:manualHud=!manualHud;Metrics(true);break;
case 11:if(session==0)Session(1);else PauseTimer();break;case 12:Session(0);break;}}
static void Bind(){
var keys=new[]{F.Keys.Left,F.Keys.Space,F.Keys.Right,F.Keys.W,F.Keys.P,F.Keys.I,F.Keys.Y};
for(int i=0;i<keys.Length;i++)if(!RegisterHotKey(widget,i+1,0x4003,(uint)keys[i]))shortcuts+=" "+keys[i];
ExtraKeys();DeckKeys();
if(!RegisterHotKey(widget,9,0x4003,36))shortcuts+=" Home";
if(!RegisterHotKey(widget,10,0x4003,71))shortcuts+=" G";
if(!RegisterHotKey(widget,11,0x4003,70))shortcuts+=" F";
Log("AltSpace "+altOK);
Log("Unavailable shortcuts:"+shortcuts);}
static void OpenSettings(){
if(settings!=null&&!settings.IsDisposed){Bring(settings);return;}
settings=new PreferencesView();Bring(settings);}
static bool relaunch;
static void Cleanup(){CloseMovie();if(lang!=0&&tray!=null)ShellLabels(0);ResetBar();Routes.Stop();ReleaseSurface();
StopBands();Icons(true);RestoreTask();
if(island!=null)island.Dispose();if(hud!=null)hud.Dispose();
for(int id=1;id<=28;id++)UnregisterHotKey(widget,id);
DropGpu();ResetOutput();FlushType();}

[DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern IntPtr FindWindowEx(IntPtr p,IntPtr a,string c,string n);
[DllImport("user32.dll")]static extern bool SetWindowPos(IntPtr h,IntPtr after,int x,int y,int w,int height,int flags);
[DllImport("user32.dll")]static extern int SetWindowLong(IntPtr h,int index,int val);[DllImport("user32.dll")]static extern bool SetLayeredWindowAttributes(IntPtr h,uint c,byte a,int flags);
[DllImport("user32.dll")]static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll")]static extern bool IsZoomed(IntPtr h);
[DllImport("user32.dll")]static extern bool GetWindowRect(IntPtr h,out RectI r);
[DllImport("user32.dll")]static extern bool IsWindow(IntPtr h);
[DllImport("user32.dll")]static extern bool SetProcessDPIAware();
[DllImport("kernel32.dll")]static extern bool GetSystemTimes(out long idle,out long kernel,out long user);
[DllImport("kernel32.dll")]static extern bool GlobalMemoryStatusEx([In,Out] long[] data);
struct RectI{public int l,t,r,b;}

static readonly object logLock=new object();
static void Log(string s){try{lock(logLock)File.AppendAllText(dir+"status.txt",DateTime.Now+" "+s+Environment.NewLine);}catch{}}
static void SaveLines(string path,string[] lines){AtomicSave(path,string.Join(Environment.NewLine,lines)+(lines.Length==0?"":Environment.NewLine));}
static readonly System.Collections.Generic.HashSet<string> recoveredFiles=new System.Collections.Generic.HashSet<string>();
static void AtomicSave(string path,string value){
if(File.Exists(path)&&File.ReadAllText(path)==value)return;
string tmp=path+"."+Guid.NewGuid().ToString("N")+".tmp";
try{
using(var file=new FileStream(tmp,FileMode.CreateNew,FileAccess.Write,FileShare.None)){
byte[] data=System.Text.Encoding.UTF8.GetBytes(value);file.Write(data,0,data.Length);file.Flush(true);}
if(File.Exists(path))File.Replace(tmp,path,recoveredFiles.Contains(path)?null:path+".bak");else File.Move(tmp,path);
recoveredFiles.Remove(path);
}finally{if(File.Exists(tmp))File.Delete(tmp);}}
static string[] ReadSettings(string path,string format){
foreach(var file in new[]{path,path+".bak"}){
try{if(!File.Exists(file))continue;
var lines=File.ReadAllLines(file);
if(lines.Length!=format.Length&&!(format=="bbbbbib"&&lines.Length==6))continue;
bool valid=true;int number;bool flag;
for(int j=0;j<lines.Length;j++)valid&=format[j]=='i'?int.TryParse(lines[j],out number):bool.TryParse(lines[j],out flag);
if(valid){if(file!=path)recoveredFiles.Add(path);return lines;}}catch(IOException){}}
throw new InvalidDataException("Invalid preferences");}
[DllImport("user32.dll")]static extern IntPtr GetWindow(IntPtr h,int cmd);
static IntPtr root,video,widget;
static string time,date,weather,music;
static F.NotifyIcon tray;
static bool paused,hidden,loading;
static int ticks;
static long idle,total;
static string forecast="";
static DateTime next;
static GlobalSystemMediaTransportControlsSessionManager sessions;
[ComImport,Guid("a714590a-58af-430a-85bf-44f5ec838d85"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface Player{void Play();void Pause();void Stop();void Step();void SetPosition(ref Guid g,ref PV v);void GetPosition(ref Guid g,out PV v);void Duration(ref Guid g,out PV v);void A();void B();void C();void State(out int n);void D();void E();void G();void H();void I();void J();void K();void L();void M();void N();void Mute(int b);void VideoSize(out Size size,IntPtr ratio);void N1();void N2();void N3();void N4();void N5();void N6();void N7();void N8();void N9();void N10();void N11();void N12();void Shutdown();}
[StructLayout(LayoutKind.Sequential)]struct PV{public long type,value,pad;}
[DllImport("mfplay.dll",CharSet=CharSet.Unicode,ExactSpelling=true)]static extern int MFPCreateMediaPlayer(string path,int play,int opts,IntPtr cb,IntPtr wnd,out Player player);
[DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern IntPtr CreateWindowEx(int ex,string c,string name,int flags,int x,int y,int w,int h,IntPtr parent,IntPtr menu,IntPtr mod,IntPtr data);
[DllImport("user32.dll")]static extern IntPtr SendMessageTimeout(IntPtr h,int msg,IntPtr w,IntPtr l,int flags,int ms,out IntPtr res);





static Player player;static bool hideWidget;
static void Text(Graphics g,string s,int x,int y,int px,string color,string name){
using(var font=new Font(name,px,FontStyle.Regular,GraphicsUnit.Pixel))
using(var brush=new SolidBrush(ColorTranslator.FromHtml("#"+color)))g.DrawString(s,font,brush,x,y);}
static GlobalSystemMediaTransportControlsSession spot;
static bool playing;
static string artist="",info="";
static int cpuPct,ramPct;
static PanelWindow panel;
[DllImport("user32.dll")]static extern bool InvalidateRect(IntPtr h,IntPtr r,bool erase);
[DllImport("user32.dll")]static extern bool ValidateRect(IntPtr h,IntPtr r);
[DllImport("user32.dll")]static extern bool ShowWindow(IntPtr h,int cmd);
static Bitmap frame,large;
[DllImport("user32.dll")]static extern IntPtr SetCapture(IntPtr h);
[DllImport("user32.dll")]static extern bool ReleaseCapture();
static bool dragging;
static Point offset;
static string positionFile=Path.Combine(dir,"position.txt");
static void Position(int x,int y){
var b=F.Screen.PrimaryScreen.WorkingArea;
X=Math.Max(0,Math.Min(b.Width-Scale(360),x));Y=Math.Max(0,Math.Min(b.Height-Scale(350),y));
if(widget!=IntPtr.Zero)SetWindowPos(widget,IntPtr.Zero,X,Y,Scale(360),Scale(350),20);
if(touch!=null)SetWindowPos(touch.Handle,IntPtr.Zero,X+Scale(43),Y+Scale(255),Scale(274),Scale(64),20);}
static void DefaultPosition(){Position((int)(F.Screen.PrimaryScreen.Bounds.Width*.505)-Scale(180),40);}
static void SavePosition(){try{AtomicSave(positionFile,X+","+Y);}catch(Exception e){Log("Position "+e.GetType().Name);}}

static int hot=2,down=2;
[StructLayout(LayoutKind.Sequential)]struct Track{public int size,flags;public IntPtr window;public int delay;}
[DllImport("user32.dll")]static extern bool TrackMouseEvent(ref Track track);
static int Hit(int x,int y){
int dx=Math.Max(0,Math.Abs(x-180)-70);
if(dx*dx+(y-295)*(y-295) >576)return 2;
return x<152?-1:x>208?1:0;}
static void RoundBar(Graphics g,Brush brush,float x,float height,float width){
using(var p=new System.Drawing.Drawing2D.GraphicsPath()){
p.AddArc(x-width/2,-height/2,width,width,180,180);
p.AddArc(x-width/2,height/2-width,width,width,0,180);
p.CloseFigure();g.FillPath(brush,p);}}
static void PlayShape(Graphics g,Brush brush,float shift,float scale){
var st=g.Save();g.TranslateTransform(shift,0);g.ScaleTransform(scale,scale);
using(var p=new System.Drawing.Drawing2D.GraphicsPath()){
p.AddBezier(-7,-8,-7,-10,-5.7f,-10.65f,-4,-9.6f);
p.AddLine(-4,-9.6f,9,-1.7f);p.AddBezier(9,-1.7f,10.6f,-.7f,10.6f,.7f,9,1.7f);
p.AddLine(9,1.7f,-4,9.6f);p.AddBezier(-4,9.6f,-5.7f,10.65f,-7,10,-7,8);
p.CloseFigure();g.FillPath(brush,p);}g.Restore(st);}
static void RenderButtons(){
if(playMix<0)playMix=playing?1:0;
using(var g=Graphics.FromImage(buttons)){
g.Clear(keyColor);g.SmoothingMode=System.Drawing.Drawing2D.SmoothingMode.AntiAlias;
g.ScaleTransform(3,3);
for(int i=0;i<3;i++){
var saved=g.Save();int d=i-1;
float t=hover[i],p=press[i],scale=1+.115f*t-.16f*p;
g.TranslateTransform(82+56*d,22-1.6f*t+1.4f*p);
g.ScaleTransform(scale,scale);
Color baseInk=d==0?Pc(Dye.Play):Pc(Dye.Skip);
Color ink=Blend(baseInk,Pc(Dye.MusicHover),t);
using(var fill=new SolidBrush(ink)){
if(d==0){
float morph=playMix*playMix*(3-2*playMix);
float a=1-morph;
using(var edge=new Pen(ink,4.6f)){
edge.LineJoin=System.Drawing.Drawing2D.LineJoin.Round;
for(int part=0;part<2;part++){
float l=part==0?-5.25f:-.65f*a+4.3f*morph;
float r=part==0?-.65f*a-4.3f*morph:8.25f*a+5.25f*morph;
float left=(part==0?8.05f:5.34f)*a+7.7f*morph;
float right=(part==0?5.34f:.03f)*a+7.7f*morph;
var corners=new[]{new PointF(l,-left),new PointF(r,-right),new PointF(r,right),new PointF(l,left)};
g.FillPolygon(fill,corners);g.DrawPolygon(edge,corners);}}}
else{g.ScaleTransform(d,1);PlayShape(g,fill,-3.6f,.76f);RoundBar(g,fill,6.6f,15.5f,3.2f);}}
g.Restore(saved);}}}
static void PasteButtons(Graphics g){
var st=g.Save();g.InterpolationMode=System.Drawing.Drawing2D.InterpolationMode.HighQualityBicubic;
g.PixelOffsetMode=System.Drawing.Drawing2D.PixelOffsetMode.Half;
g.CompositingMode=System.Drawing.Drawing2D.CompositingMode.SourceCopy;g.DrawImage(buttons,new Rectangle(98,273,164,44),0,0,492,132,GraphicsUnit.Pixel);
g.Restore(st);}
static PanelWindow touch;
class PanelWindow:F.NativeWindow{
readonly bool controlsOnly;

public PanelWindow(bool buttons=false){controlsOnly=buttons;
CreateHandle(new F.CreateParams{Caption=buttons?"Spotifast controls":"Yozakura • Spotifast",Parent=root,X=Sakura.X+(buttons?43:0),Y=Sakura.Y+(buttons?255:0),Width=buttons?274:360,Height=buttons?64:350,Style=0x50000000,ExStyle=0x08080000});
}
protected override void WndProc(ref F.Message m){
if(m.Msg==15){if(controlsOnly){using(var dc=Graphics.FromHwnd(Handle))dc.Clear(Color.Black);}else if(target!=null)using(var g=Graphics.FromHwnd(Handle))g.DrawImageUnscaled(target,0,0);ValidateRect(Handle,IntPtr.Zero);m.Result=IntPtr.Zero;return;}
if(m.Msg==20){m.Result=(IntPtr)1;return;}
if(!controlsOnly&&m.Msg==StartActivation){RedirectNative(m.WParam);return;}
if(!controlsOnly&&m.Msg==RouteMessage){RouteTo((int)m.WParam);return;}if(m.Msg==0x312){Shortcut((int)m.WParam);return;}
if((m.Msg==0x200||m.Msg==0x201||m.Msg==0x202)){
int mx=Local((short)(int)m.LParam)+(controlsOnly?43:0),my=Local((short)((int)m.LParam>>16))+(controlsOnly?255:0);
m.LParam=(IntPtr)((my<<16)|(mx&65535));}
if(m.Msg==0x21){m.Result=(IntPtr)3;return;}
if(m.Msg==0x200&&dragging){Point c=F.Cursor.Position;Position(c.X-offset.X,c.Y-offset.Y);return;}
if(m.Msg==0x202&&dragging){dragging=false;ReleaseCapture();SavePosition();return;}
if(m.Msg==0x200){
int h=Hit((short)(int)m.LParam,(short)((int)m.LParam>>16));
if(h!=hot){hot=h;if(h!=2){var t=new Track{size=Marshal.SizeOf(typeof(Track)),flags=2,window=Handle};TrackMouseEvent(ref t);}Wake();}return;}
if(m.Msg==0x2a3){hot=2;Wake();return;}
if(m.Msg==0x202&&down!=2){int was=down;down=2;ReleaseCapture();Wake();if(was==Hit((short)(int)m.LParam,(short)((int)m.LParam>>16)))ControlTrack(was);return;}
if(m.Msg==0x215){dragging=false;if(down!=2){down=2;Wake();}}
if(m.Msg==0x201){
int x=(int)m.LParam&65535,y=((int)m.LParam>>16)&65535;
if(y>=255&&y<=272&&x>=43&&x<=317){Seek((x-49)/261.0);return;}if(!controlsOnly&&y<110){offset=new Point(Scale(x),Scale(y));dragging=true;SetCapture(Handle);return;}
down=Hit(x,y);if(down!=2){hot=down;press[down+1]=.52f;SetCapture(Handle);Wake();}
return;}
if(m.Msg==0x20){var p=F.Cursor.Position;F.Cursor.Current=(Hit(Local(p.X-X),Local(p.Y-Y))!=2||(Local(p.Y-Y)>=255&&Local(p.Y-Y)<=272))?F.Cursors.Hand:(Local(p.Y-Y)<110?F.Cursors.SizeAll:F.Cursors.Arrow);m.Result=(IntPtr)1;return;}
base.WndProc(ref m);}
}
static async void ControlTrack(int direction){
try{
if(spot==null){string app=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Programs","Spotifast","spotifast.exe");
if(File.Exists(app)&&System.Diagnostics.Process.GetProcessesByName("spotifast").Length==0)System.Diagnostics.Process.Start(app);
info="Play a track in Spotifast";Draw();return;}
bool ok=await WaitOp(direction<0?spot.TrySkipPreviousAsync():direction>0?spot.TrySkipNextAsync():spot.TryTogglePlayPauseAsync());
if(ok&&direction==0){playing=spot.GetPlaybackInfo().PlaybackStatus==GlobalSystemMediaTransportControlsSessionPlaybackStatus.Playing;Wake();}if(!ok)info="Playback controls unavailable";
await System.Threading.Tasks.Task.Delay(300);Refresh();
}catch{info="Check Spotifast";Draw();}}
static int X,Y;
static double progress;
static void Type(Graphics g,string value,int y,int px,string font,Color ink,bool italic=false,int center=180,int width=276){
using(var f=new Font(font,px,italic?FontStyle.Italic:FontStyle.Regular,GraphicsUnit.Pixel))
using(var b=new SolidBrush(ink))
using(var fmt=new StringFormat{Alignment=StringAlignment.Center,LineAlignment=StringAlignment.Center,Trimming=StringTrimming.EllipsisCharacter,FormatFlags=StringFormatFlags.NoWrap}){
var rect=new RectangleF(center-width/2,y-px,width,px*2);
using(var shade=new SolidBrush(Color.FromArgb(137,Pc(Dye.Shadow)))){
g.DrawString(value,f,shade,new RectangleF(rect.X-.45f,rect.Y+1.25f,rect.Width,rect.Height),fmt);
g.DrawString(value,f,shade,new RectangleF(rect.X+1,rect.Y+1,rect.Width,rect.Height),fmt);}
g.DrawString(value,f,b,rect,fmt);}}
static void Draw(){
if(widget==IntPtr.Zero||hidden||hideWidget||cinema||focus||profile==3)return;
if(frame==null){frame=new Bitmap(360,350,System.Drawing.Imaging.PixelFormat.Format32bppPArgb);large=new Bitmap(1080,1050,System.Drawing.Imaging.PixelFormat.Format32bppPArgb);}
using(var g=Graphics.FromImage(large)){
g.ScaleTransform(3,3);
g.Clear(Color.Transparent);
g.TextRenderingHint=System.Drawing.Text.TextRenderingHint.AntiAlias;
g.SmoothingMode=System.Drawing.Drawing2D.SmoothingMode.AntiAlias;
Type(g,time,43,76,"Times New Roman",Pc(Dye.Clock));
Type(g,date,95,22,"Segoe UI Semibold",Pc(Dye.Date));
string meteo=LocalForecast(weather??forecast);
Type(g,meteo,124,18,"Segoe UI Semibold",Pc(Dye.Weather));
Type(g,WorldLine(),149,16,"Segoe UI Semibold",Pc(Dye.Sun),false,180,330);
Type(g,"CPU "+cpuPct+"%    RAM "+ramPct+"%    "+gpu,173,16,"Segoe UI Semibold",Pc(Dye.Metrics),false,180,355);
}
using(var outg=Graphics.FromImage(frame)){
outg.CompositingMode=System.Drawing.Drawing2D.CompositingMode.SourceCopy;
outg.InterpolationMode=System.Drawing.Drawing2D.InterpolationMode.HighQualityBicubic;
outg.PixelOffsetMode=System.Drawing.Drawing2D.PixelOffsetMode.Half;
outg.DrawImage(large,new Rectangle(0,0,360,350),0,0,1080,1050,GraphicsUnit.Pixel);}
using(var g=Graphics.FromImage(frame)){
if(cache==null)cache=new Bitmap(360,350);
using(var cg=Graphics.FromImage(cache)){cg.CompositingMode=System.Drawing.Drawing2D.CompositingMode.SourceCopy;cg.DrawImageUnscaled(frame,0,0);}
Song(g);RenderButtons();PasteButtons(g);Ribbon(g);if(playing&&playMix<1||!playing&&playMix>0)Wake();}
Present();}
static async System.Threading.Tasks.Task<T> WaitOp<T>(Windows.Foundation.IAsyncOperation<T> op){long start=clock.ElapsedMilliseconds;
while(op.Status==Windows.Foundation.AsyncStatus.Started){
if(clock.ElapsedMilliseconds-start>=6000){try{op.Cancel();}catch{}throw new TimeoutException();}
await System.Threading.Tasks.Task.Delay(35);}
return op.GetResults();}
static bool weatherBusy;
static async void Weather(){
if(weatherPlace==null||weatherBusy||next>=DateTime.Now)return;
Place requested=weatherPlace;weatherBusy=true;
next=DateTime.Now.AddMinutes(20);
try{
string json=await FetchPlaceData(ForecastUrl(requested));
if(requested!=weatherPlace)return;
var data=new System.Web.Script.Serialization.JavaScriptSerializer().Deserialize<Dictionary<string,object>>(json);
var current=(Dictionary<string,object>)data["current"];
var daily=(Dictionary<string,object>)data["daily"];
int n=Convert.ToInt32(current["weather_code"]);
string condition=n==0?"Clear sky":n<3?"Partly cloudy":n==3?"Overcast":n<50?"Fog":n<60?"Drizzle":n<70?"Rain":n<80?"Snow":n<83?"Rain showers":n<90?"Snow":"Thunderstorms";
forecast=Math.Round(Convert.ToDouble(current["temperature_2m"],CultureInfo.InvariantCulture))+"°C    "+condition;
sunrise=SolarTime(daily,"sunrise");sunset=SolarTime(daily,"sunset");
}catch(Exception ex){if(requested!=weatherPlace)return;Log("Weather "+ex.GetType().Name);forecast="•    offline";next=DateTime.Now.AddMinutes(5);}
finally{weatherBusy=false;if(requested!=weatherPlace)Weather();}
weather=forecast;if(tray!=null)TrayForecast();
if(widget!=IntPtr.Zero&&IsWindow(widget))Draw();
}
static string SolarTime(Dictionary<string,object> daily,string key){
object values;if(!daily.TryGetValue(key,out values))return "";
var list=values as System.Collections.IList;
string str=list==null||list.Count==0?"":Convert.ToString(list[0]);
return str.Length>=16?str.Substring(11,5):"";
}
static string playerName="";
static string PlayerId(string id){
if(string.IsNullOrEmpty(id))return "";
if(id.IndexOf("spotifast",StringComparison.OrdinalIgnoreCase)>=0)return "Spotifast";
if(id.IndexOf("spotify",StringComparison.OrdinalIgnoreCase)>=0)return "Spotify";
return "";}
static void PickPlayer(){
string current="",winner="";int best=-1;
GlobalSystemMediaTransportControlsSession selected=null;
try{var active=sessions.GetCurrentSession();if(active!=null)current=active.SourceAppUserModelId;}catch{}
foreach(var s in sessions.GetSessions()){
try{string id=s.SourceAppUserModelId,name=PlayerId(id);if(name=="")continue;
int score=(s.GetPlaybackInfo().PlaybackStatus==GlobalSystemMediaTransportControlsSessionPlaybackStatus.Playing?4:0)+(id==current?2:0)+(name==playerName?1:0);
if(score>best){best=score;selected=s;winner=name;}}catch{}}
spot=selected;playerName=winner;
}
static async void Refresh(){
Weather();
if(loading)return;loading=true;
try{
try{
if(sessions==null)sessions=await WaitOp(GlobalSystemMediaTransportControlsSessionManager.RequestAsync());
PickPlayer();
if(spot==null){if(panelCover!=null){panelCover.Dispose();panelCover=null;}if(art!=null){art.Dispose();art=null;}if(coverSmall!=null){coverSmall.Dispose();coverSmall=null;}lyrics.Clear();lyricKey="";lengthSec=0;playing=false;music="";artist="";lastTrack="";accent=pink;}progress=0;
if(spot!=null){playing=spot.GetPlaybackInfo().PlaybackStatus==GlobalSystemMediaTransportControlsSessionPlaybackStatus.Playing;
var p=await WaitOp(spot.TryGetMediaPropertiesAsync());music=p.Title;artist=p.Artist;info="";SyncLyrics();await LoadArt(p);var tl=spot.GetTimelineProperties();lengthSec=tl.EndTime.TotalSeconds;if(tl.EndTime.TotalSeconds>0){double pos=tl.Position.TotalSeconds;if(playing)pos+=Math.Max(0,(DateTimeOffset.UtcNow-tl.LastUpdatedTime).TotalSeconds);synced=DateTime.UtcNow;positionSec=pos;progress=Fraction;}}
}catch{sessions=null;spot=null;playerName="";playing=false;info="Waiting for Spotify or Spotifast";}
}finally{loading=false;Draw();}}
static void Update(){
SampleMachine();var now=DateTime.Now;
time=now.ToString("HH:mm");
date=LocalDate();
if(loading)Draw();else Refresh();}
static System.Threading.EventWaitHandle[] signals=new System.Threading.EventWaitHandle[12];
static string[] verbs={"settings","icons","pause","widgets","quit","start","launcher","focus","gpu","stop","controls","mixer"};
static void Tick(){
for(int k=0;k<signals.Length;k++)if(signals[k].WaitOne(0)){
if(k==4){F.Application.Exit();return;}Shortcut(new[]{7,6,5,4,0,9,8,11,10,12,20,21}[k]);}

if(!IsWindow(root)||(video!=IntPtr.Zero&&!IsWindow(video))||!IsWindow(widget)){relaunch=true;F.Application.Exit();return;}
DesktopTick();StylePopup();Routes.RefreshBar();
if(ticks++%5==0){
Extras();
if(!hideWidget&&!hidden&&GetWindow(root,5)!=touch.Handle){SetWindowPos(widget,IntPtr.Zero,0,0,0,0,19);SetWindowPos(touch.Handle,IntPtr.Zero,0,0,0,0,19);}
bool cover=focus||profile==3||gaming&&(full||maximized);
if(cover!=hidden){hidden=cover;if(!cover){bool refreshing=loading;Update();if(!refreshing&&loading)Draw();}}
else if(!cover&&ticks%15==1)Update();}
try{
if(renderStream!=null&&(hidden||hideWidget||!playing||!viz))StopBands();if(player==null)return;int state;player.State(out state);if(paused||hidden){if(state==2)player.Pause();}else if(state==1||state==3){player.Play();}}
catch(COMException){}}
static Icon AppIcon(){return Icon.ExtractAssociatedIcon(F.Application.ExecutablePath)??SystemIcons.Application;}
[STAThread] static void Main(){
F.Application.EnableVisualStyles();F.Application.SetUnhandledExceptionMode(F.UnhandledExceptionMode.ThrowException);
ServicePointManager.SecurityProtocol=SecurityProtocolType.Tls12;SetProcessDPIAware();
Directory.CreateDirectory(dir);
bool first;using(var mutex=new System.Threading.Mutex(true,"YozakuraPublicD1",out first)){
var args=Environment.GetCommandLineArgs();int index=args.Length>1?Array.IndexOf(verbs,args[1]):-1;
if(!first){try{using(var h=System.Threading.EventWaitHandle.OpenExisting("YozakuraPublicEvent1"+verbs[Math.Max(index,0)]))h.Set();}catch{}return;}
if(index==4)return;
if(args.Length==1||index==0){
setup=true;ReadLanguage();LoadPlaces();ReadPalette();IslandOptions(false);SettingsIO(false);Preferences(false);Metrics(false);ReadMovies();
using(tray=new F.NotifyIcon{Icon=AppIcon()})
using(var p=new PreferencesView()){settings=p;if(p.ShowDialog()!=F.DialogResult.OK)return;}
tray=null;settings=null;setup=false;index=-1;
}
bool ready;using(var desktopLock=new System.Threading.Mutex(false,"YozakuraDesktopD12",out ready)){
if(!ready){ReadLanguage();F.MessageBox.Show(T("Exit the other copy of Yozakura first."),"Yozakura");return;}
for(int k=0;k<signals.Length;k++)signals[k]=new System.Threading.EventWaitHandle(index==k,System.Threading.EventResetMode.AutoReset,"YozakuraPublicEvent1"+verbs[k]);
try{Run();}catch(Exception e){Log(e.ToString());}
finally{Cleanup();if(tray!=null)tray.Dispose();}}}
if(relaunch){System.Threading.Thread.Sleep(900);System.Diagnostics.Process.Start(F.Application.ExecutablePath,"--resume");}}
static void Run(){var z=IntPtr.Zero;
root=FindWindowEx(z,z,"Progman",null);var view=FindWindowEx(root,z,"SHELLDLL_DefView",null);
for(int j=0;j<30&&view==z;j++){System.Threading.Thread.Sleep(500);root=FindWindowEx(z,z,"Progman",null);view=FindWindowEx(root,z,"SHELLDLL_DefView",null);}if(view==z){Log("No desktop");return;}
var b=F.Screen.PrimaryScreen.Bounds;IntPtr result;
SendMessageTimeout(root,0x52c,(IntPtr)13,(IntPtr)1,2,1000,out result);
icons=FindWindowEx(view,z,"SysListView32",null);if(icons!=z&&!IsWindowVisible(icons)&&(int)Microsoft.Win32.Registry.GetValue(@"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced","HideIcons",0)==0)ShowWindow(icons,4);ReadLanguage();LoadPlaces();ReadPalette();IslandOptions(false);SettingsIO(false);Preferences(false);Metrics(false);CursorStyle();Preferences(true);
dim=CreateWindowEx(0x08080020,"STATIC","Yozakura night",0x50000004,0,0,b.Width,b.Height,root,z,z,z);SetLayeredWindowAttributes(dim,0,0,2);SetWindowPos(dim,view,0,0,b.Width,b.Height,16);
DefaultPosition();
try{foreach(var file in new[]{positionFile,positionFile+".bak"}){
if(!File.Exists(file))continue;
var parts=File.ReadAllText(file).Split(',');int a,c;
if(parts.Length==2&&int.TryParse(parts[0],out a)&&int.TryParse(parts[1],out c)){
if(file!=positionFile)recoveredFiles.Add(positionFile);Position(a,c);break;}}}catch(IOException){}
panel=new PanelWindow();widget=panel.Handle;SetLayeredWindowAttributes(widget,0x3f200e,(byte)(255*opacity/100),3);SetWindowPos(widget,z,X,Y,Scale(360),Scale(350),0x50);
touch=new PanelWindow(true);SetLayeredWindowAttributes(touch.Handle,0,1,2);SetWindowPos(touch.Handle,z,X+Scale(43),Y+Scale(255),Scale(274),Scale(64),0x50);
StartMovie();
System.Threading.SynchronizationContext.SetSynchronizationContext(new F.WindowsFormsSynchronizationContext());
tray=new F.NotifyIcon{Icon=AppIcon(),Text="Yozakura",Visible=true};
MakeMenu();pauseItem.Enabled=player!=null;Bind();ShellLabels(lang);Update();Apply();WidgetVisibility();Sample();Log("GPU: "+gpu+" | Audio meter: "+(meter!=null));
anim=new F.Timer{Interval=22};anim.Tick+=(o,e)=>Animate();
var timer=new F.Timer{Interval=200};timer.Tick+=(o,e)=>{Tick();if(hidden||hideWidget)anim.Stop();else if(!anim.Enabled&&(moving||playing&&(viz||scrolling)||power>.002f||trail>.002f))Wake();timer.Interval=game?350:160;};timer.Start();PrepareMenu();F.Application.Run();
}}



















