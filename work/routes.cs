using System;
using System.Linq;
using System.Collections.Generic;
using Windows.UI.Notifications;
using Windows.UI.Notifications.Management;
using System.Drawing;
using System.IO;
using System.Threading;
using System.Runtime.InteropServices;
using F=System.Windows.Forms;
using A=System.Windows.Automation;
partial class Sakura {
const int RouteMessage=0x8000+418;
static F.ToolStripMenuItem routeItem;
static string RouteFile{get{return Path.Combine(dir,"windows-controls.on");}}
static int InitialPanels(){
    int mask;
    return installed&&int.TryParse(InstallSetting("Panels"),out mask)?mask&15:0;
}
static readonly int panelMask=InitialPanels();
static bool PanelEnabled(int bit){return panelMask==0||(panelMask&bit)!=0;}
static string RouteDisabled{get{return Path.Combine(dir,"windows-controls.off");}}
static void AddRouting(F.ContextMenuStrip menu){
routeItem=new F.ToolStripMenuItem("Use Yozakura for Windows controls"){CheckOnClick=true,Checked=File.Exists(RouteFile)||(panelMask!=0&&!File.Exists(RouteDisabled))};
routeItem.Click+=(s,e)=>{try{
if(routeItem.Checked){AtomicSave(RouteFile,"Yozakura");Routes.Start();}
else{Routes.Stop();if(panelMask!=0)AtomicSave(RouteDisabled,"Windows");if(File.Exists(RouteFile))File.Delete(RouteFile);}
}catch(Exception ex){Log("Shell selection "+ex.Message);}};
menu.Items.Add(routeItem);
if(routeItem.Checked)Routes.Start();}
static void RouteTo(int code){
if(!Routes.active)return;
try{
if(code==23){OpenCenter();return;}
if(center!=null&&!center.IsDisposed)center.motion.Leave();
if(code==9||code==8){if(deck!=null&&!deck.IsDisposed)deck.Dismiss();OpenHub(false,code==8);}
else if(code>=20&&code<=22){if(hubForm!=null&&!hubForm.IsDisposed&&hubForm.Visible)hubForm.Dismiss();OpenDeck(code-20);}
}catch(Exception ex){Log("Shell panel "+ex.GetType().Name);}}
// Route a shell-initiated activation too, including a replacement Explorer taskbar.
const int StartActivation=RouteMessage+1;
delegate void ForegroundEvent(IntPtr hook,uint type,IntPtr h,int obj,int child,uint tid,uint stamp);
static readonly ForegroundEvent foregroundEvent=StartForeground;
static IntPtr foregroundMonitor;
[DllImport("user32.dll")]static extern IntPtr SetWinEventHook(uint first,uint last,IntPtr module,ForegroundEvent callback,uint pid,uint tid,uint flags);
[DllImport("user32.dll")]static extern bool UnhookWinEvent(IntPtr token);
[DllImport("user32.dll")]static extern bool ShowWindowAsync(IntPtr window,int cmd);
[DllImport("user32.dll",EntryPoint="PostMessageW")]static extern bool QueueActivation(IntPtr target,int message,IntPtr w,IntPtr l);
static void StartForeground(IntPtr hook,uint type,IntPtr h,int obj,int child,uint tid,uint stamp){
if(Routes.active&&h!=IntPtr.Zero&&widget!=IntPtr.Zero)QueueActivation(widget,StartActivation,h,IntPtr.Zero);}
static void ObserveStart(bool on){
if(foregroundMonitor!=IntPtr.Zero)UnhookWinEvent(foregroundMonitor);
foregroundMonitor=on?SetWinEventHook(3,3,IntPtr.Zero,foregroundEvent,0,0,2):IntPtr.Zero;
if(on){Log("Start redirect monitor="+(foregroundMonitor!=IntPtr.Zero));QueueActivation(widget,StartActivation,GetForegroundWindow(),IntPtr.Zero);}}
static bool IsSystemStart(IntPtr h){
if(h==IntPtr.Zero||!IsWindow(h))return false;
int pid;GetWindowThreadProcessId(h,out pid);
try{using(var proc=System.Diagnostics.Process.GetProcessById(pid))return proc.ProcessName.Equals("StartMenuExperienceHost",StringComparison.OrdinalIgnoreCase)||proc.ProcessName.Equals("SearchHost",StringComparison.OrdinalIgnoreCase);}
catch{return false;}}
static void RedirectNative(IntPtr h){
if(!PanelEnabled(1)||!Routes.active||h==IntPtr.Zero||GetForegroundWindow()!=h||!IsSystemStart(h))return;
try{
if(GetForegroundWindow()!=h)return;
if(deck!=null&&!deck.IsDisposed)deck.Dismiss();
int owner;GetWindowThreadProcessId(h,out owner);bool search;using(var proc=System.Diagnostics.Process.GetProcessById(owner))search=proc.ProcessName.Equals("SearchHost",StringComparison.OrdinalIgnoreCase);
if(hubForm==null||hubForm.IsDisposed||!hubForm.Visible||hubForm.motion.exiting||hubForm.searchMode!=search||hubForm.centered)OpenHub(false,search);
if(hubForm!=null&&!hubForm.IsDisposed&&hubForm.Visible){
if(GetForegroundWindow()==h&&IsWindowVisible(h))ShowWindowAsync(h,0);
Bring(hubForm);}}
catch(Exception e){Log("Start redirect "+e.GetType().Name);}}


static NoticeCenter center;
static void OpenCenter(){
    if(center!=null&&!center.IsDisposed&&!center.motion.exiting){center.motion.Leave();return;}
    if(deck!=null&&!deck.IsDisposed)deck.Dismiss();
    if(hubForm!=null&&!hubForm.IsDisposed&&hubForm.Visible)hubForm.Dismiss();
    if(center==null||center.IsDisposed)center=new NoticeCenter();
    var b=F.Screen.FromPoint(F.Cursor.Position).WorkingArea;
    center.motion.Enter(new Point(b.Right-center.Width-14,b.Bottom-center.Height-12));
}
class NoticeCenter:Sheet{
    class Note{
        public uint id;
        public string app,title,body,time;
    }
    readonly List<Note> notes=new List<Note>();
    readonly F.Timer tick=new F.Timer{Interval=1000};
    public readonly PopupMotion motion;
    int offset,minutes=focusMinutes;
    bool calendar,confirm,busy,loaded,error;
    uint? expanded;
    DateTime month=DateTime.Today.AddDays(1-DateTime.Today.Day);
    long due;
    static Color bg{get{return Pc(Dye.Panel);}}
    static Color card{get{return palette[(int)Dye.Card]??Pc(Dye.PlayerB);}}
    static Color ink{get{return Pc(Dye.PanelText);}}
    static Color mutedInk{get{return Pc(Dye.PanelMuted);}}
    static Color tint{get{return Pc(Dye.Accent);}}
    static string L(string en,string pl,string fr){return lang==1?pl:lang==2?fr:en;}
    int split{get{return calendar?291:98;}}
    int rows{get{return Math.Max(1,(Height-split-141)/98);}}
    int stride{get{return Math.Min(109,(Height-split-141)/rows);}}
    public NoticeCenter():base(378,Math.Min(778,F.Screen.FromPoint(F.Cursor.Position).WorkingArea.Height-28),T("Notifications")){
        calendar=Height>=560;
        BackColor=bg;ForeColor=ink;TopMost=true;ShowInTaskbar=false;
        motion=new PopupMotion(this,false);
        Shown+=(s,e)=>{tick.Start();Read();};
        tick.Tick+=(s,e)=>{if(!motion.exiting){if(!confirm&&clock.ElapsedMilliseconds>=due)Read();Invalidate();}};
        Deactivate+=(s,e)=>motion.Leave();
        Disposed+=(s,e)=>{tick.Dispose();notes.Clear();};
        KeyDown+=(s,e)=>{
            if(e.KeyCode==F.Keys.Escape){if(confirm){confirm=false;Invalidate();}else if(expanded.HasValue){expanded=null;Invalidate();}else motion.Leave();}
            else if(e.KeyCode==F.Keys.Down||e.KeyCode==F.Keys.Up)ScrollNotes(e.KeyCode==F.Keys.Down?1:-1);
        };
    }
    static string Plain(string value){
        if(String.IsNullOrEmpty(value))return "";
        return value.Replace('\r',' ').Replace('\n',' ').Trim();
    }
    async void Read(){
        if(busy||IsDisposed)return;
        busy=true;
        try{
            var listener=UserNotificationListener.Current;
            if(listener.GetAccessStatus()!=UserNotificationListenerAccessStatus.Allowed)throw new UnauthorizedAccessException();
            var items=await WaitOp(listener.GetNotificationsAsync(NotificationKinds.Toast));
            if(IsDisposed||motion.exiting||confirm)return;
            var next=new List<Note>();
            foreach(var item in items.OrderByDescending(x=>x.CreationTime)){
                try{
                    var app=item.AppInfo.DisplayInfo.DisplayName;
                    var binding=item.Notification.Visual.GetBinding(KnownNotificationBindings.ToastGeneric);
                    var lines=binding==null?new string[0]:binding.GetTextElements().Select(x=>Plain(x.Text)).Where(x=>x.Length>0).ToArray();
                    next.Add(new Note{id=item.Id,app=app,title=lines.FirstOrDefault()??app,body=String.Join(" ",lines.Skip(1)),
                        time=item.CreationTime.LocalDateTime.ToString(item.CreationTime.LocalDateTime.Date==DateTime.Today?"HH:mm":"dd/MM HH:mm")});
                }catch{}
            }
            if(offset>0&&offset<notes.Count){
                var pos=next.FindIndex(n=>n.id==notes[offset].id);
                if(pos>=0)offset=pos;
            }
            notes.Clear();notes.AddRange(next);
            if(expanded.HasValue&&!notes.Any(n=>n.id==expanded.Value))expanded=null;
            Clamp();error=false;loaded=true;Invalidate();
            foreach(var item in items.OrderByDescending(x=>x.CreationTime).Skip(offset).Take(rows)){
                if(IsDisposed||motion.exiting)return;
                try{var name=item.AppInfo.DisplayInfo.DisplayName;
                    if(!logos.ContainsKey(name)){
                        await ReadLogo(item,name);if(!IsDisposed)Invalidate();
                    }
                }catch{}
            }
        }catch{if(!IsDisposed){error=true;notes.Clear();Invalidate();}}
        finally{due=clock.ElapsedMilliseconds+4000;busy=false;}
    }
    void Remove(Note[] chosen){
        confirm=false;
        try{
            var listener=UserNotificationListener.Current;
            foreach(var n in chosen){listener.RemoveNotification(n.id);notes.Remove(n);}
        }catch{error=true;}
        expanded=null;Clamp();due=0;Invalidate();
    }
    void Clamp(){offset=Math.Max(0,Math.Min(offset,notes.Count-rows));}
    void ScrollNotes(int delta){if(confirm)return;expanded=null;offset+=delta;Clamp();due=0;Invalidate();}
    protected override void OnMouseWheel(F.MouseEventArgs e){ScrollNotes(-Math.Sign(e.Delta));}
    void IconBtn(Graphics g,int x,int y,string glyph,Action action){
        bool hot=Hot(x-16,y-16,32,32,action);
        if(hot)Box(g,x-16,y-16,32,32,8,Pc(Dye.PanelHover));
        if(glyph=="x")Cross(g,x,y,hot?ink:mutedInk);
        else Mark(g,glyph,x,y,15,hot?tint:ink);
    }
    void Button(Graphics g,int x,int y,int w,string label,Action action,bool strong=false){
        bool hot=Hot(x,y,w,34,action);
        Color fill=strong?tint:hot?Pc(Dye.PanelHover):Pc(Dye.PanelField);
        Box(g,x,y,w,34,8,fill);
        Write(g,label,x,y,w,34,12,strong?PreferencesView.Readable(bg,tint):ink,true,true);
    }
    void More(Graphics g,string value,int y,int height){
        using(var font=new Font("Segoe UI",14,GraphicsUnit.Pixel))
        using(var brush=new SolidBrush(ink))
        using(var fmt=new StringFormat{Trimming=StringTrimming.EllipsisWord,FormatFlags=StringFormatFlags.LineLimit}){
            var s=g.Save();g.TextRenderingHint=System.Drawing.Text.TextRenderingHint.AntiAliasGridFit;
            g.DrawString(value,font,brush,new RectangleF(76,y,278,height),fmt);g.Restore(s);
        }
    }
    void DrawNote(Graphics g,Note n,int y,int h){
        bool open=expanded==n.id;
        bool shown=open;
        bool close=Hot(325,y,38,36,()=>{if(shown)Remove(new[]{n});});
        bool hover=Hot(18,y,345,h,()=>{expanded=open?(uint?)null:n.id;hoverId=-1;});
        int top=y+20;
        Bitmap image;
        if(logos.TryGetValue(n.app,out image))ScreenImage(g,image,new Rectangle(25,top-8,34,34),7);
        else Mark(g,"\uEA8F",42,top+9,21,tint);
        Write(g,n.app,76,top-13,192,26,12,hover?tint:mutedInk,false,false,false);
        shown=hover||close||open;
        if(shown)Cross(g,344,top,close?ink:mutedInk);
        else HorizontalEnd(g,n.time,351,top-13,92,26,11,mutedInk);
        if(open)More(g,n.title+"\n"+n.body,top+16,h-43);
        else{
            Write(g,n.title,76,top+10,277,26,15,ink,true,false,false);
            Write(g,n.body,76,top+33,278,26,13,ink,false,false,false);
        }
    }
    void Rule(Graphics g,int x,int y){Flat(g,x,y,352-x,1,Color.FromArgb(175,Pc(Dye.Rule)));}
    void Calendar(Graphics g){
        var culture=System.Globalization.CultureInfo.GetCultureInfo(locales[lang]);
        var first=culture.DateTimeFormat.FirstDayOfWeek;
        DateTime today=DateTime.Today;
        bool current=month.Year==today.Year&&month.Month==today.Month;
        string heading=current?today.ToString("d MMMM",culture):month.ToString("MMMM yyyy",culture);
        bool hot=Height>=560&&Hot(16,12,254,80,()=>{
            if(!current){month=today.AddDays(1-today.Day);calendar=true;}
            else calendar=!calendar;
            expanded=null;Clamp();due=0;
        });
        Write(g,current?today.ToString("dddd",culture):L("Today","Dzisiaj","Aujourd'hui"),26,17,234,32,14,tint,true);
        PaintType(g,heading,25,43,254,48,heading.Length>12?26:31,ink,"Segoe UI Semibold",false,true);
        if(hot)Mark(g,calendar?"\uE70E":"\uE70D",240,33,12,mutedInk);
        if(!calendar)return;
        IconBtn(g,302,67,"\uE76B",()=>{if(month.Year>1)month=month.AddMonths(-1);});
        IconBtn(g,346,67,"\uE76C",()=>{if(month.Year<9999)month=month.AddMonths(1);});
        int start=((int)month.DayOfWeek-(int)first+7)%7;
        int count=DateTime.DaysInMonth(month.Year,month.Month);
        int step=start+count>35?25:30;
        for(int i=0;i<7;i++)Write(g,culture.DateTimeFormat.GetShortestDayName((DayOfWeek)(((int)first+i)%7)),21+i*48,96,48,32,11,mutedInk,false,true);
        for(int day=1;day<=count;day++){
            int k=start+day-1,x=45+k%7*48,cy=112+step*(k/7+1);
            bool now=current&&today.Day==day;
            int r=step==25?12:13;
            if(now)using(var b=new SolidBrush(tint))g.FillEllipse(b,x-r,cy-r,r*2,r*2);
            Write(g,day.ToString(),x-20,cy-14,40,28,13,now?PreferencesView.Readable(bg,tint):ink,now,true);
        }
    }
    void FocusLine(Graphics g){
        int y=split+28;
        Rule(g,26,split);Rule(g,26,split+56);
        Mark(g,"\uE916",36,y,17,tint);
        Write(g,T(session==2?"Break":"Focus"),57,y-16,116,32,14,ink,true);
        if(session==0){
            IconBtn(g,189,y,"\uE738",()=>minutes=Math.Max(1,minutes-5));
            Write(g,minutes+" min",201,y-16,75,32,13,ink,false,true);
            IconBtn(g,286,y,"\uE710",()=>minutes=Math.Min(90,minutes+5));
        }else{
            Write(g,CountTime(),180,y-16,90,32,14,ink,true,true);
            IconBtn(g,286,y,"\uE71A",()=>Session(0));
        }
        bool hot=Hot(317,y-20,40,40,()=>{
            if(session!=0){PauseTimer();return;}
            int old=focusMinutes;try{focusMinutes=minutes;Session(1);}finally{focusMinutes=old;}
        });
        int r=hot?16:15;
        using(var brush=new SolidBrush(tint))g.FillEllipse(brush,337-r,y-r,2*r,2*r);
        Mark(g,session==0||timerSeconds>0?"\uE768":"\uE769",337,y,13,PreferencesView.Readable(bg,tint));
    }
    protected override void Render(Graphics g){
        passive=confirm;
        Calendar(g);FocusLine(g);
        passive=false;
        int y=split+100;
        if(confirm){
            Write(g,L("Clear all?","Wyczyścić?","Tout effacer ?"),21,y-20,135,40,15,ink,true);
            Button(g,150,y-17,99,T("Cancel"),()=>confirm=false);
            Button(g,260,y-17,99,L("Clear","Wyczyść","Effacer"),()=>Remove(notes.ToArray()),true);
        }else{
            Write(g,T("Notifications"),25,y-18,202,36,19,ink,true);
            if(notes.Count>0){
                bool hot=Hot(230,y-18,132,36,()=>confirm=true);
                HorizontalEnd(g,L("Clear all","Wyczyść wszystko","Tout effacer"),351,y-16,128,32,12,hot?tint:mutedInk);
            }
        }
        passive=confirm;
        int start=y+41;
        if(notes.Count==0){
            int cy=(Height+start)/2-12;
            Mark(g,"\uEA8F",189,cy,24,tint);
            Write(g,error?T("Access unavailable"):!loaded?"…":L("No notifications","Brak powiadomień","Aucune notification"),20,cy+12,338,36,14,mutedInk,false,true);
        }else if(expanded.HasValue){
            var n=notes.FirstOrDefault(a=>a.id==expanded.Value);
            if(n!=null)DrawNote(g,n,start,Height-start-6);
        }else{
            for(int i=0;i<rows&&i+offset<notes.Count;i++){
                int top=start+stride*i;
                if(i>0)Rule(g,76,top-12);
                DrawNote(g,notes[offset+i],top,stride-12);
            }
            if(notes.Count>rows){
                int span=rows*stride-22,h=Math.Max(20,span*rows/notes.Count);
                Box(g,369,start+6+(span-h)*offset/(notes.Count-rows),3,h,1,Color.FromArgb(95,mutedInk));
            }
        }
        passive=false;
    }
}

static class Routes{
delegate IntPtr Filter(int n,IntPtr msg,IntPtr value);
[DllImport("user32.dll",SetLastError=true)]static extern IntPtr SetWindowsHookExW(int type,Filter callback,IntPtr dll,uint thread);
[DllImport("user32.dll")]static extern bool UnhookWindowsHookEx(IntPtr h);
[DllImport("user32.dll")]static extern IntPtr CallNextHookEx(IntPtr h,int n,IntPtr msg,IntPtr value);
[DllImport("user32.dll")]static extern bool PostMessageW(IntPtr target,int msg,IntPtr w,IntPtr l);
[DllImport("kernel32.dll")]static extern IntPtr GetModuleHandleW(IntPtr name);
[DllImport("user32.dll")]static extern short GetAsyncKeyState(int key);
[DllImport("user32.dll")]static extern IntPtr WindowFromPoint(Point p);
[DllImport("user32.dll")]static extern IntPtr GetAncestor(IntPtr h,int kind);
[DllImport("user32.dll")]static extern void keybd_event(byte key,byte scan,uint flags,UIntPtr info);
static readonly Filter shortcuts=Key,clicks=Click;
static IntPtr keyboard,mouse;
static F.ApplicationContext loop;
static volatile F.Control runner;static Thread listener;
public static volatile bool active;
static volatile Targets buttons;
static int refreshing;
static bool winL,winR,tap,holdA,holdV,holdS,holdN,mouseDown;
static int pending;
static long nextRefresh;
static bool nearBar;
static volatile int barEdge=int.MaxValue;
static int landing;
class Targets{
public IntPtr bar;public Rectangle start,search,sound,network,timeButton,bell;
public int At(Point p){if(PanelEnabled(8)&&(timeButton.Contains(p)||bell.Contains(p)))return 23;if(PanelEnabled(1)&&start.Contains(p))return 9;if(PanelEnabled(1)&&search.Contains(p))return 8;if(PanelEnabled(2)&&(sound.Contains(p)||network.Contains(p)))return 20;return 0;}
}
static bool Held(int k){return GetAsyncKeyState(k)<0;}
static bool Send(int action){return active&&widget!=IntPtr.Zero&&PostMessageW(widget,RouteMessage,(IntPtr)action,IntPtr.Zero);}
public static int ShortcutFor(int k,bool ctrl,bool other){
if(other)return 0;if(k==78&&!ctrl&&PanelEnabled(8))return 23;if(k==83&&!ctrl&&PanelEnabled(1))return 8;if(k==65&&!ctrl&&PanelEnabled(2))return 20;if(k==86&&PanelEnabled(ctrl?2:4))return ctrl?21:22;return 0;}
// A tap is private to the launcher. Forward Win only if a different chord needs it.
static int deferred;
static bool escDown;
static bool RouteEscape(bool up,bool ctrl,bool shiftOrAlt,Action<int> command){
if(escDown){if(up)escDown=false;return true;}
if(up||!ctrl||shiftOrAlt)return false;
escDown=true;command(9);return true;}
static bool RouteWin(int k,bool up,bool ctrl,bool other,Action<int> command,Action<int> forward){
if(k==91||k==92){
if(up){
if(k!=deferred)return false;
deferred=0;bool open=tap;tap=false;
if(open){if(PanelEnabled(1))command(9);else{forward(k);return false;}}
return true;}
if(deferred==k)return true;
if(deferred!=0){forward(deferred);deferred=0;tap=false;return false;}
if(other)return false;
deferred=k;tap=!ctrl;return true;}
if(k==78&&holdN){if(up)holdN=false;return true;}
if(k==83&&holdS){if(up)holdS=false;return true;}
if((k==65&&holdA)||(k==86&&holdV)){
if(up){if(k==65)holdA=false;else holdV=false;}return true;}
if(deferred==0)return false;
if(up){tap=false;return false;}
tap=false;
if(k==17||k==162||k==163)return false;
int action=ShortcutFor(k,ctrl,other);
if(action!=0){if(k==78)holdN=true;else if(k==65)holdA=true;else if(k==83)holdS=true;else holdV=true;command(action);return true;}
int win=deferred;deferred=0;forward(win);return true;}
static void ResetKeys(){
deferred=pending=0;escDown=winL=winR=holdA=holdV=holdS=holdN=tap=mouseDown=nearBar=false;
landing=0;}
static void Dispatch(int code){Send(code);}
static void ForwardWin(int k){keybd_event((byte)k,(byte)(k==91?91:92),1,UIntPtr.Zero);}
static readonly Action<int> dispatch=Dispatch,forwardWin=ForwardWin;
static IntPtr Key(int n,IntPtr msg,IntPtr data){
if(n>=0&&active){
int k=Marshal.ReadInt32(data),flags=Marshal.ReadInt32(data,8);bool up=(flags&128)!=0;
if(PanelEnabled(1)&&k==27&&deferred==0&&RouteEscape(up,Held(17),Held(16)||Held(18),dispatch))return (IntPtr)1;
if((flags&16)==0&&(deferred!=0||k==91||k==92||holdS||holdV||holdA||holdN)){
if(k==91)winL=!up;else if(k==92)winR=!up;
int prior=deferred;
if(RouteWin(k,up,Held(17),Held(16)||Held(18)||Held(1)||Held(2),dispatch,forwardWin)){
if(prior!=0&&deferred==0&&!up&&k!=91&&k!=92)
keybd_event((byte)k,(byte)Marshal.ReadInt32(data,4),(uint)(flags&1),UIntPtr.Zero);
return (IntPtr)1;}}}
return CallNextHookEx(IntPtr.Zero,n,msg,data);}
static IntPtr Click(int n,IntPtr msg,IntPtr data){
if(n>=0&&active){
int m=(int)msg;
if(m==0x200){
bool inside=Marshal.ReadInt32(data,4)>=barEdge;
if(inside&&!nearBar)Interlocked.Exchange(ref landing,1);
nearBar=inside;}
if(m==0x201||m==0x204||m==0x207||m==0x20A){if(deferred!=0){ForwardWin(deferred);deferred=0;}tap=false;}
if(m==0x201||m==0x202){
var b=buttons;Point p=new Point(Marshal.ReadInt32(data),Marshal.ReadInt32(data,4));
if(m==0x202&&mouseDown){mouseDown=false;if(b!=null&&b.At(p)==pending)Send(pending);return (IntPtr)1;}
if(m==0x201&&b!=null&&b.At(p)!=0&&((Marshal.ReadInt32(data,12)&1)==0||b.At(p)==8)&&(b.At(p)==9||b.At(p)==8||(!winL&&!winR&&!Held(16)&&!Held(17)&&!Held(18)))){
var h=WindowFromPoint(p);
if(h==b.bar||GetAncestor(h,2)==b.bar){
pending=b.At(p);mouseDown=true;return (IntPtr)1;}}}}
return CallNextHookEx(IntPtr.Zero,n,msg,data);}
static Rectangle Bounds(A.AutomationElement item){if(item==null)return Rectangle.Empty;var r=item.Current.BoundingRectangle;if(r.IsEmpty)return Rectangle.Empty;
return new Rectangle((int)r.Left,(int)r.Top,(int)r.Width,(int)r.Height);}
static Targets Locate(){
var result=new Targets();result.bar=FindWindowEx(IntPtr.Zero,IntPtr.Zero,"Shell_TrayWnd",null);
if(result.bar==IntPtr.Zero)return result;
var bar=A.AutomationElement.FromHandle(result.bar);
var ids=new A.OrCondition(new A.PropertyCondition(A.AutomationElement.AutomationIdProperty,"SearchButton"),new A.PropertyCondition(A.AutomationElement.AutomationIdProperty,"StartButton"),new A.PropertyCondition(A.AutomationElement.AutomationIdProperty,"SystemTrayIcon"));
foreach(A.AutomationElement item in bar.FindAll(A.TreeScope.Descendants,ids)){
var cur=item.Current;
if(cur.AutomationId=="SearchButton"){result.search=Bounds(item);continue;}
if(cur.AutomationId=="StartButton"){result.start=Bounds(item);continue;}
if(!cur.ClassName.StartsWith("SystemTray.OmniButton")&&cur.ClassName!="SystemTray.AccentButton")continue;
string label=cur.Name??"";
if(label.StartsWith("Clock",StringComparison.OrdinalIgnoreCase)||label.StartsWith("Zegar",StringComparison.OrdinalIgnoreCase)||label.StartsWith("Horloge",StringComparison.OrdinalIgnoreCase))result.timeButton=Bounds(item);
if(cur.ClassName.StartsWith("SystemTray.OmniButton")&&(label.IndexOf("notification",StringComparison.OrdinalIgnoreCase)>=0||label.IndexOf("powiadomie",StringComparison.OrdinalIgnoreCase)>=0)&&!Bounds(item).Equals(result.timeButton))result.bell=Bounds(item);
if(label.StartsWith("Volume ",StringComparison.OrdinalIgnoreCase)||label.StartsWith("Głośność",StringComparison.OrdinalIgnoreCase))result.sound=Bounds(item);
if(label.StartsWith("Network ",StringComparison.OrdinalIgnoreCase)||label.StartsWith("Sieć",StringComparison.OrdinalIgnoreCase)||label.StartsWith("Réseau",StringComparison.OrdinalIgnoreCase))result.network=Bounds(item);}
return result;}
public static void RefreshBar(bool force=false){
if(!active)return;
long now=DateTime.UtcNow.Ticks;
if(!force){
bool arrived=Interlocked.Exchange(ref landing,0)==1;
if(!arrived&&(now<nextRefresh||F.Cursor.Position.Y<barEdge))return;
if(arrived&&now<nextRefresh-TimeSpan.TicksPerSecond*2)return;
}
barEdge=F.Screen.PrimaryScreen.WorkingArea.Bottom-100;
if(Interlocked.Exchange(ref refreshing,1)!=0)return;
nextRefresh=now+TimeSpan.TicksPerSecond*3;
ThreadPool.QueueUserWorkItem(delegate{
try{var b=Locate();if(active){buttons=b;}
if(force)Log("Shell targets Start="+!b.start.IsEmpty+" Search="+!b.search.IsEmpty+" Audio="+!b.sound.IsEmpty+" Network="+!b.network.IsEmpty+" Clock="+!b.timeButton.IsEmpty+" Bell="+!b.bell.IsEmpty);}
catch(Exception ex){buttons=null;if(force)Log("Taskbar lookup "+ex.GetType().Name);}
finally{Interlocked.Exchange(ref refreshing,0);}});}
public static void Start(){
if(active)return;
if(listener!=null&&listener.IsAlive){
var again=new F.Timer{Interval=100};
again.Tick+=(s,e)=>{again.Dispose();if(routeItem!=null&&routeItem.Checked&&!active)Start();};again.Start();return;}
active=true;ObserveStart(true);
var t=listener=new Thread(delegate(){
using(var host=new F.Control())using(var context=new F.ApplicationContext()){
var handle=host.Handle;loop=context;runner=host;
try{var dll=GetModuleHandleW(IntPtr.Zero);
keyboard=SetWindowsHookExW(13,shortcuts,dll,0);mouse=SetWindowsHookExW(14,clicks,dll,0);
Log("Windows shortcuts="+(keyboard!=IntPtr.Zero)+" taskbar="+(mouse!=IntPtr.Zero));
if(active)F.Application.Run(context);}
finally{if(keyboard!=IntPtr.Zero)UnhookWindowsHookEx(keyboard);
if(mouse!=IntPtr.Zero)UnhookWindowsHookEx(mouse);
ResetKeys();keyboard=mouse=IntPtr.Zero;runner=null;}}});
t.IsBackground=true;t.SetApartmentState(ApartmentState.STA);t.Start();RefreshBar(true);}
public static void Stop(){active=false;ObserveStart(false);buttons=null;var r=runner;var l=loop;
if(r!=null&&!r.IsDisposed)try{r.BeginInvoke((Action)(()=>l.ExitThread()));}catch(InvalidOperationException){}if(listener!=null&&listener.IsAlive)listener.Join(300);}
}
}