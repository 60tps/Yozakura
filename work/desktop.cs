using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Drawing;
using System.Linq;
using System.Collections.Generic;
using System.Drawing.Drawing2D;
using F=System.Windows.Forms;
using Windows.UI.Notifications;
using Windows.UI.Notifications.Management;
partial class Sakura {
static Color plum{get{return Pc(Dye.Hud);}}
static Color soft{get{return Pc(Dye.Soft);}}
static Color paper{get{return Pc(Dye.Paper);}}
static bool islandOn=true,hoverBar=true,aniCursor=false,overlayOn=true,altSpace=true,notifyOn=true,altOK,manualHud;
static int profile,volume=-1,focusMinutes=25,breakMinutes=5,session;
static string[] profiles={"Automatic","Day","Night","Gaming"};
static string extFile{get{return dir+"hub.txt";}}
static bool full,muted,maximized;
static void DetectCoverage(){
full=maximized=false;
var h=GetForegroundWindow();RectI bounds;
if(h==IntPtr.Zero||h==root||h==task||!GetWindowRect(h,out bounds))return;
int pid;GetWindowThreadProcessId(h,out pid);if(pid==ownPid)return;
var cls=WindowClass(h);
if(cls=="WorkerW"||cls=="Progman"||cls=="Shell_TrayWnd"||cls=="Shell_SecondaryTrayWnd")return;
var screen=F.Screen.PrimaryScreen;
if(!F.Screen.FromHandle(h).Primary)return;
var area=screen.Bounds;
bool covers=bounds.l<=area.Left+1&&bounds.t<=area.Top+1&&bounds.r>=area.Right-1&&bounds.b>=area.Bottom-1;
maximized=IsZoomed(h);
full=covers&&(!maximized||(GetWindowLong(h,-16)&0x00C00000)==0);}
static readonly int ownPid=System.Diagnostics.Process.GetCurrentProcess().Id;
static DateTime noticeUntil,volumeUntil,mediaUntil,readNext,refreshTime,deviceCheck;
static string notice="",previousMusic="",notificationStatus="Checking";
static int timerSeconds;static DateTime finish;
static bool focus{get{return session==1;}}
static bool game{get{return profile==3||(profile==0&&gaming&&full);}}
static string activeProfile{get{return focus?"Focus":game?"Gaming":nightActive?"Night":"Day";}}
static string CountTime(){int remaining=timerSeconds>0?timerSeconds:Math.Max(0,(int)Math.Ceiling((finish-DateTime.UtcNow).TotalSeconds));return (remaining/60).ToString("00")+":"+(remaining%60).ToString("00");}
static void Preferences(bool save){
try{
if(save){SaveLines(extFile,new[]{islandOn.ToString(),hoverBar.ToString(),aniCursor.ToString(),overlayOn.ToString(),altSpace.ToString(),notifyOn.ToString(),profile.ToString(),focusMinutes.ToString(),breakMinutes.ToString()});}
else if(File.Exists(extFile)||File.Exists(extFile+".bak")){var a=ReadSettings(extFile,"bbbbbbiii");islandOn=bool.Parse(a[0]);hoverBar=bool.Parse(a[1]);aniCursor=bool.Parse(a[2]);overlayOn=bool.Parse(a[3]);altSpace=bool.Parse(a[4]);notifyOn=bool.Parse(a[5]);profile=Math.Min(3,Math.Max(0,int.Parse(a[6])));focusMinutes=Math.Max(1,Math.Min(90,int.Parse(a[7])));breakMinutes=Math.Max(1,Math.Min(30,int.Parse(a[8])));}
}catch{Log("Hub settings unavailable");}}
[DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern bool SystemParametersInfo(int a,int b,IntPtr p,int f);
[DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern IntPtr LoadCursorFromFile(string path);
static void CursorStyle(){
string path=dir+"Petal.ani",old=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows),@"Cursors\aero_arrow.cur");
if(aniCursor&&!File.Exists(path)){
try{using(var input=typeof(Sakura).Assembly.GetManifestResourceStream("Petal.ani"))using(var output=File.Create(path))input.CopyTo(output);}catch{aniCursor=false;return;}}
if(aniCursor&&LoadCursorFromFile(path)==IntPtr.Zero){aniCursor=false;return;}
using(var k=Microsoft.Win32.Registry.CurrentUser.OpenSubKey(@"Control Panel\Cursors",true)){
var before=(string)k.GetValue("Arrow","");
if(!before.Equals(old,StringComparison.OrdinalIgnoreCase)&&!before.Equals(path,StringComparison.OrdinalIgnoreCase))return;
string next=aniCursor?path:old;if(next!=before){k.SetValue("Arrow",next);if(!SystemParametersInfo(0x57,0,IntPtr.Zero,0)){k.SetValue("Arrow",before);Log("Cursor reload unavailable");}}}}
[DllImport("user32.dll")]static extern bool SetForegroundWindow(IntPtr window);
static void Bring(F.Form f){if(!f.Visible)f.Show();f.WindowState=F.FormWindowState.Normal;SetForegroundWindow(f.Handle);f.Activate();}
static void ExtraKeys(){
if(altOK)UnregisterHotKey(widget,8);
altOK=altSpace&&RegisterHotKey(widget,8,0x4001,32);}
static void WidgetVisibility(){
bool requested=cinema||showWidgets.Checked||focus||profile==3;
if(hideWidget!=requested){hideWidget=requested;hot=down=2;ShowWindow(widget,requested?0:4);ShowWindow(touch.Handle,requested?0:4);if(!requested)Draw();}}
static void Notify(string msg,int seconds=4){notice=T(msg);noticeUntil=DateTime.UtcNow.AddSeconds(seconds);}
static void Session(int mode){
session=mode;timerSeconds=0;finish=DateTime.UtcNow.AddMinutes(mode==1?focusMinutes:breakMinutes);WidgetVisibility();
Notify(mode==1?"Focus started":mode==2?"Time for a break":"Timer stopped",2);
if(hubForm!=null&&!hubForm.IsDisposed&&hubForm.Visible)hubForm.Sync();}
static void PauseTimer(){
if(session==0)return;
if(timerSeconds==0)timerSeconds=Math.Max(1,(int)Math.Ceiling((finish-DateTime.UtcNow).TotalSeconds));
else{finish=DateTime.UtcNow.AddSeconds(timerSeconds);timerSeconds=0;}}
static bool checking,baseline;
static uint lastNote;
static readonly Dictionary<string,Bitmap> logos=new Dictionary<string,Bitmap>();
static async System.Threading.Tasks.Task ReadLogo(UserNotification n,string title){
if(String.IsNullOrEmpty(title)||logos.ContainsKey(title))return;
try{
var reference=n.AppInfo.DisplayInfo.GetLogo(new Windows.Foundation.Size(40,40));
using(var stream=await WaitOp(reference.OpenReadAsync())){
if(stream.Size==0||stream.Size>1000000)return;
using(var reader=new Windows.Storage.Streams.DataReader(stream.GetInputStreamAt(0))){
var bytes=new byte[await WaitOp(reader.LoadAsync((uint)stream.Size))];reader.ReadBytes(bytes);
using(var ms=new MemoryStream(bytes))using(var img=Image.FromStream(ms)){
if(logos.Count>=16){var first=logos.Keys.First();logos[first].Dispose();logos.Remove(first);}
logos[title]=new Bitmap(img,40,40);}}}
}catch{}}
static async void Notifications(){
if(checking||!notifyOn||!islandOn||DateTime.UtcNow<readNext)return;
readNext=DateTime.UtcNow.AddSeconds(5);checking=true;
try{var listener=UserNotificationListener.Current;
if(listener.GetAccessStatus()!=UserNotificationListenerAccessStatus.Allowed){notificationStatus="Access unavailable";readNext=DateTime.UtcNow.AddMinutes(2);return;}
var list=await WaitOp(listener.GetNotificationsAsync(NotificationKinds.Toast));
uint id=0;UserNotification most=null;
foreach(var n in list)if(n.Id>id){id=n.Id;most=n;}
if(baseline&&!game&&!focus&&notifyOn)foreach(var n in list.Where(x=>x.Id>lastNote).OrderBy(x=>x.Id).Take(4)){string app=n.AppInfo.DisplayInfo.DisplayName;if(messages.Count<6){await ReadLogo(n,app);messages.Enqueue(T("New notification")+" · "+app);}}
lastNote=Math.Max(id,lastNote);baseline=true;notificationStatus="Connected";
}catch(Exception e){notificationStatus="Unavailable";readNext=DateTime.UtcNow.AddMinutes(2);if(!baseline)Log("Notification API "+e.GetType().Name);}
finally{checking=false;}}
[ComImport,Guid("5CDF2C82-841E-4546-9722-0CF74078229A"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface Endpoint{void R();void U();void C();void SetDB();void Set(float level,ref Guid context);void GetDB();void Get(out float level);void A();void B();void D();void E();void Mute([MarshalAs(UnmanagedType.Bool)]bool on,ref Guid context);void IsMute([MarshalAs(UnmanagedType.Bool)]out bool value);}
static Endpoint audio;
static void Audio(int change=0,bool toggle=false,bool absolute=false){
try{
bool writing=toggle||absolute||change!=0;
CheckOutput();
if(audio==null||(!writing&&DateTime.UtcNow<readVolume))return;
bool visibleControls=overIsland||deck!=null&&!deck.IsDisposed&&deck.Visible&&deck.page<2;
readVolume=DateTime.UtcNow.AddMilliseconds(visibleControls||volumeUntil>DateTime.UtcNow?145:220);
float f;bool mute;audio.Get(out f);audio.IsMute(out mute);Guid context=Guid.Empty;
if(toggle){audio.Mute(!mute,ref context);mute=!mute;}
if(change!=0||absolute){f=Math.Max(0f,Math.Min(1f,(absolute?0:f)+change/100f));audio.Set(f,ref context);}
int val=(int)Math.Round(f*100);
if(volume>=0&&(val!=volume||muted!=mute))volumeUntil=DateTime.UtcNow.AddSeconds(2);
volume=val;muted=mute;
}catch{FreeCom(audio);audio=null;volume=-1;}}
static int barStep=-1;
static F.Timer slide;
static int targetStep;
static void SlideStep(){
if(!shellChanged||!IsWindow(task)||barStep==targetStep){if(slide!=null)slide.Stop();return;}
barStep+=Math.Sign(targetStep-barStep);
int x=7-2*barStep,y=3-barStep,r=24-barStep*4;
var rg=CreateRoundRectRgn(x,y,shellWidth-x+1,shellHeight-y,r,r);
if(rg!=IntPtr.Zero&&SetWindowRgn(task,rg,true)==0)DeleteObject(rg);
if(ownLayer)SetLayeredWindowAttributes(task,0,(byte)(222+barStep*9),2);}
static void HoverTask(){
if(!shellChanged||!IsWindow(task))return;
var c=F.Cursor.Position;
int step=hoverBar&&(raisedBar!=IntPtr.Zero||c.Y>=F.Screen.PrimaryScreen.Bounds.Bottom-shellHeight-1&&!full)?3:0;
if(barStep<0)barStep=0;targetStep=step;
if(step==barStep)return;
if(slide==null){slide=new F.Timer{Interval=25};slide.Tick+=(o,e)=>SlideStep();}
slide.Start();}
static void Rounded(F.Control f,int radius){
var r=CreateRoundRectRgn(0,0,f.Width+1,f.Height+1,radius,radius);
if(r==IntPtr.Zero)return;var prev=f.Region;f.Region=Region.FromHrgn(r);if(prev!=null)prev.Dispose();DeleteObject(r);}
static void RoundMenu(F.ContextMenuStrip m){
m.Opened+=(o,e)=>{Rounded(m,18);int value=2;DwmSetWindowAttribute(m.Handle,33,ref value,4);};}
static F.Button Btn(F.Control f,string title,int x,int y,int w,int h,Action action){
var b=new F.Button{FlatStyle=F.FlatStyle.Flat,Text=title,ForeColor=paper,BackColor=soft,Left=x,Top=y,Width=w,Height=h,Cursor=F.Cursors.Hand,Font=new Font("Segoe UI Semibold",10)};
b.FlatAppearance.BorderSize=0;b.FlatAppearance.MouseOverBackColor=Color.FromArgb(96,54,93);f.Controls.Add(b);Rounded(b,16);b.Click+=(o,e)=>action();return b;}
static readonly Dictionary<string,Bitmap> typeCache=new Dictionary<string,Bitmap>();
static readonly LinkedList<string> recentText=new LinkedList<string>();
static void FlushType(){recentText.Clear();
foreach(var b in typeCache.Values)b.Dispose();
typeCache.Clear();}
static void Write(Graphics g,string value,int x,int y,int width,int h,int size,Color color,bool strong=false,bool center=false,bool cacheText=true){
if(String.IsNullOrEmpty(value)||width<=0||h<=0)return;
if(value.Length>480)value=value.Substring(0,480)+"…";
string face=strong?"Segoe UI Semibold":"Segoe UI";
int px=size>=19?size:size+1;
PaintType(g,value,x,y,width,h,px,color,face,center,cacheText);}
static void PaintType(Graphics g,string value,int x,int y,int width,int h,int px,Color color,string face,bool center,bool cacheText){
string key=cacheText?String.Concat(face,"/",px,"/",width,"/",h,"/",color.ToArgb(),"/",center,"/",value):null;
Bitmap image=null;
if(!cacheText||!typeCache.TryGetValue(key,out image)){
const int scale=3;
int w=width*scale,ht=h*scale;
using(var large=new Bitmap(w,ht,System.Drawing.Imaging.PixelFormat.Format32bppPArgb))
using(var a=Graphics.FromImage(large))
using(var f=new Font(face,px*scale,GraphicsUnit.Pixel))
using(var brush=new SolidBrush(color))
using(var fmt=new StringFormat(StringFormat.GenericTypographic)){
fmt.LineAlignment=StringAlignment.Center;fmt.Alignment=center?StringAlignment.Center:StringAlignment.Near;
fmt.Trimming=StringTrimming.EllipsisCharacter;fmt.FormatFlags=StringFormatFlags.NoWrap;
a.TextRenderingHint=System.Drawing.Text.TextRenderingHint.AntiAliasGridFit;a.TextContrast=1;
a.DrawString(value,f,brush,new RectangleF(0,0,w,ht),fmt);
image=new Bitmap(width,h,System.Drawing.Imaging.PixelFormat.Format32bppPArgb);
using(var r=Graphics.FromImage(image)){
r.CompositingMode=CompositingMode.SourceCopy;r.InterpolationMode=InterpolationMode.HighQualityBicubic;
r.PixelOffsetMode=PixelOffsetMode.Half;r.DrawImage(large,new Rectangle(0,0,width,h),0,0,w,ht,GraphicsUnit.Pixel);}}
if(cacheText){
if(typeCache.Count>=96){string old=recentText.First.Value;recentText.RemoveFirst();typeCache[old].Dispose();typeCache.Remove(old);}
typeCache[key]=image;recentText.AddLast(key);}}
else{recentText.Remove(key);recentText.AddLast(key);}
g.DrawImageUnscaled(image,x,y);if(!cacheText)image.Dispose();}
static void NoFrame(IntPtr hwnd){
int none=unchecked((int)0xfffffffe);DwmSetWindowAttribute(hwnd,34,ref none,4);}

static bool[] stats={true,true,true,true,true};
static int shade=0;
static string cpuHeat="—",gpuHeat="—",gpuLoad="—";
static DateTime measured;
static void Metrics(bool save){
try{string path=dir+"monitor.txt";if(save){SaveLines(path,stats.Select(v=>v.ToString()).Concat(new[]{shade.ToString(),manualHud.ToString()}).ToArray());return;}
if(File.Exists(path)||File.Exists(path+".bak")){var data=ReadSettings(path,"bbbbbib");for(int i=0;i<5;i++)stats[i]=bool.Parse(data[i]);shade=Math.Max(0,Math.Min(100,int.Parse(data[5])));if(data.Length>6)manualHud=bool.Parse(data[6]);}}catch{}}
static void SampleMachine(){
if(DateTime.UtcNow<measured)return;measured=DateTime.UtcNow.AddMilliseconds(800);Gpu();
long i,k,u;GetSystemTimes(out i,out k,out u);
long[] mem=new long[8];mem[0]=64;GlobalMemoryStatusEx(mem);
var cpu=100-(i-idle)*100/Math.Max(1,k+u-total);idle=i;total=k+u;
cpuPct=(int)Math.Max(0,Math.Min(100,cpu));ramPct=(int)(mem[0]>>32);
cpuHeat="—";
if(!stats[1])return;
try{using(var map=System.IO.MemoryMappedFiles.MemoryMappedFile.OpenExisting("CoreTempMappingObjectEx",System.IO.MemoryMappedFiles.MemoryMappedFileRights.Read))
using(var r=map.CreateViewAccessor(0,0,System.IO.MemoryMappedFiles.MemoryMappedFileAccess.Read)){
int n=Math.Min(256,r.ReadInt32(1536));double t=0;
for(int j=0;j<n;j++){double v=r.ReadSingle(1544+4*j);if(r.ReadByte(2684)!=0)v=(v-32)/1.8;if(v>t&&v<125)t=v;}
if(t>0)cpuHeat=Math.Round(t)+"°C";}}catch{}}
static string MonitorText(){
var segments=new List<string>();
if(stats[0]||stats[1])segments.Add("CPU"+(stats[0]?" "+cpuPct+"%":"")+(stats[1]?"  "+cpuHeat:""));
if(stats[2])segments.Add("RAM "+ramPct+"%");
if(stats[3]||stats[4])segments.Add("GPU"+(stats[3]?" "+gpuLoad:"")+(stats[4]?"  "+gpuHeat:""));
return string.Join("    ·    ",segments);}
static void StartSensor(){try{var path=dir+"CoreTemp";System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(Path.Combine(path,"Core Temp.exe"),"-minimized"){WorkingDirectory=path,UseShellExecute=true,Verb="runas",WindowStyle=System.Diagnostics.ProcessWindowStyle.Hidden});}catch{Notify("Core Temp not started");}}
class Badge:F.Form{
public void Recolor(){lastVolume=-2;}
static readonly Font monitorFont=new Font("Segoe UI Semibold",15,GraphicsUnit.Pixel);
public bool hud,expand;
public string headline="",detail="";
public int level=-1;
const int W=358,H=144;
float seeking=-1,pressNow;
int hitX,hitY;
string machine="";
bool nativePlayer,nativeBusy;
int nativeLevel=-1,pendingLevel=-1,unmuteLevel=0;
DateTime nextNative;
static int SpotifastLevel(int level){
try{
string file=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),@"Programs\Spotifast\spotifast.exe");
if(!File.Exists(file))return -1;
var args=level<0?"now-playing --raw":"volume "+Math.Min(100,level).ToString(System.Globalization.CultureInfo.InvariantCulture);
var startInfo=new System.Diagnostics.ProcessStartInfo(file,args){UseShellExecute=false,CreateNoWindow=true,WindowStyle=System.Diagnostics.ProcessWindowStyle.Hidden,RedirectStandardOutput=true,RedirectStandardError=true};
using(var proc=System.Diagnostics.Process.Start(startInfo)){
var output=proc.StandardOutput.ReadToEndAsync();var errors=proc.StandardError.ReadToEndAsync();
if(!proc.WaitForExit(2500)||proc.ExitCode!=0||!output.Wait(500))return -1;
if(level>=0)return level;
string[] data=output.Result.TrimEnd('\r','\n').Split('\t');int n;
if(data.Length>=7&&int.TryParse(data[6],out n)&&n>=0&&n<=100)return n;
}
}catch{}
return -1;}
async void SyncSpotifast(){
if(nativeBusy)return;
nativeBusy=true;
try{
do{
int request=pendingLevel;pendingLevel=-1;
int result=await System.Threading.Tasks.Task.Run(()=>SpotifastLevel(request));
if(IsDisposed)return;
if(request>=0&&result<0)Notify("Player volume unavailable",2);
if(!adjusting&&pendingLevel<0&&nativePlayer){
if(result>=0)nativeLevel=result;
else if(request>=0)nativeLevel=-1;
if(expand)RunFrames();}
nextNative=DateTime.UtcNow.AddMilliseconds(request>=0?550:1800);
}while(pendingLevel>=0);
}finally{nativeBusy=false;}}
void CommitVolume(){
if(!nativePlayer||nativeLevel<0)return;
pendingLevel=nativeLevel;SyncSpotifast();}

Channel playerChannel;
DateTime nextChannel;
string channelOutput,channelName;
void ReleasePlayer(){
nativePlayer=false;nextNative=DateTime.MinValue;
if(playerChannel!=null){FreeCom(playerChannel.control);playerChannel=null;}
nextChannel=DateTime.MinValue;}
void ReadPlayer(){
if(adjusting)return;
if(playerName=="Spotifast"){
if(!nativePlayer){ReleasePlayer();nativePlayer=true;}
if(DateTime.UtcNow>=nextNative)SyncSpotifast();return;}
if(nativePlayer){ReleasePlayer();nativeLevel=-1;}
if(channelOutput!=outputId||channelName!=playerName||DateTime.UtcNow>=nextChannel){
ReleasePlayer();channelOutput=outputId;channelName=playerName;
var channels=Mixer();
playerChannel=channels.Where(c=>c.level>=0&&PlayerId(c.name)!=""&&(channelName==""?c.active:PlayerId(c.name)==channelName)).OrderByDescending(c=>c.active).FirstOrDefault();
foreach(var c in channels)if(c!=playerChannel)FreeCom(c.control);
nextChannel=DateTime.UtcNow.AddMilliseconds(playerChannel==null?900:1800);
}else if(playerChannel!=null){playerChannel.Read();if(playerChannel.level<0)ReleasePlayer();}
}
int volume{get{return nativePlayer?Math.Max(0,nativeLevel):playerChannel!=null?playerChannel.level:Sakura.volume;}}
bool muted{get{return nativePlayer?nativeLevel==0:playerChannel!=null?playerChannel.muted:Sakura.muted;}}
void PlayerVolume(int n){
if(nativePlayer){
if(n<0){if(nativeLevel>0){unmuteLevel=nativeLevel;n=0;}else if(unmuteLevel>0)n=unmuteLevel;else return;}
nativeLevel=n;RunFrames();if(!adjusting)CommitVolume();return;}
if(playerChannel!=null){playerChannel.Change(n);RunFrames();}
else if(playerName==""){if(n<0)Audio(0,true);else Audio(n,false,true);}
else Notify("Player volume unavailable",2);
}

int IW{get{return W*islandWidth/100;}}
int IH{get{return H*islandHeight/100;}}
int LogicalX(int x){return x*W/IW;}
int LogicalY(int y){return y*H/IH;}
const int SeekLeft=84, SeekRange=254;
static float Ratio(int x){return Clamp((x-SeekLeft)/(float)SeekRange);}
void ExtrasRow(Graphics g,float t){
if(t<.79f)return;
float a=Smooth(Clamp((t-.79f)/.21f));
int alpha=(int)(255*a);

float amount=seeking>=0?seeking:Clamp((float)Fraction);
if(lengthSec>0&&music!=""){
using(var p=new Pen(Color.FromArgb(alpha,Pc(Dye.Track)),3))
using(var v=new Pen(Color.FromArgb(alpha,Pc(Dye.Level)),3)){
p.StartCap=p.EndCap=v.StartCap=v.EndCap=LineCap.Round;g.DrawLine(p,SeekLeft,62,SeekLeft+SeekRange,62);
if(amount>0)g.DrawLine(v,SeekLeft,62,SeekLeft+SeekRange*amount,62);}
using(var brush=new SolidBrush(Color.FromArgb(alpha,Pc(Dye.Thumb))))g.FillEllipse(brush,SeekLeft-3+SeekRange*amount,59,6,6);}
Speaker(g,24,86,a);Slider(g,43,86,294,a);ActionIcons(g,a);
using(var p=new Pen(Color.FromArgb(alpha/7,Pc(Dye.Detail))))g.DrawLine(p,18,101,340,101);
}
public static void OutputGlyph(Graphics g,int x,int y,Color ink){
    var state=g.Save();
    g.TranslateTransform(x,y);
    using(var pen=new Pen(ink,1.4f)){
        pen.StartCap=pen.EndCap=LineCap.Round;pen.LineJoin=LineJoin.Round;
        g.DrawLines(pen,new[]{new Point(-6,4),new Point(-8,4),new Point(-8,-6),new Point(8,-6),new Point(8,4),new Point(6,4)});
        g.DrawPolygon(pen,new[]{new Point(0,1),new Point(-4,6),new Point(4,6)});
    }
    g.Restore(state);
}
void FooterIcons(Graphics g){
    string[] values={cpuPct+"%",gpuLoad,ramPct+"%"};
    Color data=Pc(Dye.Detail);
    Flat(g,197,113,1,18,Color.FromArgb(60,data));
    for(int j=0;j<3;j++){
        int x=9+j*60;
        Label(g,statNames[j],x,104,60,15,11,data,false,true);
        Label(g,values[j],x,117,60,20,14,Pc(Dye.Head),true,true);
    }
}
void IslandMark(Graphics g,string icon,int x,int y,int px,Color ink){
    if(IW==W&&IH==H){Mark(g,icon,x,y,px,ink);return;}
    var state=g.Save();
    g.ResetTransform();
    Mark(g,icon,(int)Math.Round(x*(double)IW/W),(int)Math.Round(y*(double)IH/H),(int)Math.Round(px*Math.Min(IW/(double)W,IH/(double)H)),ink);
    g.Restore(state);
}
void ActionIcons(Graphics g,float alpha){

    for(int j=0;j<4;j++){
        int x=222+j*35;
        bool disabled=j==3&&session==0;
        float hot=disabled?0:hoverMix[5+j];
        Color ink=Color.FromArgb((int)(255*alpha),Blend(disabled?Pc(Dye.Track):Pc(Dye.Symbol),Pc(Dye.IslandHover),hot));
        if(hot>.01f)Box(g,x-15,107,30,30,6,Color.FromArgb((int)(35*alpha*hot),Pc(Dye.IslandHover)));
        if(j==0)OutputGlyph(g,x,122,ink);
        else if(j==3){
            using(var shape=Outline(x-5.3f,116.7f,10.6f,10.6f,2.1f))
            using(var p=new Pen(ink,1.45f))g.DrawPath(p,shape);
        }else IslandMark(g,j==1?"\uE77F":session==0?"\uE916":timerSeconds>0?"\uE768":"\uE769",x,122,16,ink);
    }
}
const int Gone=0,Tiny=1,Sound=2,Wide=3;
int mode;
float widthNow=96,heightNow=12,alphaNow,openNow,volumeNow=-1,blend=1;
float w0,h0,a0,o0;
double start,duration,last;
bool sliding,adjusting,wasPlaying,wasMuted;
int lastVolume=-2,over=-1;
Bitmap lastArt,content,previous;
float[] hoverMix=new float[9];
static readonly string[] statNames={"CPU","GPU","RAM"};
F.Timer ticker;
IntPtr dc,dib,saved;
Bitmap surface;
[StructLayout(LayoutKind.Sequential)]struct Header{public int size,w,h;public ushort planes,bits;public int compression,bytes,x,y,used,important;}
[DllImport("gdi32.dll")]static extern IntPtr CreateCompatibleDC(IntPtr dc);
[DllImport("gdi32.dll")]static extern IntPtr CreateDIBSection(IntPtr dc,ref Header header,uint usage,out IntPtr bits,IntPtr sect,uint offset);
[DllImport("gdi32.dll")]static extern IntPtr SelectObject(IntPtr dc,IntPtr obj);
[DllImport("gdi32.dll")]static extern bool DeleteDC(IntPtr dc);
[DllImport("user32.dll",SetLastError=true)]static extern bool UpdateLayeredWindow(IntPtr h,IntPtr dest,ref Point dst,ref Size size,IntPtr src,ref Point orig,uint key,ref uint blend,int flags);
protected override bool ShowWithoutActivation{get{return true;}}
protected override F.CreateParams CreateParams{get{var p=base.CreateParams;p.ExStyle|=0x08080080;if(hud)p.ExStyle|=0x20;return p;}}
public Badge(bool forHud){
hud=forHud;ShowInTaskbar=false;TopMost=true;FormBorderStyle=F.FormBorderStyle.None;StartPosition=F.FormStartPosition.Manual;BackColor=plum;Cursor=F.Cursors.Hand;

SetBounds((F.Screen.PrimaryScreen.Bounds.Width-W)/2,8,W,H);
dc=CreateCompatibleDC(IntPtr.Zero);
int bufferWidth=512;const int bufferHeight=196;var header=new Header{size=40,w=bufferWidth,h=-bufferHeight,planes=1,bits=32};
IntPtr bits;dib=CreateDIBSection(dc,ref header,0,out bits,IntPtr.Zero,0);
saved=SelectObject(dc,dib);
surface=new Bitmap(bufferWidth,bufferHeight,bufferWidth*4,System.Drawing.Imaging.PixelFormat.Format32bppPArgb,bits);
ticker=new F.Timer{Interval=15};ticker.Tick+=(o,e)=>Step();}
protected override void Dispose(bool disposing){
if(disposing&&ticker!=null){ReleasePlayer();ticker.Dispose();ticker=null;
if(!hud&&audioMenu!=null){audioMenu.Dispose();audioMenu=null;}
if(content!=null)content.Dispose();if(previous!=null)previous.Dispose();
surface.Dispose();SelectObject(dc,saved);DeleteObject(dib);DeleteDC(dc);}
base.Dispose(disposing);}
static float Lerp(float a,float b,float f){return a+(b-a)*f;}
static float Smooth(float x){return x*x*(3-2*x);}
static float Clamp(float x){return Math.Max(0,Math.Min(1,x));}
public bool ContainsPointer(Point p){
return Visible&&mode!=Gone&&Math.Abs(p.X-(Left+IW/2))<(expand?IW:widthNow*IW/W)/2+4&&p.Y>=0&&p.Y<=Top+(expand?IH:heightNow*IH/H)+6;}
public static GraphicsPath Outline(float x,float y,float w,float h,float r){
var path=new GraphicsPath();float z=2*Math.Min(r,Math.Min(w,h)/2);
path.AddArc(x,y,z,z,180,90);path.AddArc(x+w-z,y,z,z,270,90);path.AddArc(x+w-z,y+h-z,z,z,0,90);path.AddArc(x,y+h-z,z,z,90,90);path.CloseFigure();return path;}
void RunFrames(){if(ticker.Interval!=15)ticker.Interval=15;if(!ticker.Enabled){last=clock.Elapsed.TotalSeconds;ticker.Start();}}
void MoveTo(int target){
if(mode==target)return;
w0=widthNow;h0=heightNow;a0=alphaNow;o0=openNow;
start=clock.Elapsed.TotalSeconds;duration=target==Gone?.14:target==Wide?.22:.18;
mode=target;sliding=true;expand=mode==Wide;
if(!expand){over=-1;adjusting=false;Capture=false;}
RunFrames();}
public void Dismiss(){if(!hud&&mode!=Gone){ReleasePlayer();MoveTo(Gone);}}
public void Display(string a,string b,int vol,bool open){
if(hud){
if(a==""){Hide();return;}
if(Visible&&headline==a&&lastVolume==shade)return;headline=a;lastVolume=shade;
int width=Math.Min(512,44+F.TextRenderer.MeasureText(a,monitorFont,Size.Empty,F.TextFormatFlags.NoPadding).Width);
using(var g=Graphics.FromImage(surface)){g.Clear(Color.Transparent);g.SmoothingMode=SmoothingMode.AntiAlias;
Box(g,0,0,width,36,11,Color.FromArgb(shade*255/100,plum));
for(int i=-1;i<=1;i++)for(int j=-1;j<=1;j++)if(i!=0||j!=0)Write(g,a,i,j,width,36,14,Color.FromArgb(188,Pc(Dye.HudShadow)),true,true);
Write(g,a,0,0,width,36,14,Pc(Dye.HudText),true,true);}
var location=new Point(F.Screen.PrimaryScreen.Bounds.Right-width-18,18);var size=new Size(width,36);var origin=Point.Empty;uint alpha=0x01ff0000;
if(UpdateLayeredWindow(Handle,IntPtr.Zero,ref location,ref size,dc,ref origin,0,ref alpha,2)&&!Visible)Show();
return;}
if(open)ReadPlayer();else ReleasePlayer();
int next=open?Wide:vol>=0?Sound:Tiny;
bool transition=mode!=next;
string readings=open?"CPU "+cpuPct+"%   GPU "+gpuLoad+"   RAM "+ramPct+"%":"";
bool changed=machine!=readings||transition||a!=headline||b!=detail||wasPlaying!=playing||wasMuted!=muted||lastVolume!=volume||lastArt!=art;
if(!changed)return;
bool fade=transition||(a!=headline&&mode!=Sound&&session==0&&lastVolume==volume);
machine=readings;MoveTo(next);
headline=a;detail=b;level=vol;wasPlaying=playing;wasMuted=muted;lastVolume=volume;lastArt=art;
if(volumeNow<0||!Visible)volumeNow=Math.Max(0,volume);
if(fade){
if(previous!=null&&blend<.32f){if(content!=null)content.Dispose();content=null;}
else{if(previous!=null)previous.Dispose();previous=content;content=null;}
blend=previous==null?.23f:0;}
if(content!=null)content.Dispose();
content=Content();RunFrames();
if(!Visible){PaintIsland();if(mode!=Gone)Show();}}
static void Label(Graphics g,string value,int x,int y,int w,int h,int size,Color ink,bool bold=false,bool center=false){
const int scale=3;
using(var glyphs=new Bitmap(w*scale,h*scale,System.Drawing.Imaging.PixelFormat.Format32bppPArgb)){
using(var text=Graphics.FromImage(glyphs))
using(var font=new Font(bold?"Segoe UI Semibold":"Segoe UI",size,GraphicsUnit.Pixel))
using(var brush=new SolidBrush(ink))
using(var fmt=new StringFormat{Alignment=center?StringAlignment.Center:StringAlignment.Near,LineAlignment=StringAlignment.Center,Trimming=StringTrimming.EllipsisCharacter,FormatFlags=StringFormatFlags.NoWrap})
{
text.ScaleTransform(scale,scale);text.TextRenderingHint=System.Drawing.Text.TextRenderingHint.AntiAlias;text.TextContrast=1;
text.DrawString(value??"",font,brush,new RectangleF(0,0,w,h),fmt);}
var state=g.Save();
g.InterpolationMode=InterpolationMode.HighQualityBicubic;g.PixelOffsetMode=PixelOffsetMode.Half;
g.DrawImage(glyphs,new Rectangle(x,y,w,h),0,0,w*scale,h*scale,GraphicsUnit.Pixel);g.Restore(state);}}
Bitmap Content(){
var b=new Bitmap(IW,IH,System.Drawing.Imaging.PixelFormat.Format32bppPArgb);
using(var g=Graphics.FromImage(b)){
g.ScaleTransform(IW/(float)W,IH/(float)H);
g.SmoothingMode=SmoothingMode.AntiAlias;g.TextRenderingHint=System.Drawing.Text.TextRenderingHint.AntiAliasGridFit;
if(mode==Wide){
if(art==null||!artOn||session!=0||music==""){
    Box(g,14,12,56,56,8,Pc(Dye.Tile));
    IslandMark(g,session!=0?"\uE916":"\uE8D6",42,40,22,Pc(Dye.Symbol));
}else ScreenImage(g,panelCover??art,new Rectangle(14,12,56,56),8);
FooterIcons(g);
Label(g,headline,83,10,151,23,16,Pc(Dye.Head),true);
Label(g,detail,83,32,151,19,13,Pc(Dye.Detail));
}else if(mode==Sound){
Label(g,muted?(lang==0?"Off":T("Mute")):volume+"%",235,0,45,36,13,Pc(Dye.Head),true,true);
}else if(headline==T("Microphone muted")||headline==T("Microphone on")){IslandMark(g,headline==T("Microphone muted")?"\uEC54":"\uE720",78,17,17,Pc(Dye.Symbol));Label(g,headline,99,0,197,34,14,Pc(Dye.Head),true);}
else if(headline.StartsWith(T("New notification")+" · ")){
    string title=headline.Substring(T("New notification").Length+3);
    Bitmap logo;
    if(logos.TryGetValue(title,out logo)&&logo!=null)ScreenImage(g,logo,new Rectangle(66,7,20,20),5);
    else{
        var app=apps.FirstOrDefault(e=>String.Equals(title,e.label,StringComparison.OrdinalIgnoreCase));
        var icon=app==null?null:VisibleIcon(app);
        if(icon!=null)g.DrawIcon(icon,new Rectangle(66,7,20,20));
        else IslandMark(g,"\uEA8F",76,17,15,Pc(Dye.Symbol));
    }
    Label(g,title,96,0,193,34,14,Pc(Dye.Head),true);
}
else Label(g,headline,60,0,238,34,14,Pc(Dye.Head),true,true);}
return b;}
void Step(){
double now=clock.Elapsed.TotalSeconds,dt=Math.Min(.065,Math.Max(.001,now-last));last=now;
if(sliding){
float u=Clamp((float)((now-start)/duration));
float t=mode==Gone?Smooth(u):1-(1-u)*(1-u)*(1-u);
widthNow=Lerp(w0,mode==Wide?W:mode==Sound?224:mode==Tiny?254:96,t);
heightNow=Lerp(h0,mode==Wide?H:mode==Sound?36:mode==Tiny?34:12,t);
openNow=Lerp(o0,mode==Wide?1:0,t);
alphaNow=Lerp(a0,mode==Gone?0:1,mode==Gone?Smooth(u):Smooth(Clamp(u*1.65f)));
sliding=u<1;
if(!sliding&&mode==Gone){
ticker.Stop();Hide();if(content!=null){content.Dispose();content=null;}if(previous!=null){previous.Dispose();previous=null;}blend=1;return;}}
blend=Math.Min(1,blend+(float)dt/(mode==Wide?.155f:.12f));
if(blend>=1&&previous!=null){previous.Dispose();previous=null;}
float v=Math.Max(0,volume);volumeNow=Ease(volumeNow,v,dt,adjusting?.031:.075);
if(Math.Abs(v-volumeNow)<.13f)volumeNow=v;
pressNow=Ease(pressNow,0,dt,.075);bool busy=pressNow>.01f||sliding||blend<1||volumeNow!=v;
for(int j=0;j<hoverMix.Length;j++){float goal=over==j?1:0;hoverMix[j]=Ease(hoverMix[j],goal,dt,.052);busy|=hoverMix[j]!=goal;}
PaintIsland();
if(!busy&&mode==Wide&&playing&&lengthSec>0)ticker.Interval=110;
else if(!busy)ticker.Stop();}
void Layer(Graphics g,Bitmap b,float alpha,float y){
if(b==null||alpha<.004f)return;
if(alpha>.999f&&Math.Abs(y)<.1f){if(b.Width==IW&&b.Height==IH){
    var state=g.Save();
    g.ResetTransform();g.DrawImageUnscaled(b,0,0);
    g.Restore(state);
}else g.DrawImage(b,new Rectangle(0,0,W,H),0,0,b.Width,b.Height,GraphicsUnit.Pixel);
return;}
using(var ia=new System.Drawing.Imaging.ImageAttributes()){
var mat=new System.Drawing.Imaging.ColorMatrix();mat.Matrix33=alpha;ia.SetColorMatrix(mat);
g.DrawImage(b,new Rectangle(0,(int)Math.Round(y),W,H),0,0,b.Width,b.Height,GraphicsUnit.Pixel,ia);}}
void PaintIsland(){
float x=(W-widthNow)/2+.5f,y=.5f,w=widthNow-1,h=heightNow-1;
using(var g=Graphics.FromImage(surface)){
g.Clear(Color.Transparent);g.SmoothingMode=SmoothingMode.AntiAlias;
g.ScaleTransform(IW/(float)W,IH/(float)H);g.InterpolationMode=InterpolationMode.HighQualityBicubic;using(var path=Outline(x,y,w,h,Lerp(17,20,openNow)))
using(var bg=new SolidBrush(Pc(Dye.Island)))
using(var rim=new Pen(Color.FromArgb(20,Pc(Dye.Rim)),1)){
g.FillPath(bg,path);g.DrawPath(rim,path);g.SetClip(path);
float f=Smooth(Clamp((blend-.23f)/.77f));
float outFade=1-Smooth(Clamp(blend/.43f));
float visibility=mode==Gone?Smooth(Clamp((alphaNow-.84f)/.16f)):1;
if(previous!=null&&outFade>0)Layer(g,previous,outFade*visibility,-4*(1-outFade));
if(mode==Wide)f*=Smooth(Clamp((widthNow-277)/63));
else f*=Smooth(Clamp((widthNow-163)/55));
Layer(g,content,f*visibility,4*(1-f));
if(openNow>.01f){ControlsRow(g,openNow*visibility);ExtrasRow(g,openNow*visibility);if(pressNow>.01f)using(var flash=new SolidBrush(Color.FromArgb((int)(42*pressNow),Pc(Dye.IslandHover))))g.FillEllipse(flash,hitX-15,hitY-15,30,30);}
if(mode==Sound){Speaker(g,88,18,f*visibility);Slider(g,108,18,121,f*visibility);}}}
var pos=new Point((F.Screen.PrimaryScreen.Bounds.Width-IW)/2,8-(int)Math.Round((1-alphaNow)*7));
var size=new Size(IW,IH);var origin=Point.Empty;uint opacity=0x01000000u|((uint)(alphaNow*249*islandAlpha/100)<<16);
if(!UpdateLayeredWindow(Handle,IntPtr.Zero,ref pos,ref size,dc,ref origin,0,ref opacity,2)){
Log("Island draw "+Marshal.GetLastWin32Error());ticker.Stop();Hide();mode=Gone;}}
void ControlsRow(Graphics g,float t){
int alpha=(int)(255*Smooth(Clamp((t-.72f)/.28f)));
if(alpha==0)return;
for(int j=0;j<3;j++){
var state=g.Save();g.TranslateTransform(254+j*37,30);
Color normal=j==1?Pc(Dye.IslandPlay):Pc(Dye.IslandSkip);
using(var ink=new SolidBrush(Color.FromArgb(alpha,Blend(normal,Pc(Dye.IslandHover),hoverMix[j])))){
if(j==1)using(var circle=new SolidBrush(Color.FromArgb((int)(alpha*.115f),normal)))g.FillEllipse(circle,-16,-16,32,32);
if(hoverMix[j]>.01f)using(var halo=new SolidBrush(Color.FromArgb((int)(alpha*.15f*hoverMix[j]),Pc(Dye.IslandHover))))g.FillEllipse(halo,-15,-15,30,30);
if(j==1){if(playing){RoundBar(g,ink,-3.3f,14,3.8f);RoundBar(g,ink,3.3f,14,3.8f);}else PlayShape(g,ink,0,.8f);}
else{if(j==0)g.ScaleTransform(-1,1);PlayShape(g,ink,-2.5f,.62f);RoundBar(g,ink,5.7f,12.5f,2.4f);}}
g.Restore(state);}
}
void Speaker(Graphics g,int x,int y,float opacity){
Color c=Color.FromArgb((int)(opacity*255),Blend(Pc(Dye.Sound),Pc(Dye.IslandHover),hoverMix[3]));
SpeakerOutline(g,x,y,c,muted||volume<=0,volume>42);}
void Slider(Graphics g,int x,int y,int width,float opacity){
int a=(int)(opacity*255);
using(var p=new Pen(Color.FromArgb(a,Pc(Dye.Track)),3))using(var v=new Pen(Color.FromArgb(a,muted?Pc(Dye.Silence):Pc(Dye.Level)),3)){
p.StartCap=p.EndCap=v.StartCap=v.EndCap=LineCap.Round;g.DrawLine(p,x,y,x+width,y);
float end=x+Math.Max(0,volumeNow)*width/100;
if(end>x)g.DrawLine(v,x,y,end,y);
float r=adjusting?5f:2.5f+1.5f*hoverMix[4];if(r>.1f)using(var brush=new SolidBrush(Color.FromArgb(a,Pc(Dye.Thumb))))g.FillEllipse(brush,end-r,y-r,2*r,2*r);}}
protected override void OnPaintBackground(F.PaintEventArgs e){if(hud)base.OnPaintBackground(e);}
protected override void OnPaint(F.PaintEventArgs e){
}
void SetAudio(int x){
int value=Math.Max(0,Math.Min(100,(int)Math.Round((x-43)*100.0/294)));
if(nativePlayer||value!=volume)PlayerVolume(value);RunFrames();}
protected override void OnMouseMove(F.MouseEventArgs e){
if(hud||!expand)return;
int x=LogicalX(e.X),y=LogicalY(e.Y);if(seeking>=0){seeking=Ratio(x);RunFrames();return;}if(adjusting){SetAudio(x);return;}
int hit=y>=102?(x<204?-1:5+Math.Min(3,(x-204)/35)):y>=74?(x<38?3:4):y>=51||x<236?-1:Math.Min(2,(x-236)/37);
if(hit!=over){over=hit;RunFrames();}}
protected override void OnMouseLeave(EventArgs e){if(!hud&&over!=-1){over=-1;RunFrames();}}
protected override void OnMouseCaptureChanged(EventArgs e){if(!Capture)seeking=-1;if(!hud&&!Capture&&adjusting){adjusting=false;CommitVolume();RunFrames();}}
protected override void OnMouseUp(F.MouseEventArgs e){if(seeking>=0){float amount=seeking;seeking=-1;Capture=false;Seek(amount);RunFrames();}if(adjusting){SetAudio(LogicalX(e.X));adjusting=false;CommitVolume();Capture=false;RunFrames();}}
protected override void OnMouseDown(F.MouseEventArgs e){
if(hud||alphaNow<.5f)return;
if(e.Button==F.MouseButtons.Right){tray.ContextMenuStrip.Show(F.Cursor.Position);return;}
if(e.Button!=F.MouseButtons.Left)return;
if(!expand){OpenHub(false);return;}
if(openNow<.69f)return;
int x=hitX=LogicalX(e.X),y=hitY=LogicalY(e.Y);pressNow=1;
if(y<51||(x<75&&y<74)){if(x>=236)ControlTrack(Math.Min(2,(x-236)/37)-1);else if(session!=0)PauseTimer();else OpenDeck();}
else if(y<74){if(lengthSec>0&&music!=""){Capture=true;seeking=Ratio(x);}}
else if(y<102){if(x<38)PlayerVolume(-1);else{adjusting=true;Capture=true;SetAudio(x);}}
else if(x>=204){if(x<240)AudioMenu();else if(x<275)OpenDeck(2);else if(x<310)Shortcut(11);else if(session!=0)Session(0);}
RunFrames();}
protected override void OnMouseWheel(F.MouseEventArgs e){if(!hud){if(nativePlayer&&nativeLevel<0)return;if(expand)PlayerVolume(Math.Max(0,Math.Min(100,volume+2*Math.Sign(e.Delta))));else Audio(2*Math.Sign(e.Delta));RunFrames();}}
}
static Badge island,hud;
static bool overIsland;static DateTime hoverUntil;static int poll;
static F.Timer edgeWatch;
static void ShowIsland(DateTime now){
if(overIsland)island.Display(session!=0?(T(focus?"Focus":"Break")+"   ")+CountTime():string.IsNullOrEmpty(music)?DateTime.Now.ToString("HH:mm"):music,session!=0?(T(timerSeconds>0?"Paused":"In progress")):(islandLyrics&&playing?Lyric():null)??(string.IsNullOrEmpty(artist)?LocalDate():artist),-1,true);
else if(volumeUntil>now)island.Display(muted?T("Muted"):T("Volume")+"     "+volume+"%",null,volume,false);
else if(noticeUntil>now)island.Display(notice,null,-1,false);
else if(session!=0)island.Display((T(focus?"Focus":"Break")+"  ·  ")+CountTime()+(timerSeconds>0?"   "+T("Paused"):""),null,-1,false);
else if(mediaUntil>now&&playing&&!focus)island.Display(music+(string.IsNullOrEmpty(artist)?"":"   ·   "+artist),null,-1,false);
else island.Dismiss();}
static void Edge(){
if(island==null||island.IsDisposed||game||!islandOn)return;
var now=DateTime.UtcNow;
Point c=F.Cursor.Position;
if(island.Capture||(audioMenu!=null&&!audioMenu.IsDisposed&&audioMenu.Visible)||(c.Y<=7&&Math.Abs(c.X-F.Screen.PrimaryScreen.Bounds.Width/2)<82)||island.ContainsPointer(c))hoverUntil=now.AddMilliseconds(265);
bool next=now<hoverUntil;
if(next!=overIsland){overIsland=next;ShowIsland(now);}}
static void DesktopTick(){
if(raisedBar!=IntPtr.Zero&&(poll%2)==0)RevealBar();HoverTask();var now=DateTime.UtcNow;
if(session!=0&&timerSeconds==0&&finish<=now){bool work=session==1;Session(work?2:0);Notify(work?"Focus complete  ·  Take a break":"Break complete",5);tray.ShowBalloonTip(4500,"Yozakura",notice,F.ToolTipIcon.Info);}
if(island==null){island=new Badge(false);hud=new Badge(true);
edgeWatch=new F.Timer{Interval=45};edgeWatch.Tick+=(o,e)=>Edge();edgeWatch.Start();}
edgeWatch.Enabled=islandOn&&!game&&!cinema;
if(++poll%5==1){
DetectCoverage();
if(overIsland||game||manualHud||settings!=null&&settings.Visible)SampleMachine();
if(!game&&!cinema)Notifications();
if(hidden&&((islandOn&&!focus&&!game&&!cinema)||(deck!=null&&!deck.IsDisposed&&deck.Visible&&deck.page==0))&&now>refreshTime){refreshTime=now.AddSeconds(4);Refresh();}}
IslandSignals(now);if(islandOn&&!game&&!cinema){Audio();
if(previousMusic!=music){if(playing&&music!=""&&!focus)mediaUntil=now.AddSeconds(2.5);previousMusic=music;}
ShowIsland(now);}else{overIsland=false;island.Dismiss();}
if(!cinema&&((game&&overlayOn)||manualHud))hud.Display(MonitorText(),"",-1,false);else hud.Hide();
if(hubForm!=null&&!hubForm.IsDisposed)hubForm.Sync();
if(settings!=null&&settings.Visible&&!settings.IsDisposed&&poll%5==1)settings.Invalidate();}

static Hub hubForm;static string catalog{get{return Path.Combine(dir,"apps.tsv");}}
class Entry{public string label,path,link;public Icon icon;public bool pending;public DateTime retry;public long used;}
static readonly Queue<Entry> iconQueue=new Queue<Entry>();
static bool iconBusy;static long iconStamp;
static Icon VisibleIcon(Entry a){
a.used=++iconStamp;
if(a.icon==null&&!a.pending&&DateTime.UtcNow>=a.retry){
a.pending=true;iconQueue.Enqueue(a);if(!iconBusy)ReadIcons();}
return a.icon??tray.Icon;}
static readonly System.Threading.SemaphoreSlim iconSlots=new System.Threading.SemaphoreSlim(2);
static async void ReadIcons(){
iconBusy=true;
try{
while(iconQueue.Count>0){
var item=iconQueue.Dequeue();
try{
if(!apps.Contains(item)||item.icon!=null)continue;
var copy=new Entry{label=item.label,path=item.path,link=item.link};
if(!iconSlots.Wait(0)){item.retry=DateTime.UtcNow.AddSeconds(3);continue;}
var load=System.Threading.Tasks.Task.Run(()=>{try{AppIcon(copy);}finally{iconSlots.Release();}});
using(var timeout=new System.Threading.CancellationTokenSource()){
if(await System.Threading.Tasks.Task.WhenAny(load,System.Threading.Tasks.Task.Delay(2500,timeout.Token))!=load){
item.retry=DateTime.UtcNow.AddSeconds(30);DisposeLateIcon(load,copy);continue;}
timeout.Cancel();await load;}
if(copy.icon==null){item.retry=DateTime.UtcNow.AddSeconds(30);continue;}
if(!apps.Contains(item)||item.icon!=null){copy.icon.Dispose();continue;}
item.icon=copy.icon;
if(apps.Count(x=>x.icon!=null)>96){
var victim=apps.Where(x=>x!=item&&x.icon!=null).OrderBy(x=>x.used).First();
victim.icon.Dispose();victim.icon=null;}
if(hubForm!=null&&!hubForm.IsDisposed&&hubForm.Visible)hubForm.Invalidate();
}catch(Exception e){Log("Icon "+e.GetType().Name);}
finally{item.pending=false;}
}
}finally{iconBusy=false;}}
static async void DisposeLateIcon(System.Threading.Tasks.Task load,Entry copy){
try{await load;}catch{}finally{if(copy.icon!=null)copy.icon.Dispose();}}
static List<Entry> apps=new List<Entry>();
static DateTime indexAt;static bool scanning;
static string ShellPath(Entry item){return item.link??(@"shell:AppsFolder\"+item.path);}
static void Links(string folder,List<Entry> found,HashSet<string> known){
try{foreach(var file in Directory.GetFiles(folder,"*.lnk")){
string name=Path.GetFileNameWithoutExtension(file);
if(name.StartsWith("Uninstall",StringComparison.OrdinalIgnoreCase)||name.StartsWith("Odinstaluj",StringComparison.OrdinalIgnoreCase))continue;
if(known.Add(name))found.Add(new Entry{label=name,path=file,link=file});
else{
var entry=found.FirstOrDefault(x=>x.label.Equals(name,StringComparison.OrdinalIgnoreCase)&&x.link==null&&Path.IsPathRooted(x.path));
if(entry!=null)entry.link=file;}}
foreach(string sub in Directory.GetDirectories(folder))if((File.GetAttributes(sub)&FileAttributes.ReparsePoint)==0)Links(sub,found,known);}
catch(IOException){}catch(UnauthorizedAccessException){}}
static List<Entry> DiscoverApps(){
var found=new List<Entry>();
object shell=null,folder=null,items=null;
try{shell=Activator.CreateInstance(System.Type.GetTypeFromProgID("Shell.Application"));
folder=((dynamic)shell).NameSpace("shell:AppsFolder");items=((dynamic)folder).Items();
foreach(dynamic item in (dynamic)items){
try{string name=item.Name,path=item.Path;
if(String.IsNullOrWhiteSpace(name)||String.IsNullOrWhiteSpace(path)||name.StartsWith("Uninstall",StringComparison.OrdinalIgnoreCase))continue;
found.Add(new Entry{label=name,path=path});}catch{}finally{if(item!=null)Marshal.ReleaseComObject((object)item);}}}
catch{}finally{foreach(var obj in new[]{items,folder,shell})if(obj!=null&&Marshal.IsComObject(obj))Marshal.ReleaseComObject(obj);}
if(found.Count==0)found=CachedApps();
var known=new HashSet<string>(found.Select(a=>a.label),StringComparer.CurrentCultureIgnoreCase);
foreach(var f in new[]{Environment.SpecialFolder.Programs,Environment.SpecialFolder.CommonPrograms})Links(Environment.GetFolderPath(f),found,known);
return found.OrderBy(a=>a.label).ToList();}
static System.Threading.Tasks.Task<List<Entry>> discoverTask;
static async System.Threading.Tasks.Task<List<Entry>> ScanApps(){
var task=discoverTask;
if(task==null)task=discoverTask=System.Threading.Tasks.Task.Run(()=>DiscoverApps());
using(var timeout=new System.Threading.CancellationTokenSource()){
if(await System.Threading.Tasks.Task.WhenAny(task,System.Threading.Tasks.Task.Delay(5000,timeout.Token))!=task){
if(apps.Count>0)throw new TimeoutException();
return await System.Threading.Tasks.Task.Run(()=>CachedApps());}
timeout.Cancel();discoverTask=null;return await task;}}
static List<Entry> CachedApps(){
var cached=new List<Entry>();
if(File.Exists(catalog))foreach(var line in File.ReadAllLines(catalog)){var a=line.Split('\t');if(a.Length==2)cached.Add(new Entry{label=a[0],path=a[1]});}
return cached;}
static async void PrepareMenu(){
if(scanning||apps.Count!=0)return;
scanning=true;
try{
var initial=await ScanApps();
apps=initial;
if(hubForm==null||hubForm.IsDisposed)hubForm=new Hub();
hubForm.Reload();
await hubForm.Prime();if(!hubForm.IsDisposed&&!hubForm.Visible&&(deck==null||deck.IsDisposed)){using(var popup=new ControlDeck(0,true))using(var bmp=new Bitmap(popup.Width,popup.Height))popup.DrawToBitmap(bmp,popup.ClientRectangle);}
}catch(Exception e){Log("Menu preparation "+e.GetType().Name);}
finally{scanning=false;indexAt=DateTime.UtcNow.AddSeconds(3);}}
static async void RefreshAfterOpen(){
if(scanning||DateTime.UtcNow<indexAt)return;
await System.Threading.Tasks.Task.Delay(225);
RefreshCatalog();}
static void Catalog(){
if(apps.Count==0)apps=DiscoverApps();
else RefreshCatalog(true);}
static async void RefreshCatalog(bool now=false){
if(scanning||(!now&&DateTime.UtcNow<indexAt))return;
scanning=true;
try{var fresh=await ScanApps();
if(fresh.Count==0||fresh.Count==apps.Count&&fresh.Zip(apps,(x,y)=>x.path==y.path&&x.label==y.label&&x.link==y.link).All(x=>x))return;
var old=apps;foreach(var e in fresh){var existing=old.FirstOrDefault(x=>x.path==e.path&&x.link==e.link);if(existing!=null){e.icon=existing.icon;existing.icon=null;e.used=existing.used;}}apps=fresh;
if(hubForm!=null&&!hubForm.IsDisposed)hubForm.Reload();
foreach(var a in old)if(a.icon!=null)a.icon.Dispose();}
catch(Exception e){Log("Catalog refresh "+e.GetType().Name);}
finally{scanning=false;indexAt=DateTime.UtcNow.AddSeconds(4);}}
[StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)]struct FileInfoShell{public IntPtr h;public int index;public uint attributes;[MarshalAs(UnmanagedType.ByValTStr,SizeConst=260)]public string name;[MarshalAs(UnmanagedType.ByValTStr,SizeConst=80)]public string kind;}
[DllImport("shell32.dll",CharSet=CharSet.Unicode)]static extern int SHParseDisplayName(string name,IntPtr ctx,out IntPtr pidl,uint attr,IntPtr attrs);
[DllImport("shell32.dll",CharSet=CharSet.Unicode)]static extern IntPtr SHGetFileInfo(IntPtr pidl,uint flags,out FileInfoShell info,uint size,uint op);

[DllImport("user32.dll")]static extern bool DestroyIcon(IntPtr h);
static Icon AppIcon(Entry entry){
if(entry.icon!=null)return entry.icon;IntPtr pidl=IntPtr.Zero;
try{FileInfoShell info;
if(!String.IsNullOrEmpty(entry.link)&&entry.path!=entry.link){try{if(Path.IsPathRooted(entry.path)&&File.Exists(entry.path)){entry.icon=Icon.ExtractAssociatedIcon(entry.path);if(entry.icon!=null)return entry.icon;}}catch{}}
if(SHParseDisplayName(ShellPath(entry),IntPtr.Zero,out pidl,0,IntPtr.Zero)==0){
SHGetFileInfo(pidl,0,out info,(uint)Marshal.SizeOf(typeof(FileInfoShell)),0x108);
if(info.h!=IntPtr.Zero){try{entry.icon=(Icon)Icon.FromHandle(info.h).Clone();}finally{DestroyIcon(info.h);}}}}
catch{}finally{if(pidl!=IntPtr.Zero)Marshal.FreeCoTaskMem(pidl);}return entry.icon;}
static string[] top={"Firefox","Spotifast","Discord","Steam","Telegram","Notepad","Calculator","Settings"};
[DllImport("user32.dll",CharSet=CharSet.Unicode,EntryPoint="SendMessageTimeoutW")]static extern IntPtr Cue(IntPtr h,int m,IntPtr w,string t,int a,int b,out IntPtr res);
[StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)]
struct ExecuteInfo{public int size,mask;public IntPtr window,verb,file,args,directory;public int show;public IntPtr instance,pidl,cls,key;public int hotkey;public IntPtr icon,process;}
[DllImport("shell32.dll",CharSet=CharSet.Unicode,SetLastError=true)]static extern bool ShellExecuteEx(ref ExecuteInfo e);
static void OpenHub(bool center,bool direct=false){if(hubForm!=null&&!hubForm.IsDisposed&&hubForm.Visible&&!hubForm.motion.exiting){if(center!=hubForm.centered||(center||direct)!=hubForm.searchMode){hubForm.Open(center,direct);return;}hubForm.Dismiss();return;}if(apps.Count==0)PrepareMenu();else RefreshAfterOpen();if(hubForm==null||hubForm.IsDisposed)hubForm=new Hub();hubForm.Open(center,direct);}
}

partial class Sakura {
static int islandWidth=100,islandHeight=100,islandAlpha=100;
static bool islandLyrics=true,islandWave=true,islandEvents=true;
static string IslandFile{get{return Path.Combine(dir,"island.txt");}}
static void IslandOptions(bool write){
try{
if(write){SaveLines(IslandFile,new[]{islandWidth.ToString(),islandHeight.ToString(),islandAlpha.ToString(),islandLyrics.ToString(),islandWave.ToString(),islandEvents.ToString()});return;}
if(!File.Exists(IslandFile))return;
var v=File.ReadAllLines(IslandFile);if(v.Length!=6)return;
int w=int.Parse(v[0]),h=int.Parse(v[1]),a=int.Parse(v[2]);
if(w<90||w>130||h<90||h>130||a<45||a>100)return;
islandWidth=w;islandHeight=h;islandAlpha=a;islandLyrics=bool.Parse(v[3]);islandWave=bool.Parse(v[4]);islandEvents=bool.Parse(v[5]);
}catch{Log("Island settings unavailable");}}
[ComImport,Guid("0BD7A1BE-7A1A-44DB-8397-CC5392387B5E"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface Outputs{void Count(out uint count);void Item(uint index,out Device device);}
[StructLayout(LayoutKind.Sequential)]struct AudioKey{public Guid fmt;public uint id;}
[StructLayout(LayoutKind.Explicit,Size=24)]struct AudioValue{[FieldOffset(0)]public ushort vt;[FieldOffset(8)]public IntPtr data;}
[DllImport("ole32.dll")]static extern int PropVariantClear(ref AudioValue value);
[ComImport,Guid("886D8EEB-8CF2-4446-8D02-CDBA1DBDCF99"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface PropertyBag{void Count();void Key();void Get(ref AudioKey key,out AudioValue v);}
[ComImport,Guid("F8679F50-850A-41CF-9C72-430F290290C8"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface AudioPolicy{void A();void B();void C();void D();void E();void F();void G();void H();void I();void J();void SetDefault([MarshalAs(UnmanagedType.LPWStr)]string id,int role);}
static Devices MM(){return (Devices)Activator.CreateInstance(System.Type.GetTypeFromCLSID(new Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")));}
static string DeviceTitle(Device dev){
PropertyBag bag=null;AudioValue value=new AudioValue();
try{dev.Properties(0,out bag);var key=new AudioKey{fmt=new Guid("A45C254E-DF1C-4EFD-8020-67D146A850E0"),id=14};
bag.Get(ref key,out value);return value.vt==31?Marshal.PtrToStringUni(value.data):null;}
catch{return null;}finally{PropVariantClear(ref value);FreeCom(bag);}}
static Dictionary<string,string> OutputList(){
var result=new Dictionary<string,string>();Devices mm=null;Outputs list=null;
try{mm=MM();mm.Enumerate(0,1,out list);uint count;list.Count(out count);
for(uint i=0;i<count;i++){Device dev=null;try{list.Item(i,out dev);string id;dev.Id(out id);result[id]=DeviceTitle(dev)??T("Audio output")+" "+(i+1);}finally{FreeCom(dev);}}}
catch(Exception ex){Log("Output list "+ex.GetType().Name);}finally{FreeCom(list);FreeCom(mm);}return result;}
static void ChooseAudio(string id){
if(id==outputId)return;
AudioPolicy policy=null;
try{policy=(AudioPolicy)Activator.CreateInstance(System.Type.GetTypeFromCLSID(new Guid("870AF99C-171D-4F9E-AF0D-E63DF40C2BC9")));
policy.SetDefault(id,1);policy.SetDefault(id,0);CheckOutput(true);}
catch{Notify("Audio switch unavailable");}finally{FreeCom(policy);}}
static void SpeakerOutline(Graphics g,int x,int y,Color ink,bool off,bool loud){
var state=g.Save();g.SmoothingMode=SmoothingMode.AntiAlias;g.TranslateTransform(x,y);
using(var p=new Pen(ink,1.45f)){
p.LineJoin=LineJoin.Round;p.StartCap=p.EndCap=LineCap.Round;
g.DrawPolygon(p,new PointF[]{new PointF(-8,-2.5f),new PointF(-5,-2.5f),new PointF(-1,-6),new PointF(-1,6),new PointF(-5,2.5f),new PointF(-8,2.5f)});
if(off){g.DrawLine(p,3,-2,7,2);g.DrawLine(p,3,2,7,-2);}
else{g.DrawArc(p,-4,-4,8,8,-39,78);if(loud)g.DrawArc(p,-7.5f,-7.5f,15,15,-42,84);}}
g.Restore(state);}
class OutputInk:MenuInk{
protected override void OnRenderMenuItemBackground(F.ToolStripItemRenderEventArgs e){
e.Graphics.SmoothingMode=SmoothingMode.AntiAlias;
if(e.Item.Selected)Box(e.Graphics,6,2,e.Item.Width-12,e.Item.Height-4,6,Pc(Dye.Tile));}
protected override void OnRenderItemText(F.ToolStripItemTextRenderEventArgs e){
var item=(F.ToolStripMenuItem)e.Item;
var g=e.Graphics;int w=item.Width,h=item.Height;
string name=item.Text,detail="";
int pos=name.IndexOf(" (",StringComparison.Ordinal);
if(pos>0&&name.EndsWith(")")){detail=name.Substring(pos+2,name.Length-pos-3);name=name.Substring(0,pos);}
Color symbol=item.Checked?Pc(Dye.Level):Pc(Dye.Symbol);
if(name.IndexOf("head",StringComparison.OrdinalIgnoreCase)>=0||name.IndexOf("casque",StringComparison.OrdinalIgnoreCase)>=0||name.IndexOf("słuch",StringComparison.OrdinalIgnoreCase)>=0)
    Mark(g,"\uE7F6",27,h/2,17,symbol);
else SpeakerOutline(g,27,h/2,symbol,false,true);
Write(g,name,50,detail==""?0:5,w-92,detail==""?h:23,14,item.Checked?Pc(Dye.Level):Pc(Dye.Head),item.Checked);
if(detail!="")Write(g,detail,50,26,w-92,21,12,Pc(Dye.Detail));
if(item.Checked)Mark(g,"\uE73E",w-24,h/2,15,Pc(Dye.Level));
}}
static F.ContextMenuStrip audioMenu;
static void AudioMenu(){
// WinForms still needs the handle after Closed. Keep the menu for the lifetime of the island.
if(audioMenu==null||audioMenu.IsDisposed){
audioMenu=new F.ContextMenuStrip{Renderer=new OutputInk(),ShowImageMargin=false,ShowCheckMargin=false,ShowItemToolTips=true,Padding=new F.Padding(2,5,2,5)};
audioMenu.Closed+=(s,e)=>{hoverUntil=DateTime.UtcNow.AddMilliseconds(850);};}
var menu=audioMenu;
if(menu.Visible){menu.Close();return;}
menu.MinimumSize=new Size(Math.Max(356,island.Width),0);
menu.BackColor=Pc(Dye.Island);
while(menu.Items.Count>0)menu.Items[0].Dispose();
foreach(var p in OutputList()){string id=p.Key;var entry=TrayEntry(menu,p.Value,"\uE767",()=>ChooseAudio(id));entry.Text=p.Value;entry.ToolTipText=p.Value;entry.Checked=id==outputId;entry.Size=new Size(Math.Max(350,island.Width-6),54);}
if(menu.Items.Count==0){Notify("Audio switch unavailable");return;}
var anchor=new Point(island.Left+island.Width/2,island.Bottom+6);
menu.Show(new Point(anchor.X-menu.GetPreferredSize(Size.Empty).Width/2,anchor.Y));}
static bool? MicMuted(){
Devices mm=null;Device dev=null;object o=null;
try{mm=MM();mm.Default(1,1,out dev);Guid id=typeof(Endpoint).GUID;dev.Activate(ref id,23,IntPtr.Zero,out o);bool m;((Endpoint)o).IsMute(out m);return m;}
catch{return null;}finally{FreeCom(o);FreeCom(dev);FreeCom(mm);}}
static DateTime checkAudio,checkWireless;
static bool? micState;
static string seenOutput,seenWifi;
static bool wirelessBusy;
static HashSet<string> linked,low=new HashSet<string>();
static readonly Queue<string> messages=new Queue<string>();
static bool AllowEvents{get{return islandOn&&notifyOn&&islandEvents&&!game&&!cinema&&!focus;}}
static void Signal(string text){if(AllowEvents&&messages.Count<6&&!messages.Contains(text))messages.Enqueue(text);}
static FileSystemWatcher downloads;
static void WatchDownloads(){
if(downloads!=null)return;
try{
var folder=Microsoft.Win32.Registry.GetValue(@"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders","{374DE290-123F-4565-9164-39C4925E467B}",null) as string;
if(String.IsNullOrEmpty(folder))folder=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile),"Downloads");
if(!Directory.Exists(folder))return;
var handle=island.Handle;downloads=new FileSystemWatcher(folder){NotifyFilter=NotifyFilters.FileName,SynchronizingObject=island};
downloads.Renamed+=(s,e)=>{
if(!AllowEvents||!PartialFile(e.OldName)||PartialFile(e.Name)||!File.Exists(e.FullPath))return;
Signal(T("Download complete")+" · "+e.Name);};
downloads.EnableRaisingEvents=true;
}catch{if(downloads!=null)downloads.Dispose();downloads=null;}}
static bool PartialFile(string file){return new[]{".crdownload",".part",".download",".opdownload"}.Contains(Path.GetExtension(file).ToLowerInvariant());}
static void IslandSignals(DateTime now){
if(islandOn&&notifyOn&&!game&&!cinema&&!focus){if(messages.Count>0&&noticeUntil<now&&!overIsland&&volumeUntil<now)Notify(messages.Dequeue(),3);}else messages.Clear();
if(!AllowEvents){if(downloads!=null){downloads.Dispose();downloads=null;}return;}
if(now>=checkAudio){
checkAudio=now.AddMilliseconds(950);
bool? m=MicMuted();if(m.HasValue&&micState.HasValue&&micState!=m)Signal(T(m.Value?"Microphone muted":"Microphone on"));micState=m;
if(seenOutput!=outputId){
if(seenOutput!=null||outputKnown){string name;Signal(outputId!=null&&OutputList().TryGetValue(outputId,out name)?name:T("Audio disconnected"));}
seenOutput=outputId;}outputKnown=true;}
if(now>=checkWireless&&!wirelessBusy){checkWireless=now.AddSeconds(12);WatchDownloads();WirelessEvents();}}
static bool outputKnown;
static async void WirelessEvents(){
wirelessBusy=true;
try{
try{
var p=Windows.Networking.Connectivity.NetworkInformation.GetConnectionProfiles().FirstOrDefault(x=>x.IsWlanConnectionProfile&&x.GetNetworkConnectivityLevel()!=Windows.Networking.Connectivity.NetworkConnectivityLevel.None);
string wifi=p==null?"":p.ProfileName;
if(seenWifi!=null&&wifi!=seenWifi)Signal(wifi==""?T("Wi-Fi disconnected"):"Wi-Fi · "+wifi);
seenWifi=wifi;}catch{}
const string connected="System.Devices.Aep.IsConnected",battery="{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2";
var current=new HashSet<string>();var depleted=new HashSet<string>();
foreach(string filter in new[]{Windows.Devices.Bluetooth.BluetoothDevice.GetDeviceSelectorFromPairingState(true),Windows.Devices.Bluetooth.BluetoothLEDevice.GetDeviceSelectorFromPairingState(true)}){
var list=await WaitOp(Windows.Devices.Enumeration.DeviceInformation.FindAllAsync(filter,new[]{connected,battery},Windows.Devices.Enumeration.DeviceInformationKind.AssociationEndpoint));
foreach(var d in list){
object value;if(!d.Properties.TryGetValue(connected,out value)||!true.Equals(value)||string.IsNullOrWhiteSpace(d.Name))continue;
current.Add(d.Name);int pct;
if(d.Properties.TryGetValue(battery,out value)&&int.TryParse(Convert.ToString(value),out pct)&&pct>=0&&pct<=20&&depleted.Add(d.Name)&&!low.Contains(d.Name))Signal(d.Name+" · "+T("Low battery")+" "+pct+"%");}}
if(linked!=null){foreach(var n in current.Except(linked))Signal(T("Connected")+" · "+n);foreach(var n in linked.Except(current))Signal(T("Disconnected")+" · "+n);}
linked=current;low=depleted;
}catch{checkWireless=DateTime.UtcNow.AddMinutes(1);}finally{wirelessBusy=false;}}
}
