using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Drawing;
using System.Linq;
using System.Collections.Generic;
using System.Drawing.Drawing2D;
using F=System.Windows.Forms;
using Clip=Windows.ApplicationModel.DataTransfer.Clipboard;
using Windows.Devices.Radios;
using Windows.Devices.WiFi;
using Windows.Devices.Enumeration;
using Windows.Devices.Bluetooth;
partial class Sakura {
static ControlDeck deck;
static bool cinema;
static double lengthSec,positionSec;static DateTime synced;
static double Elapsed{get{return Math.Max(0,Math.Min(lengthSec,positionSec+(playing?(DateTime.UtcNow-synced).TotalSeconds:0)));}}
static double Fraction{get{return lengthSec>0?Elapsed/lengthSec:0;}}
static string DurationText(double seconds){int s=(int)seconds;return (s/60)+":"+(s%60).ToString("00");}
static async void Seek(double t){
try{if(spot!=null&&lengthSec>0&&spot.GetPlaybackInfo().Controls.IsPlaybackPositionEnabled){
double pos=lengthSec*Math.Max(0,Math.Min(.9999,t));
if(await WaitOp(spot.TryChangePlaybackPositionAsync(TimeSpan.FromSeconds(pos).Ticks))){positionSec=pos;synced=DateTime.UtcNow;progress=Fraction;Draw();return;}}}catch{}
Notify("Seeking unavailable for this track");}
static void Launch(string path){try{System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(path){UseShellExecute=true});}catch{Notify("Unavailable on this device");}}
static void Listen(){if(playerName=="Spotify"){Launch("spotify:");return;}string app=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),@"Programs\Spotifast\spotifast.exe");if(File.Exists(app))Launch(app);else Notify("Spotifast not found");}
static void Cinema(){cinema=!cinema;WidgetVisibility();if(cinema){overIsland=false;if(island!=null)island.Dismiss();}else Notify("Widgets restored",2);}
static void OpenDeck(int page=0){
try{if(deck!=null&&!deck.IsDisposed){if(deck.page==page&&!deck.motion.exiting){deck.Dismiss();return;}if(deck.page!=page)deck.Switch(page);if(deck.motion.exiting||!deck.Visible)deck.Reopen();return;}
deck=new ControlDeck(page);deck.Reopen();}catch(Exception e){Log("Deck "+e);if(deck!=null)deck.Dispose();}}
static void DeckKeys(){
int[] key={81,66,86,75,85,74};for(int i=0;i<key.Length;i++)if(!RegisterHotKey(widget,20+i,0x4003,(uint)key[i]))shortcuts+=" "+(F.Keys)key[i];
}
static void DeckAction(int id){
if(id==24){Preview();return;}if(id==25){Cinema();return;}
OpenDeck(id==20||id==26?0:id==21||id==28?1:id==22||id==27?2:3);}
[DllImport("user32.dll")]static extern uint GetWindowThreadProcessId(IntPtr h,out uint id);
[DllImport("user32.dll",EntryPoint="GetClassNameW",CharSet=CharSet.Unicode)]static extern int ClassOf(IntPtr h,System.Text.StringBuilder s,int n);
static string WindowClass(IntPtr h){var s=new System.Text.StringBuilder(128);ClassOf(h,s,128);return s.ToString();}
static void Snap(IntPtr h,int slot){
uint id;GetWindowThreadProcessId(h,out id);
if(!IsWindow(h)||h==root||h==task||id==System.Diagnostics.Process.GetCurrentProcess().Id||new[]{"WorkerW","Progman","Shell_TrayWnd","Shell_SecondaryTrayWnd"}.Contains(WindowClass(h))){Notify("Select an app, then press Ctrl + Alt + K");return;}
var r=F.Screen.FromHandle(h).WorkingArea;
int[] left={0,3,1,0,2,4},wide={3,3,4,2,2,2};
if(IsZoomed(h))ShowWindow(h,9);
SetForegroundWindow(h);
if(!SetWindowPos(h,IntPtr.Zero,r.Left+left[slot]*r.Width/6+6,r.Top+6,r.Width*wide[slot]/6-12,r.Height-12,0x14))Notify("Window layout unavailable");}
static void Preview(){
try{var h=GetForegroundWindow();string file=null;
if(WindowClass(h)=="CabinetWClass"){
dynamic shell=Activator.CreateInstance(System.Type.GetTypeFromProgID("Shell.Application"));
foreach(dynamic w in shell.Windows())if((long)w.HWND==h.ToInt64()){dynamic sel=w.Document.SelectedItems();if(sel.Count>0)file=sel.Item(0).Path;break;}}
if(file==null){Notify("Select a file in Explorer first");return;}
PreviewFile(file);}catch{Notify("Preview unavailable");}}
static void PreviewFile(string file){
try{
var fi=new FileInfo(file);if(!fi.Exists||fi.Length>32*1024*1024)throw new IOException();
var f=new F.Form{Text=fi.Name,BackColor=Pc(Dye.Preview),ForeColor=Pc(Dye.PreviewText),StartPosition=F.FormStartPosition.CenterScreen,ClientSize=new Size(780,558),KeyPreview=true,ShowInTaskbar=false};
string ext=fi.Extension.ToLowerInvariant();
if(new[]{".jpg",".jpeg",".png",".gif",".bmp",".ico"}.Contains(ext)){
using(var stream=new FileStream(file,FileMode.Open,FileAccess.Read,FileShare.ReadWrite)){
var src=System.Windows.Media.Imaging.BitmapFrame.Create(stream,System.Windows.Media.Imaging.BitmapCreateOptions.DelayCreation,System.Windows.Media.Imaging.BitmapCacheOption.None);
if((long)src.PixelHeight*src.PixelWidth>50000000)throw new IOException();}
using(var orig=Image.FromFile(file)){var bitmap=new Bitmap(orig);f.Controls.Add(new F.PictureBox{Image=bitmap,SizeMode=F.PictureBoxSizeMode.Zoom,Dock=F.DockStyle.Fill});f.FormClosed+=(s,e)=>bitmap.Dispose();}}
else if(new[]{".txt",".log",".cs",".md",".js",".json",".xml",".csv",".html",".ini",".py",".css",".yaml",".ps1",".lrc"}.Contains(ext)){
char[] a=new char[60000];int n;using(var r=File.OpenText(file))n=r.ReadBlock(a,0,a.Length);
f.Controls.Add(new F.TextBox{Dock=F.DockStyle.Fill,Multiline=true,ReadOnly=true,ScrollBars=F.ScrollBars.Vertical,Text=new string(a,0,n),Font=new Font("Consolas",11),BackColor=Pc(Dye.Preview),ForeColor=Pc(Dye.PreviewText),BorderStyle=F.BorderStyle.None});}
else{f.Dispose();Notify("Text and image files up to 32 MB");return;}
f.KeyDown+=(s,e)=>{if(e.KeyCode==F.Keys.Escape||e.KeyCode==F.Keys.Space){e.SuppressKeyPress=true;f.Close();}};f.Padding=new F.Padding(14);int dark=1;DwmSetWindowAttribute(f.Handle,20,ref dark,4);Bring(f);
}catch{Notify("Preview unavailable for this file");}}
[ComImport,Guid("77AA99A0-1BD6-484F-8BC7-2C654C9A9B6F"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface SessionManager{void A();void B();void Sessions(out SessionList list);}
[ComImport,Guid("E2F5BB11-0570-40CA-ACDD-3AA01277DEE8"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface SessionList{void Count(out int n);void Get(int n,out SessionInfo s);}
[ComImport,Guid("BFB7FF88-7239-4FC9-8FA2-07C950BE9C6D"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface SessionInfo{void State(out int n);void A();void B();void C();void D();void E();void F1();void G();void H();void I();void J();void Pid(out uint p);}
[ComImport,Guid("87CE5498-68D6-44E5-9215-6DA47EF883D8"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface SimpleVolume{void Set(float v,ref Guid g);void Get(out float v);void Mute([MarshalAs(UnmanagedType.Bool)]bool m,ref Guid g);void Muted([MarshalAs(UnmanagedType.Bool)]out bool m);}
class Channel{
public bool active;
public string name;public SimpleVolume control;public int level;public bool muted;
public void Read(){try{float v;control.Get(out v);control.Muted(out muted);level=(int)Math.Round(v*100);}catch{level=-1;}}
public void Change(int x){try{Guid ctx=Guid.Empty;if(x<0)control.Mute(!muted,ref ctx);else control.Set(x/100f,ref ctx);Read();}catch{}}
}
static List<Channel> Mixer(){
var items=new List<Channel>();Devices devices=null;Device dev=null;SessionList list=null;object o=null;
try{devices=(Devices)Activator.CreateInstance(System.Type.GetTypeFromCLSID(new Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")));
devices.Default(0,1,out dev);Guid id=typeof(SessionManager).GUID;dev.Activate(ref id,23,IntPtr.Zero,out o);
((SessionManager)o).Sessions(out list);int n;list.Count(out n);
for(int i=0;i<n;i++){SessionInfo s=null;try{list.Get(i,out s);int state;s.State(out state);if(state==2)continue;
uint pid;s.Pid(out pid);string name="System sounds";if(pid!=0)using(var proc=System.Diagnostics.Process.GetProcessById((int)pid))name=proc.ProcessName;
if(name.Equals("Yozakura",StringComparison.OrdinalIgnoreCase))continue;
var c=new Channel{active=state==1,name=name,control=(SimpleVolume)s};c.Read();items.Add(c);s=null;}catch{}finally{if(s!=null)Marshal.ReleaseComObject(s);}}}
catch(Exception ex){Log("Mix "+ex.Message);}finally{foreach(var obj in new object[]{list,o,dev,devices})if(obj!=null)Marshal.ReleaseComObject(obj);}
return items.OrderBy(c=>c.name).ToList();}
class ControlDeck:F.Form{
static Color rail{get{return palette[(int)Dye.Card]??Pc(Dye.PlayerB);}}
static Color lavender{get{return Pc(Dye.PanelIcon);}}
static Color slate{get{return palette[(int)Dye.Divider]??Pc(Dye.Rule);}}
public PopupMotion motion; Point destination;public void Dismiss(){motion.Leave();}public void Reopen(){motion.Enter(destination);if(page==2)find.Focus();}
public int page;int light=-1;bool readingLight;int queuedLight=-1;DateTime nextMixer;Point monitorPoint;IntPtr targetApp;int over=-1,drag=-1,scroll;double seek=-1;
List<Channel> channels=new List<Channel>();
List<string> clips=new List<string>();int generation;string hint="";
F.TextBox find;F.Timer tick=new F.Timer{Interval=16};
List<Rectangle> zones=new List<Rectangle>();List<Action> clicks=new List<Action>();
static Color tone{get{return Pc(Dye.Accent);}}
static Color secondary{get{return Pc(Dye.PanelMuted);}}
static Color line{get{return Pc(Dye.Rule);}}
static Color dusk{get{return Pc(Dye.Panel);}}
static Color field{get{return Pc(Dye.PanelField);}}
static Color snow{get{return Pc(Dye.PanelText);}}
static Color quiet{get{return Pc(Dye.PanelMuted);}}
public void Recolor(){BackColor=dusk;find.BackColor=field;find.ForeColor=paper;Invalidate(true);}
readonly F.Timer titleClock=new F.Timer{Interval=25};
string lastTitle;int titlePixels;long titleAt;
void TrackTitle(Graphics g,string value){
    const int left=92,width=147;
    if(lastTitle!=value){
        lastTitle=value;titleAt=clock.ElapsedMilliseconds;
        using(var font=new Font("Segoe UI Semibold",15,GraphicsUnit.Pixel))
            titlePixels=Math.Min(2048,4+(int)Math.Ceiling(g.MeasureString(value,font,2048,StringFormat.GenericTypographic).Width));
    }
    int distance=titlePixels-width;
    bool animate=distance>0&&Visible&&playing&&!motion.exiting;
    titleClock.Enabled=animate;
    int offset=0;
    if(animate){
        long cycle=distance*25+3600;
        long ms=(clock.ElapsedMilliseconds-titleAt)%(2*cycle);
        offset=(int)Math.Max(0,Math.Min(distance,((ms>cycle?2*cycle-ms:ms)-1800)/25));
    }
    var state=g.Save();
    g.SetClip(new Rectangle(left,337,width,30),CombineMode.Intersect);
    Write(g,value,left-offset,337,animate?titlePixels:width,30,14,snow,true);
    g.Restore(state);
}
readonly Feedback feedback;
public ControlDeck(int index,bool preview=false){
previewMode=preview;
feedback=new Feedback(this);
titleClock.Tick+=(s,e)=>{if(!Visible||motion.exiting||page!=0||wireless!=0||!playing)titleClock.Stop();else Invalidate(new Rectangle(92,337,147,30));};
Disposed+=(s,e)=>titleClock.Dispose();
targetApp=GetForegroundWindow();DoubleBuffered=true;KeyPreview=true;BackColor=dusk;
StartPosition=F.FormStartPosition.Manual;FormBorderStyle=F.FormBorderStyle.None;ShowInTaskbar=false;TopMost=true;
Text=T("Yozakura controls");ClientSize=new Size(398,486);var r=F.Screen.FromPoint(F.Cursor.Position).WorkingArea;Location=new Point(r.Right-Width-14,r.Bottom-Height-12);
find=new SearchField{Hint=T("Search copied text"),Left=65,Top=89,Width=291,BorderStyle=F.BorderStyle.None,Font=new Font("Segoe UI",15,GraphicsUnit.Pixel),BackColor=field,ForeColor=paper};
Controls.Add(find);find.TextChanged+=(s,e)=>{scroll=0;Invalidate();};
destination=Location;motion=new PopupMotion(this,false);int corners=2;DwmSetWindowAttribute(Handle,33,ref corners,4);Rounded(this,32);NoFrame(Handle);
tick.Tick+=(s,e)=>{
if(!Visible||motion.exiting)return;
if(wireless!=0){tick.Interval=500;RadioTick();return;}
tick.Interval=page==0?180:500;
if(page==0)CheckPower();
if(page==0||page==1){
Audio();
if(page==1){
if(drag<0&&DateTime.UtcNow>=nextMixer)ReloadChannels();
else foreach(var c in channels)c.Read();}
Invalidate();}};
Shown+=(s,e)=>{tick.Interval=180;tick.Start();if(page==2)find.Focus();else if(page==0)CheckPower();};
Deactivate+=(s,e)=>{if(!IsDisposed&&Visible)Dismiss();};
Disposed+=(s,e)=>{ClearWireless();tick.Dispose();};FormClosed+=(s,e)=>{Release();clips.Clear();};
monitorPoint=Location;Switch(index);if(index==0&&!preview)Light(-1);}
static readonly System.Threading.SemaphoreSlim brightnessLock=new System.Threading.SemaphoreSlim(1);
async void Light(int value){
if(readingLight){if(value>=0)queuedLight=value;return;}
readingLight=true;
try{
do{
queuedLight=-1;
if(!await brightnessLock.WaitAsync(4500)){if(!IsDisposed){light=-1;Invalidate();}return;}
var point=monitorPoint;
int result,request=value;
var operation=System.Threading.Tasks.Task.Run(()=>{try{return MonitorLight(point,request);}finally{brightnessLock.Release();}});
if(await System.Threading.Tasks.Task.WhenAny(operation,System.Threading.Tasks.Task.Delay(4500))!=operation){
if(!IsDisposed){light=-1;Invalidate();}return;}
result=await operation;
if(!IsDisposed&&queuedLight<0&&drag!=0){light=result;Invalidate();}
value=queuedLight;
}while(value>=0);
}catch(Exception e){Log("Brightness "+e.GetType().Name);}
finally{readingLight=false;}}
void ReloadChannels(){
nextMixer=DateTime.UtcNow.AddSeconds(2);
var updated=Mixer();
Release();channels=updated;
scroll=Math.Min(scroll,Math.Max(0,channels.Count-4));}
void Release(){foreach(var c in channels)Marshal.ReleaseComObject(c.control);channels.Clear();}
public void Switch(int index){titleAt=clock.ElapsedMilliseconds;titleClock.Stop();if(page!=index)feedback.Page(page==0||index==0?ClientRectangle:new Rectangle(0,64,398,422));ClearWireless();ResetHot();zones.Clear();clicks.Clear();Capture=false;generation++;Release();page=index;scroll=0;over=drag=-1;seek=-1;clips.Clear();find.Visible=page==2;find.Text="";
if(page==0)CheckPower();
if(page==0&&Visible&&light<0)Light(-1);if(page==1)ReloadChannels();if(page==2){find.Focus();History();}if(page<2)Audio();Invalidate();}
async void History(){
int token=generation;hint="Reading Windows history…";
try{if(!Clip.IsHistoryEnabled()){hint="Enable Clipboard history in Windows Settings";return;}
var result=await WaitOp(Clip.GetHistoryItemsAsync());if(token!=generation||IsDisposed)return;if(result.Status!=Windows.ApplicationModel.DataTransfer.ClipboardHistoryItemsResultStatus.Success){hint="Windows history unavailable";return;}
foreach(var item in result.Items){if(page!=2||IsDisposed||token!=generation)return;
if(item.Content.Contains(Windows.ApplicationModel.DataTransfer.StandardDataFormats.Text)){string value=await WaitOp(item.Content.GetTextAsync());if(page!=2||IsDisposed||token!=generation)return;if(!String.IsNullOrWhiteSpace(value))clips.Add(value);}}
hint="No matching text";}catch{hint="Windows history unavailable";}finally{if(!IsDisposed)Invalidate();}}
void Zone(Rectangle r,Action click){zones.Add(r);clicks.Add(click);}
void Fill(Graphics g,Rectangle r,Color color,int radius=10){
using(var path=Badge.Outline(r.X,r.Y,r.Width,r.Height,radius))using(var b=new SolidBrush(color))g.FillPath(b,path);}
void Glyph(Graphics g,string icon,int x,int y,int size,Color c){
PaintType(g,icon,x-18,y-18,36,36,size,c,"Segoe Fluent Icons",true,true);}
void Button(Graphics g,int x,int y,int w,int h,string icon,string label,Action action,bool on=false,bool clear=false){
var r=new Rectangle(x,y,w,h);bool hover=over==zones.Count;Zone(r,action);
if(!clear||hover||on)Fill(g,r,on?Pc(hover?Dye.ActiveHover:Dye.Active):hover?Pc(Dye.PanelHover):soft,Math.Min(8,h/2));
Color c=on?tone:paper;
if(icon!="")Glyph(g,icon,x+(label==""?w/2:24),y+h/2,label==""?17:16,c);
if(label!="")Write(g,label,x+(icon==""?0:45),y,w-(icon==""?0:51),h,14,c,true,icon=="");}
void Rule(Graphics g,int y){using(var pen=new Pen(line))g.DrawLine(pen,22,y,376,y);}
void TrackLine(Graphics g,int x,int y,int w,double v,int key,bool muted=false){
    v=Math.Max(0,Math.Min(1,v));
    float q=x+(float)(w*v);
    bool active=drag==key||over==zones.Count;
    Color ink=muted?secondary:tone;
    {
        int thickness=key==1?3:4;
        using(var p=new Pen(key==1?Pc(Dye.Seek):Pc(Dye.Slider),thickness))
        using(var a=new Pen(ink,thickness)){
            p.StartCap=p.EndCap=a.StartCap=a.EndCap=LineCap.Round;
            g.DrawLine(p,x,y,x+w,y);if(q>x)g.DrawLine(a,x,y,q,y);
        }
        int radius=key==1?(active?5:3):active?7:5;
        using(var b=new SolidBrush(Pc(Dye.Knob)))g.FillEllipse(b,q-radius,y-radius,radius*2,radius*2);
    }
    Zone(new Rectangle(x-10,y-14,w+20,28),()=>{drag=key;Capture=true;});
}
void Volume(Graphics g,int y,int i){
    var c=i<0?null:channels[i];bool m=i<0?muted:c.muted;int v=i<0?volume:c.level;
    bool hover=over==zones.Count;
    Zone(new Rectangle(18,y-19,38,38),()=>{if(c==null)Audio(0,true);else c.Change(-1);});
    if(hover)Box(g,18,y-19,38,38,7,Pc(Dye.PanelHover));
    SpeakerOutline(g,37,y,hover?tone:m?secondary:paper,m||v==0,v>45);
    TrackLine(g,68,y,251,v/100.0,i+3,m);
    HorizontalEnd(g,v<0?"—":v+"%",375,y-16,52,32,13,m?secondary:paper);
}
void MediaAction(Graphics g,int x,int y,int direction){
bool hot=over==zones.Count;int r=direction==0?20:17;
Zone(new Rectangle(x-r,y-r,2*r,2*r),()=>{if(direction==0&&spot==null){Close();Listen();}else ControlTrack(direction);});
if(hot)using(var b=new SolidBrush(Pc(Dye.PlayerA)))g.FillEllipse(b,x-r,y-r,r*2,r*2);
var st=g.Save();g.TranslateTransform(x,y);using(var b=new SolidBrush(hot?tone:snow)){
if(direction==0&&playing){RoundBar(g,b,-3.3f,16,4);RoundBar(g,b,3.3f,16,4);}
else if(direction==0)PlayShape(g,b,0,.82f);
else{if(direction<0)g.ScaleTransform(-1,1);PlayShape(g,b,-2,.6f);RoundBar(g,b,5.5f,12,2.4f);}}
g.Restore(st);}
// The overview reads only radio power. Discovery stays on the detail pages.
readonly bool previewMode;
RadioState? wifiPower,bluetoothPower;
long nextPowerCheck;
bool readingPower;
static Radio PreferRadio(IEnumerable<Radio> radios,RadioKind kind){
    Radio candidate=null;
    foreach(var item in radios){
        if(item.Kind!=kind)continue;
        if(item.State==RadioState.On)return item;
        if(candidate==null||item.State==RadioState.Off)candidate=item;
    }
    return candidate;
}
static RadioState ReadPower(IEnumerable<Radio> radios,RadioKind kind){
    try{
        var item=PreferRadio(radios,kind);
        if(item!=null)return item.State;
    }catch{}
    return RadioState.Unknown;
}
void CheckPower(){
    if(!previewMode&&!readingPower&&page==0&&wireless==0&&Visible&&!motion.exiting
       &&clock.ElapsedMilliseconds>=nextPowerCheck)RefreshPower(wirelessVersion);
}
async void RefreshPower(int version){
    readingPower=true;
    RadioState wifi=RadioState.Unknown,bt=RadioState.Unknown;
    try{
        var radios=await WaitOp(Radio.GetRadiosAsync());
        wifi=ReadPower(radios,RadioKind.WiFi);
        bt=ReadPower(radios,RadioKind.Bluetooth);
    }catch{}finally{readingPower=false;}
    if(IsDisposed||Disposing||version!=wirelessVersion||page!=0||wireless!=0)return;
    nextPowerCheck=clock.ElapsedMilliseconds+1500;
    if(wifiPower==wifi&&bluetoothPower==bt)return;
    wifiPower=wifi;bluetoothPower=bt;
    Invalidate(new Rectangle(16,20,182,136));
}
// The wireless view exists only while a Controls subpage is open.
sealed class WirelessRow {
public string title,detail;
public int strength;
public bool connected,paired;
}
int wireless; // 1 Wi-Fi, 2 Bluetooth
int wirelessVersion;
Radio radio;
RadioState state=RadioState.Unknown;
bool scanningWireless,changingRadio;
string wirelessHint="";
List<WirelessRow> nearby=new List<WirelessRow>();
readonly List<DeviceWatcher> watchers=new List<DeviceWatcher>();
readonly Dictionary<string,DeviceInformation> devices=new Dictionary<string,DeviceInformation>();
const string ConnectedKey="System.Devices.Aep.IsConnected";
void StopDiscovery(){
foreach(var watcher in watchers){
try{watcher.Added-=Added;watcher.Removed-=Removed;watcher.Updated-=Updated;
if(watcher.Status==DeviceWatcherStatus.Started||watcher.Status==DeviceWatcherStatus.EnumerationCompleted)watcher.Stop();}catch{}}
watchers.Clear();devices.Clear();}
void ClearWireless(){
wirelessVersion++;nextPowerCheck=0;StopDiscovery();nearby.Clear();radio=null;state=RadioState.Unknown;
wireless=0;scanningWireless=changingRadio=false;wirelessHint="";}
bool CurrentWireless(int version){return !IsDisposed&&!Disposing&&version==wirelessVersion&&wireless!=0;}
void WirelessPage(int kind){titleClock.Stop();feedback.Page(ClientRectangle);
ClearWireless();scroll=0;ResetHot();zones.Clear();clicks.Clear();
wireless=kind;Invalidate();if(kind!=0)ScanWireless();else CheckPower();}
void RadioTick(){
if(radio==null||changingRadio)return;
try{if(radio.State!=state)WirelessPage(wireless);}catch{radio=null;wirelessHint="Refresh to check the adapter";Invalidate();}}
async void ScanWireless(){
if(scanningWireless||changingRadio||wireless==0)return;
int version=++wirelessVersion,kind=wireless;
StopDiscovery();scanningWireless=true;wirelessHint="";Invalidate();
try{
var radios=await WaitOp(Radio.GetRadiosAsync());
if(!CurrentWireless(version))return;
radio=PreferRadio(radios,kind==1?RadioKind.WiFi:RadioKind.Bluetooth);
if(radio==null){nearby.Clear();wirelessHint="No adapter found";return;}
state=radio.State;
if(state!=RadioState.On){nearby.Clear();wirelessHint=state==RadioState.Off?"Turn on to see available "+(kind==1?"networks":"devices"):"Adapter unavailable";return;}
Invalidate();
if(kind==1)await ReadWifi(version);else await ReadBluetooth(version);
}catch(UnauthorizedAccessException){if(CurrentWireless(version))wirelessHint=kind==1?"Wi-Fi scan needs location access":"Bluetooth access denied";}
catch(Exception){if(CurrentWireless(version))wirelessHint="Scan unavailable. Try refreshing.";}
finally{if(CurrentWireless(version)){scanningWireless=false;scroll=Math.Min(scroll,Math.Max(0,nearby.Count-5));Invalidate();}}}
async void ToggleRadio(){
if(radio==null||changingRadio||wireless==0||state!=RadioState.On&&state!=RadioState.Off)return;
var target=radio;int version=++wirelessVersion;
var requested=state==RadioState.On?RadioState.Off:RadioState.On;
changingRadio=true;StopDiscovery();scanningWireless=false;wirelessHint="";Invalidate();
try{
var access=await WaitOp(Radio.RequestAccessAsync());
if(!CurrentWireless(version)||motion.exiting)return;
if(access!=RadioAccessStatus.Allowed){wirelessHint="Windows blocked radio control";return;}
if(target.State!=requested){
var status=await WaitOp(target.SetStateAsync(requested));
if(!CurrentWireless(version))return;
if(status!=RadioAccessStatus.Allowed){wirelessHint="Windows blocked radio control";return;}}
for(int i=0;i<20&&CurrentWireless(version)&&target.State!=requested;i++)await System.Threading.Tasks.Task.Delay(100);
if(!CurrentWireless(version))return;
if(target.State!=requested){wirelessHint="Could not change the radio state";return;}
WirelessPage(wireless);
}catch{if(CurrentWireless(version))wirelessHint="Could not change the radio state";}
finally{if(CurrentWireless(version)){changingRadio=false;Invalidate();}}}
void ShowWifi(WiFiAdapter adapter,string active){
var rows=new List<WirelessRow>();
foreach(var n in adapter.NetworkReport.AvailableNetworks){
if(string.IsNullOrWhiteSpace(n.Ssid))continue;
bool connected=n.Ssid==active;
string protection=n.SecuritySettings.NetworkEncryptionType==Windows.Networking.Connectivity.NetworkEncryptionType.None?"Open":"Secured";
rows.Add(new WirelessRow{title=n.Ssid,connected=connected,detail=connected?"Connected":protection,strength=n.SignalBars});}
if(!string.IsNullOrWhiteSpace(active)&&!rows.Any(r=>r.connected))rows.Add(new WirelessRow{title=active,connected=true,detail="Connected",strength=-1});
nearby=rows.OrderByDescending(x=>x.connected).ThenByDescending(x=>x.strength).ThenBy(x=>x.title).GroupBy(x=>x.title).Select(x=>x.First()).ToList();
scroll=Math.Min(scroll,Math.Max(0,nearby.Count-5));Invalidate();}
async System.Threading.Tasks.Task ReadWifi(int version){
var adapters=await WaitOp(WiFiAdapter.FindAllAdaptersAsync());
if(!CurrentWireless(version))return;
var adapter=adapters.FirstOrDefault();
if(adapter==null){wirelessHint="Wi-Fi adapter unavailable";return;}
var profile=await WaitOp(adapter.NetworkAdapter.GetConnectedProfileAsync());
if(!CurrentWireless(version))return;
string active=profile!=null&&profile.IsWlanConnectionProfile?profile.WlanConnectionProfileDetails.GetConnectedSsid():null;
ShowWifi(adapter,active);
var op=adapter.ScanAsync();
long start=clock.ElapsedMilliseconds;
while(op.Status==Windows.Foundation.AsyncStatus.Started){
if(!CurrentWireless(version)||clock.ElapsedMilliseconds-start>9000){op.Cancel();throw new TimeoutException();}
await System.Threading.Tasks.Task.Delay(100);}
op.GetResults();
if(CurrentWireless(version))ShowWifi(adapter,active);}
void UpdateDevices(){
var list=new List<WirelessRow>();
foreach(var x in devices.Values){
try{if(string.IsNullOrWhiteSpace(x.Name))continue;
bool connected=x.Properties.ContainsKey(ConnectedKey)&&object.Equals(x.Properties[ConnectedKey],true);
bool paired=x.Pairing.IsPaired;
list.Add(new WirelessRow{title=x.Name,connected=connected,paired=paired,detail=connected?"Connected":paired?"Paired":"Nearby"});}catch{}}
nearby=list.OrderByDescending(x=>x.connected).ThenByDescending(x=>x.paired).ThenBy(x=>x.title).GroupBy(x=>x.title).Select(x=>x.First()).ToList();
scroll=Math.Min(scroll,Math.Max(0,nearby.Count-5));Invalidate();}
void PostDevice(DeviceWatcher sender,Action action){
try{BeginInvoke((Action)(()=>{if(IsDisposed||wireless!=2||!watchers.Contains(sender))return;
try{action();}catch{}}));}catch(InvalidOperationException){}}
void Added(DeviceWatcher sender,DeviceInformation item){PostDevice(sender,()=>{devices[item.Id]=item;UpdateDevices();});}
void Updated(DeviceWatcher sender,DeviceInformationUpdate change){PostDevice(sender,()=>{DeviceInformation item;if(devices.TryGetValue(change.Id,out item)){item.Update(change);UpdateDevices();}});}
void Removed(DeviceWatcher sender,DeviceInformationUpdate change){PostDevice(sender,()=>{if(devices.Remove(change.Id))UpdateDevices();});}
async System.Threading.Tasks.Task ReadBluetooth(int version){
try{
foreach(string filter in new[]{BluetoothDevice.GetDeviceSelectorFromPairingState(true),BluetoothLEDevice.GetDeviceSelectorFromPairingState(true)}){
var paired=await WaitOp(DeviceInformation.FindAllAsync(filter,new[]{ConnectedKey},DeviceInformationKind.AssociationEndpoint));
if(!CurrentWireless(version))return;
foreach(var item in paired)devices[item.Id]=item;}
UpdateDevices();
foreach(string filter in new[]{BluetoothDevice.GetDeviceSelectorFromPairingState(false),BluetoothLEDevice.GetDeviceSelectorFromPairingState(false)}){
var watcher=DeviceInformation.CreateWatcher(filter,new[]{ConnectedKey},DeviceInformationKind.AssociationEndpoint);
watchers.Add(watcher);watcher.Added+=Added;watcher.Updated+=Updated;watcher.Removed+=Removed;watcher.Start();}
for(int j=0;j<40&&CurrentWireless(version);j++)await System.Threading.Tasks.Task.Delay(250);
}finally{if(CurrentWireless(version))StopDiscovery();}}
void WirelessView(Graphics g){
bool wifi=wireless==1;
Button(g,16,12,36,36,"\uE72B","",()=>WirelessPage(0),false,true);
Write(g,wifi?"Wi-Fi":"Bluetooth",62,10,170,40,17,snow,true);
bool can=radio!=null&&(state==RadioState.On||state==RadioState.Off);
bool on=state==RadioState.On;
Write(g,changingRadio?"…":can?T(on?"On":"Off"):"—",201,10,78,40,13,can?paper:quiet,true,true);
if(can&&!changingRadio)Zone(new Rectangle(244,10,96,40),ToggleRadio);
ToggleShape(g,286,20,can&&on,tone);
Hairline(g,22,60,354,line);
string status=wirelessHint!=""?wirelessHint:changingRadio?"Updating…":scanningWireless?"Scanning…":wifi?"Available networks":"Bluetooth devices";
Write(g,T(status),22,72,317,36,13,quiet,true);
if(!changingRadio&&!scanningWireless)Button(g,338,70,38,38,"\uE72C","",ScanWireless,false,true);
if(nearby.Count==0){
Mark(g,wifi?"\uE701":"\uE702",199,231,28,lavender);
Write(g,T(scanningWireless?(wifi?"Looking for networks…":"Looking for devices…"):state==RadioState.Off?(wifi?"Wi-Fi is off":"Bluetooth is off"):wifi?"No networks found":"No devices found"),23,256,352,34,16,snow,true,true);}
for(int k=0;k<5&&k+scroll<nearby.Count;k++){
var item=nearby[k+scroll];int y=116+60*k;
if(item.connected)Box(g,16,y,366,56,8,field);
if(wifi&&item.detail=="Secured")Mark(g,"\uE72E",43,y+28,16,quiet);
else if(wifi){
    int bars=item.strength<0?3:(int)Math.Ceiling(item.strength*3/5.0);
    using(var p=new Pen(item.connected?tone:quiet,1.75f)){
        p.StartCap=p.EndCap=LineCap.Round;
        for(int j=0;j<3;j++){
            int rad=5+j*4;p.Color=j<bars?(item.connected?tone:quiet):line;
            g.DrawArc(p,43-rad,y+34-rad,2*rad,2*rad,225,90);
        }
        using(var dot=new SolidBrush(item.connected?tone:quiet))g.FillEllipse(dot,41.6f,y+33,2.8f,2.8f);
    }
}else Mark(g,"\uE702",43,y+28,18,item.connected?tone:quiet);
Write(g,item.title,71,y+4,248,26,14,snow,item.connected,false,false);
Write(g,T(item.detail),71,y+27,234,23,12,item.connected?tone:quiet);
if(item.connected)Mark(g,"\uE73E",353,y+28,16,tone);
else if(wifi&&item.strength>=0){
    for(int j=0;j<5;j++)Box(g,339+j*5,y+31-j*3,3,5+j*3,1,j<item.strength?quiet:slate);
}}
Rule(g,425);
int count=nearby.Count;
Write(g,count==0?"0":(scroll+1)+"–"+Math.Min(count,scroll+5)+" / "+count,26,434,190,38,13,quiet);
if(scroll>0)Button(g,294,434,37,38,"\uE70E","",()=>ScrollBy(-5),false,true);
if(scroll+5<count)Button(g,337,434,37,38,"\uE70D","",()=>ScrollBy(5),false,true);}
public void Localize(){
Text=T("Yozakura controls");((SearchField)find).Hint=T("Search copied text");find.Invalidate();Invalidate();}
const int RailLeft=34,RailWidth=330,SeekLeft=67,SeekWidth=262;
bool iconPending;
int pointerStart;
// The first four hit targets are the two stacked pairs. Reuse the short feedback
// clock for a crossfade behind the text, even when moving rapidly between rows.
readonly float[] fromHot=new float[4];
long hotAt=-1000;
float Heat(int row,long now){
    float end=over==row?1f:0f;
    float t=Math.Min(1f,(now-hotAt)/100f);
    return fromHot[row]+(end-fromHot[row])*t*t*(3-2*t);
}
void ResetHot(){
    hotAt=-1000;over=-1;Cursor=F.Cursors.Default;
}
void HoverZone(int i){
    if(i==over)return;
    if(page==0&&wireless==0){
        long now=clock.ElapsedMilliseconds;
        for(int j=0;j<fromHot.Length;j++)fromHot[j]=Heat(j,now);
        hotAt=F.SystemInformation.IsMenuAnimationEnabled?now:-1000;
        if((i>=0&&i<4)||(over>=0&&over<4))feedback.Hover(Rectangle.Empty);
    }else feedback.Hover(i<0?Rectangle.Empty:zones[i]);
    over=i;
    Cursor=i<0?F.Cursors.Default:F.Cursors.Hand;
    Invalidate();
}
void QuickRow(Graphics g,int index,string icon,string label,Action action){
    bool device=index<2;
    RadioState? power=index==0?wifiPower:bluetoothPower;
    bool on=device?power==RadioState.On:index==2&&session!=0;
    int x=device?16:208,w=device?182:174,cy=58+60*(index%2),cx=x+29;
    var row=new Rectangle(x+5,cy-29,w-10,58);
    Zone(row,action);
    float heat=Heat(index,clock.ElapsedMilliseconds);
    if(heat>0)Fill(g,row,Blend(rail,Pc(Dye.PanelHover),heat*.78f),10);
    Color disc=on?tone:field;
    using(var brush=new SolidBrush(disc))g.FillEllipse(brush,cx-17,cy-17,34,34);
    Mark(g,icon,cx,cy,17,on?PreferencesView.Readable(dusk,disc):device?quiet:snow);
    if(device){
        string status=!power.HasValue?"…":T(on?"On":power==RadioState.Off?"Off":"Unavailable");
        Write(g,label,x+56,cy-20,94,22,13,snow,true);
        Write(g,status,x+56,cy+1,94,19,11,on?tone:quiet);
        Chevron(g,x+w-20,cy,heat>.5f?snow:quiet);
    }else Write(g,label,x+56,cy-17,w-64,34,13,snow,true);
}
void RailIcon(int key){
    if(key==0)Go("ms-settings:display");else Audio(0,true);
}
void QuickRail(Graphics g,int y,int key,int value){
    bool sound=key==2,m=sound&&muted;
    if(!sound&&value<0){
        Button(g,16,y-38,366,48,"\uE706",T("Display settings"),()=>RailIcon(0),false,true);
        return;
    }
    Write(g,T(sound?"Sound":"Display"),22,y-45,230,32,13,snow,true);
    HorizontalEnd(g,value<0?"—":value+"%",378,y-45,66,32,12,quiet);
    float q=RailLeft+RailWidth*Math.Min(100,Math.Max(value,0))/100f;
    Color fill=m?secondary:tone;
    VolumeRail(g,RailLeft,y,RailWidth,q,12,Pc(Dye.Slider),fill,Pc(Dye.Knob));
    Color ink=PreferencesView.Readable(dusk,q<50?Pc(Dye.Knob):fill);
    int iconX=(int)Math.Min(38,q);
    if(sound)SpeakerOutline(g,iconX,y,ink,m||value==0,value>42);
    else Mark(g,"\uE706",iconX,y,15,ink);
    Zone(new Rectangle(22,y-14,354,28),()=>{drag=key;Capture=true;});
}
void QuickMain(Graphics g){
    Box(g,16,20,182,136,14,rail);
    Box(g,208,20,174,136,14,rail);
    QuickRow(g,0,"\uE701","Wi-Fi",()=>WirelessPage(1));
    QuickRow(g,1,"\uE702","Bluetooth",()=>WirelessPage(2));
    QuickRow(g,2,session==0?"\uE916":timerSeconds>0?"\uE768":"\uE769",
             session==0?T("Focus"):CountTime(),()=>Shortcut(11));
    QuickRow(g,3,"\uE77F",T("Clipboard"),()=>Switch(2));
    QuickRail(g,226,0,light);
    QuickRail(g,297,2,volume);
    Hairline(g,22,325,354,line);
    var cover=new Rectangle(24,337,54,54);
    bool openPlayer=over==zones.Count;
    Zone(cover,()=>{Close();Listen();});
    if(art!=null&&artOn&&!String.IsNullOrEmpty(music))ScreenImage(g,panelCover??art,cover,5);
    else{Box(g,24,337,54,54,5,Pc(Dye.PlayerA));Mark(g,"\uE8D6",51,364,18,tone);}
    if(openPlayer)Box(g,24,337,54,54,5,Color.FromArgb(24,snow));
    TrackTitle(g,String.IsNullOrEmpty(music)?(playerName==""?"Spotifast":playerName):music);
    var lyric=Lyric();
    Write(g,!String.IsNullOrEmpty(lyric)?lyric:String.IsNullOrEmpty(artist)?T("Open player"):artist,92,363,147,22,12,quiet);
    MediaAction(g,266,364,-1);MediaAction(g,309,364,0);MediaAction(g,352,364,1);
    double v=seek>=0?seek:Fraction;
    Write(g,DurationText(v*lengthSec),24,392,43,30,11,quiet);
    TrackLine(g,SeekLeft,407,SeekWidth,v,1);
    HorizontalEnd(g,DurationText(lengthSec),376,392,47,30,11,quiet);
    Flat(g,0,431,398,55,rail);Hairline(g,0,431,398,line);
    Button(g,12,438,138,40,"\uE7F4",T("Tools"),()=>Switch(3),false,true);
    Button(g,153,438,126,40,"\uE9E9",T("Mixer"),()=>Switch(1),false,true);
    Button(g,293,438,40,40,"\uE713","",()=>{Close();OpenSettings();},false,true);
    bool closing=over==zones.Count;Zone(new Rectangle(342,438,40,40),Dismiss);
    if(closing)Box(g,342,438,40,40,6,Pc(Dye.PanelHover));
    Cross(g,362,458,snow);
}

void LayoutAction(Graphics g,int index,string label){
    int x=20+(index%3)*122,y=111+(index/3)*74;
    bool hover=over==zones.Count;
    Zone(new Rectangle(x,y,114,70),()=>{Close();Snap(targetApp,index);});
    if(hover)Box(g,x,y,114,70,7,field);
    int left=x+30,top=y+7;
    using(var outline=Badge.Outline(left,top,54,32,4))
    using(var pen=new Pen(hover?snow:quiet,1.3f)){
        g.DrawPath(pen,outline);g.DrawLine(pen,left,top+6,left+54,top+6);
    }
    int start=new[]{0,3,1,0,2,4}[index],size=index<2?3:index==2?4:2;
    Box(g,left+3+start*8,top+9,size*8,20,2,hover?snow:tone);
    Write(g,T(label),x+1,y+42,112,23,12,hover?snow:secondary,hover,true);
}
protected override void OnPaint(F.PaintEventArgs e){PaintDeck(e);feedback.Paint(e.Graphics,dusk,paper);}
void PaintDeck(F.PaintEventArgs e){
var g=e.Graphics;g.SmoothingMode=SmoothingMode.AntiAlias;zones.Clear();clicks.Clear();
if(wireless==0&&page==0){QuickMain(g);return;}
if(wireless!=0)WirelessView(g);else{
string[] tabs={"Controls","Mixer","Clipboard","Tools"};
int[] xs=lang==2?new[]{12,100,168,287,345}:lang==1?new[]{12,80,155,243,345}:new[]{12,107,177,278,345};
for(int i=0;i<4;i++){int j=i,x=xs[i],w=xs[i+1]-x;bool on=over==zones.Count;Zone(new Rectangle(x,12,w,40),()=>Switch(j));
if(on)Box(g,x+3,14,w-6,36,7,page==i?Pc(Dye.ActiveHover):rail);
if(page==i)Box(g,x+12,55,w-24,2,1,tone);
Write(g,T(tabs[i]),x,12,w,39,13,page==i?tone:on?snow:quiet,page==i,true);}
Hairline(g,0,57,398,line);}
bool closing=over==zones.Count;Zone(new Rectangle(349,16,32,32),Dismiss);
if(closing)Box(g,349,16,32,32,9,Pc(Dye.PanelHover));
Cross(g,365,32,closing?snow:quiet);
if(wireless!=0)return;
if(page==1){
Hairline(g,24,152,350,line);Write(g,T("Master volume"),25,78,320,26,15,snow,true);Volume(g,124,-1);
for(int k=0;k<4&&k+scroll<channels.Count;k++){int i=k+scroll;
Write(g,channels[i].name=="firefox"?"Firefox":channels[i].name=="spotifast"?"Spotifast":channels[i].name=="System sounds"?T("System sounds"):channels[i].name,26,164+k*64,344,22,13,channels[i].active?snow:secondary,channels[i].active);Volume(g,206+k*64,i);}
if(channels.Count==0)Write(g,T("No active audio sessions"),24,241,350,34,14,secondary,false,true);
Footer(g,channels.Count,4,T("Windows mixer"),"ms-settings:apps-volume");}
if(page==2){
Box(g,20,78,358,44,8,field);if(find.Focused)Box(g,28,120,342,2,1,tone);Magnifier(g,43,100,lavender,.84f);if(!find.Visible&&find.TextLength==0)Write(g,T("Search copied text"),67,84,290,31,15,quiet);var data=Filtered();
if(data.Count==0){Mark(g,"\uE77F",199,243,25,lavender);Write(g,T(hint),20,269,358,34,14,secondary,false,true);}
for(int k=0;k<6&&k+scroll<data.Count;k++){string item=data[k+scroll];int y=134+47*k;
bool hi=over==zones.Count;
if(hi)Box(g,20,y,358,44,6,field);Zone(new Rectangle(20,y,358,44),()=>CopyText(item));
bool link=item.StartsWith("https://",StringComparison.OrdinalIgnoreCase)||item.StartsWith("http://",StringComparison.OrdinalIgnoreCase);
Mark(g,link?"\uE71B":"\uE8A5",42,y+22,15,hi?tone:quiet);
if(hi)Mark(g,"\uE8C8",355,y+22,15,tone);
Write(g,item.Replace('\n',' ').Replace('\r',' '),64,y,hi?270:301,44,14,paper,false,false,false);}
Footer(g,data.Count,6,T("History settings"),"ms-settings:clipboard");}
if(page==3){Write(g,T("Arrange active window"),22,72,346,32,15,snow,true);
string[] labels={"Left half","Right half","Center","Left third","Middle","Right third"};
for(int i=0;i<6;i++)LayoutAction(g,i,labels[i]);
Hairline(g,22,265,354,line);Write(g,T("Shortcuts"),22,275,340,26,14,snow,true);
string[] actions={"Controls","Volume mixer","Clipboard search","Window layouts","File preview","Cinema mode"};
for(int i=0;i<6;i++){
    int y=305+i*29;
    Write(g,T(actions[i]),22,y,226,28,13,secondary);
    HorizontalEnd(g,"Ctrl   +   Alt   +   "+("QBVKUJ"[i]),376,y,123,28,12,snow,true);
}}
}
void Go(string url){Close();Launch(url);}
List<string> Filtered(){return clips.Where(x=>x.IndexOf(find.Text,StringComparison.CurrentCultureIgnoreCase)>=0).ToList();}
void CopyText(string x){try{F.Clipboard.SetText(x);Close();Notify("Copied",2);}catch{Notify("Clipboard busy");}}
void Footer(Graphics g,int total,int count,string title,string url){Rule(g,425);Button(g,20,434,179,38,"",title,()=>Go(url),false,true);
Write(g,total==0?"0":(scroll+1)+"–"+Math.Min(total,scroll+count)+" / "+total,201,434,90,38,13,secondary,false,true);
if(scroll>0)Button(g,294,434,37,38,"\uE70E","",()=>ScrollBy(-count),false,true);if(scroll+count<total)Button(g,337,434,37,38,"\uE70D","",()=>ScrollBy(count),false,true);}
void ScrollBy(int delta){if(drag>=0)return;int n=wireless!=0?nearby.Count-5:page==1?channels.Count-4:page==2?Filtered().Count-6:0;scroll=Math.Max(0,Math.Min(n,scroll+delta));Invalidate();}
protected override void OnMouseWheel(F.MouseEventArgs e){ScrollBy(-Math.Sign(e.Delta));}
static double Relative(int x,int left,int width){return Math.Max(0,Math.Min(1,(x-left)/(double)width));}
void Adjust(int x){
    if(iconPending){
        if(Math.Abs(x-pointerStart)<4)return;
        iconPending=false;
    }
    if(drag==1){seek=Relative(x,SeekLeft,SeekWidth);}
    else if(drag>=0){
        int v=(int)Math.Round(100*(page==0?Relative(x,RailLeft,RailWidth):Relative(x,68,251)));
        if(drag==0)light=v;
        else if(drag==2)Audio(v,false,true);
        else if(drag>=3&&drag-3<channels.Count)channels[drag-3].Change(v);
    }
    Invalidate();
}
protected override void OnMouseDown(F.MouseEventArgs e){
    if(e.Button!=F.MouseButtons.Left)return;
    int i=zones.FindIndex(z=>z.Contains(e.Location));if(i<0)return;
    feedback.Press(zones[i]);clicks[i]();
    if(IsDisposed)return;
    if(drag>=0){
        pointerStart=e.X;
        iconPending=page==0&&(drag==0||drag==2)&&e.X>=26&&e.X<51;
        Adjust(e.X);
    }
    Invalidate();
}
protected override void OnMouseCaptureChanged(EventArgs e){
    base.OnMouseCaptureChanged(e);
    if(!Capture&&drag>=0){iconPending=false;seek=-1;drag=-1;Invalidate();}
}

protected override void OnMouseLeave(EventArgs e){HoverZone(-1);base.OnMouseLeave(e);}
protected override void OnMouseMove(F.MouseEventArgs e){
    if(drag>=0){Adjust(e.X);return;}
    HoverZone(zones.FindIndex(z=>z.Contains(e.Location)));
}
protected override void OnMouseUp(F.MouseEventArgs e){
    if(e.Button!=F.MouseButtons.Left||drag<0)return;
    if(iconPending&&Math.Abs(e.X-pointerStart)>=4)Adjust(e.X);
    bool tap=iconPending;int key=drag;double pos=seek;
    iconPending=false;seek=-1;drag=-1;Capture=false;Invalidate();
    if(tap)RailIcon(key);else if(key==0)Light(light);else if(key==1&&pos>=0)Seek(pos);
}
protected override void OnKeyDown(F.KeyEventArgs e){if(wireless!=0&&(e.KeyCode==F.Keys.Escape||e.KeyCode==F.Keys.Back)){e.SuppressKeyPress=true;WirelessPage(0);}else if(e.KeyCode==F.Keys.Escape)Dismiss();else if(e.KeyCode==F.Keys.Enter&&page==2){var list=Filtered();if(list.Count>scroll)CopyText(list[scroll]);}else if(e.KeyCode==F.Keys.Down||e.KeyCode==F.Keys.Up)ScrollBy(e.KeyCode==F.Keys.Down?1:-1);else base.OnKeyDown(e);}
}
}
partial class Sakura {
[ComImport,Guid("1CB9AD4C-DBFA-4C32-B178-C2F568A703B2"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface SoundStream{
void Init(int mode,uint flags,long duration,long periodicity,IntPtr format,IntPtr guid);
void BufferSize();void Latency();void Padding();void Support();void Format(out IntPtr fmt);void Period();
void Start();void Stop();void Reset();void Event();void Service(ref Guid iid,[MarshalAs(UnmanagedType.IUnknown)]out object obj);}
[ComImport,Guid("C8ADBD64-E71E-48A0-A4DE-185C395CD317"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface OutputData{void Buffer(out IntPtr p,out uint n,out uint flags,IntPtr a,IntPtr b);void Release(uint n);void Next(out uint n);}
static SoundStream renderStream;static OutputData samplesOut;static DateTime retryStream;
static float[] packet;static int channelCount;static float lo,hi,bass,middle,treble,lc,hc;
static void StopBands(){
if(renderStream!=null)try{renderStream.Stop();}catch{}
if(samplesOut!=null)Marshal.ReleaseComObject(samplesOut);samplesOut=null;
if(renderStream!=null)Marshal.ReleaseComObject(renderStream);renderStream=null;
if(packet!=null)Array.Clear(packet,0,packet.Length);packet=null;lo=hi=bass=middle=treble=0;}
static void StartBands(){
Devices devices=null;Device dev=null;IntPtr fmt=IntPtr.Zero;
try{devices=(Devices)Activator.CreateInstance(System.Type.GetTypeFromCLSID(new Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")));
devices.Default(0,1,out dev);object o;Guid id=typeof(SoundStream).GUID;dev.Activate(ref id,23,IntPtr.Zero,out o);renderStream=(SoundStream)o;
renderStream.Format(out fmt);int type=Marshal.ReadInt16(fmt);channelCount=Marshal.ReadInt16(fmt,2);int rate=Marshal.ReadInt32(fmt,4);
if((type!=3&&(type!=-2||Marshal.ReadInt32(fmt,24)!=3))||Marshal.ReadInt16(fmt,14)!=32||channelCount<1||channelCount>16||rate<8000)throw new NotSupportedException();
lc=(float)(1-Math.Exp(-2*Math.PI*180/rate));hc=(float)(1-Math.Exp(-2*Math.PI*3200/rate));
renderStream.Init(0,0x20000,1200000,0,fmt,IntPtr.Zero);id=typeof(OutputData).GUID;renderStream.Service(ref id,out o);samplesOut=(OutputData)o;renderStream.Start();}
finally{if(fmt!=IntPtr.Zero)Marshal.FreeCoTaskMem(fmt);if(dev!=null)Marshal.ReleaseComObject(dev);if(devices!=null)Marshal.ReleaseComObject(devices);}}
static void Bands(double dt){
try{if(renderStream==null){if(outputId==null||DateTime.UtcNow<retryStream)return;StartBands();}
double low=0,mid=0,high=0;int count=0;
for(int p=0;p<16;p++){
uint n,flags;IntPtr data;samplesOut.Next(out n);if(n==0)break;
samplesOut.Buffer(out data,out n,out flags,IntPtr.Zero,IntPtr.Zero);if(n==0)break;
try{if((flags&2)!=0||data==IntPtr.Zero)continue;
int len=(int)n*channelCount;if(packet==null||packet.Length<len)packet=new float[len];
Marshal.Copy(data,packet,0,len);
for(int j=0;j<len;j+=channelCount){float v=channelCount==1?packet[j]:(packet[j]+packet[j+1])*.5f;
lo+=lc*(v-lo);hi+=hc*(v-hi);
low+=lo*lo;mid+=(hi-lo)*(hi-lo);high+=(v-hi)*(v-hi);}
count+=(int)n;}finally{samplesOut.Release(n);}}
count=Math.Max(1,count);bass=Ease(bass,(float)Math.Tanh(10*Math.Sqrt(low/count)),dt,.086);
middle=Ease(middle,(float)Math.Tanh(15*Math.Sqrt(mid/count)),dt,.07);
treble=Ease(treble,(float)Math.Tanh(29*Math.Sqrt(high/count)),dt,.055);
}catch(Exception ex){StopBands();retryStream=DateTime.UtcNow.AddSeconds(8);Log("Spectrum fallback "+ex.GetType().Name);}}
static string lyricKey="";
static List<KeyValuePair<double,string>> lyrics=new List<KeyValuePair<double,string>>();
static void SyncLyrics(){
string id=(artist+" - "+music).Trim();if(lyricKey==id)return;lyricKey=id;lyrics.Clear();
if(String.IsNullOrEmpty(music))return;
try{foreach(char c in Path.GetInvalidFileNameChars())id=id.Replace(c,'_');
var file=new FileInfo(Path.Combine(dir,"Lyrics",id+".lrc"));if(!file.Exists||file.Length>524288)return;
foreach(string line in File.ReadLines(file.FullName)){
var stamps=System.Text.RegularExpressions.Regex.Matches(line,@"\[(\d{1,3}):(\d\d(?:\.\d{1,3})?)\]");
string value=line.Substring(line.LastIndexOf(']')+1).Trim();
foreach(System.Text.RegularExpressions.Match stamp in stamps)lyrics.Add(new KeyValuePair<double,string>(60*int.Parse(stamp.Groups[1].Value)+double.Parse(stamp.Groups[2].Value,System.Globalization.CultureInfo.InvariantCulture),value));}
lyrics.Sort((x,y)=>x.Key.CompareTo(y.Key));}catch{lyrics.Clear();}}
static string Lyric(){double pos=Elapsed;for(int i=lyrics.Count-1;i>=0;i--)if(lyrics[i].Key<=pos)return lyrics[i].Value;return null;}
}
partial class Sakura {
[StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)]
struct Physical{public IntPtr handle;[MarshalAs(UnmanagedType.ByValTStr,SizeConst=128)] public string name;}
[DllImport("user32.dll")]static extern IntPtr MonitorFromPoint(System.Drawing.Point p,int flags);
[DllImport("dxva2.dll")]static extern bool GetNumberOfPhysicalMonitorsFromHMONITOR(IntPtr h,out uint count);
[DllImport("dxva2.dll")]static extern bool GetPhysicalMonitorsFromHMONITOR(IntPtr h,uint count,[Out]Physical[] physical);
[DllImport("dxva2.dll")]static extern bool DestroyPhysicalMonitors(uint count,Physical[] physical);
[DllImport("dxva2.dll")]static extern bool GetMonitorBrightness(IntPtr h,out uint min,out uint current,out uint max);
[DllImport("dxva2.dll")]static extern bool SetMonitorBrightness(IntPtr h,uint target);
static int MonitorLight(System.Drawing.Point p,int value){
try{IntPtr h=MonitorFromPoint(p,2);uint n;
if(!GetNumberOfPhysicalMonitorsFromHMONITOR(h,out n)||n!=1)return -1;
var physical=new Physical[n];if(!GetPhysicalMonitorsFromHMONITOR(h,n,physical))return -1;
try{uint min,v,max;IntPtr m=physical[0].handle;
if(!GetMonitorBrightness(m,out min,out v,out max)||max<=min)return -1;
if(value<0)return (int)Math.Round((v-min)*100.0/(max-min));
return SetMonitorBrightness(m,min+(uint)Math.Round((max-min)*(value/100.0)))?value:-1;}
finally{DestroyPhysicalMonitors(n,physical);}}catch{return -1;}}
}