using System;
using System.IO;
using System.Drawing;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.InteropServices;
using F=System.Windows.Forms;

partial class Sakura {
    [DllImport("user32.dll")] static extern bool DestroyWindow(IntPtr window);
    static string WallFile{get{return Path.Combine(dir,"wallpaper.txt");}}
    static readonly List<string> movies=new List<string>();
    static string selectedMovie="",wallError="";
    static string OriginalMovie(){
        return "";
    }
    static void ReadMovies(){
        selectedMovie=OriginalMovie();movies.Clear();
        try{
            if(!File.Exists(WallFile))return;
            string[] lines=File.ReadAllLines(WallFile);
            if(lines.Length==0)return;
            selectedMovie=lines[0]=="-"?"":lines[0];
            movies.AddRange(lines.Skip(1).Where(x=>!String.IsNullOrWhiteSpace(x)).Take(4));
        }catch{wallError="Could not read the wallpaper list";}
    }
    static void DropFilm(Player p){
        if(p==null)return;
        try{p.Shutdown();}catch{}FreeCom(p);
    }
    static void CloseMovie(){
        DropFilm(player);player=null;
        if(video!=IntPtr.Zero&&IsWindow(video))DestroyWindow(video);
        video=IntPtr.Zero;
    }
    static bool SetMovie(string file,bool save){
        Player candidate=null;
        IntPtr window=IntPtr.Zero;
        bool live=root!=IntPtr.Zero;
        wallError="";
        try{
            if(file!=""){
                if(!File.Exists(file)){wallError="Video not found";return false;}
                var size=F.Screen.PrimaryScreen.Bounds;
                window=CreateWindowEx(live?0x08080020:0x08000080,"STATIC","Yozakura video",live?0x40000000:unchecked((int)0x80000000),0,0,size.Width,size.Height,root,IntPtr.Zero,IntPtr.Zero,IntPtr.Zero);
                if(window==IntPtr.Zero)throw new InvalidOperationException();
                Marshal.ThrowExceptionForHR(MFPCreateMediaPlayer(file,0,0,IntPtr.Zero,window,out candidate));
                candidate.Mute(1);
                Size native;for(int tries=0;;tries++){
                    try{candidate.VideoSize(out native,IntPtr.Zero);break;}
                    catch(COMException error){if(error.ErrorCode!=unchecked((int)0xC00D36B2)||tries>=100)throw;System.Threading.Thread.Sleep(15);}
                }
                if(native.Width<1||native.Height<1)throw new InvalidDataException();
                if(live){
                    SetLayeredWindowAttributes(window,0,255,2);
                    SetWindowPos(window,dim,0,0,size.Width,size.Height,16);
                    candidate.Play();
                }
            }
            if(save){
                var recent=new[]{file}.Concat(movies).Where(x=>x!=""&&x!=OriginalMovie()).Distinct(StringComparer.OrdinalIgnoreCase).Take(4).ToList();
                try{SaveLines(WallFile,new[]{file==""?"-":file}.Concat(recent).ToArray());}
                catch{wallError="Save failed";return false;}
                movies.Clear();movies.AddRange(recent);
            }
            selectedMovie=file;
            if(live){
                if(window!=IntPtr.Zero&&!SetWindowPos(window,dim,0,0,0,0,16|64|1|2))throw new InvalidOperationException();
                CloseMovie();player=candidate;candidate=null;video=window;window=IntPtr.Zero;
                paused=false;
                if(pauseItem!=null){pauseItem.Enabled=player!=null;pauseItem.Checked=false;}
                Night();
            }
            return true;
        }catch(Exception e){wallError="Cannot play this video";Log("Wallpaper "+e.GetType().Name);return false;}
        finally{DropFilm(candidate);if(window!=IntPtr.Zero)DestroyWindow(window);}
    }
    static void StartMovie(){
        ReadMovies();
        if(SetMovie(selectedMovie,false)){Log(player==null?"Windows wallpaper":"Wallpaper playing");return;}
        string failure=wallError;
        if(!SetMovie(OriginalMovie(),false))SetMovie("",false);
        wallError=failure;
    }
    partial class PreferencesView{
        void BrowseMovie(){
            using(var file=new F.OpenFileDialog{Title=T("Choose video"),Filter="MP4, M4V, WMV|*.mp4;*.m4v;*.wmv",CheckFileExists=true,Multiselect=false,RestoreDirectory=true}){
                if(file.ShowDialog(this)!=F.DialogResult.OK)return;
                SetMovie(file.FileName,true);Invalidate();
            }
        }
        [ComImport,Guid("bcc18b79-ba16-442f-80c4-8a59c30c463b"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        interface ThumbnailSource{
            [PreserveSig]int GetImage(Size size,uint flags,out IntPtr bitmap);
        }
        [DllImport("shell32.dll",CharSet=CharSet.Unicode,ExactSpelling=true)]
        static extern int SHCreateItemFromParsingName(string path,IntPtr bind,ref Guid iid,[MarshalAs(UnmanagedType.Interface)]out ThumbnailSource result);
        static Bitmap ReadThumb(string file){
            ThumbnailSource src=null;IntPtr handle=IntPtr.Zero;
            try{
                if(!Path.IsPathRooted(file)||file.StartsWith(@"\\")||!File.Exists(file))return null;
                Guid iid=typeof(ThumbnailSource).GUID;
                if(SHCreateItemFromParsingName(file,IntPtr.Zero,ref iid,out src)<0)return null;
                if(src.GetImage(new Size(640,360),8,out handle)<0||handle==IntPtr.Zero)return null;
                return Image.FromHbitmap(handle);
            }catch{return null;}
            finally{if(handle!=IntPtr.Zero)DeleteObject(handle);if(src!=null)FreeCom(src);}
        }
        readonly Dictionary<string,Bitmap> thumbs=new Dictionary<string,Bitmap>(StringComparer.OrdinalIgnoreCase);
        async void LoadThumb(string path){
            Bitmap bmp=await System.Threading.Tasks.Task.Run(()=>ReadThumb(path));
            if(IsDisposed||Disposing||!thumbs.ContainsKey(path)){if(bmp!=null)bmp.Dispose();return;}
            thumbs[path]=bmp;Invalidate();
        }
        Bitmap MovieThumb(string path){
            if(path=="")return null;

            Bitmap bmp;
            if(!thumbs.TryGetValue(path,out bmp)){
                if(thumbs.Count>=5){
                    string old=thumbs.Keys.FirstOrDefault(x=>!movies.Contains(x)&&x!=selectedMovie);
                    if(old==null)return null;
                    if(thumbs[old]!=null)thumbs[old].Dispose();thumbs.Remove(old);
                }
                thumbs[path]=null;LoadThumb(path);
            }
            return bmp;
        }
        void FilmTile(int index,string path,string label,string symbol,int count){
            int x=248+316*(index%2),h=count<=2?165:count<=4?147:94;
            int y=122+(index/2)*(h+44);
            bool on=String.Equals(path,selectedMovie,StringComparison.OrdinalIgnoreCase);
            bool over=Hot(x,y,296,h+34,()=>{SetMovie(path,true);Invalidate();});
            var shot=MovieThumb(path);
            if(shot!=null)ScreenImage(canvas,shot,new Rectangle(x,y,296,h),7);
            else{
                Box(canvas,x,y,296,h,7,rail);
                Mark(canvas,symbol,x+148,y+h/2,30,quiet);
            }
            if(on||over){
                using(var border=Badge.Outline(x-2,y-2,300,h+4,9))
                using(var pen=new Pen(on?petal:quiet,on?2:1))canvas.DrawPath(pen,border);
            }
            Write(canvas,label,x+1,y+h+3,on?261:294,30,13,on?petal:snow,on);
            if(on)Mark(canvas,"\uE73E",x+282,y+h+18,15,petal);
        }
        void MovieView(Graphics g){
            Pill(631,22,178,"Choose video",BrowseMovie,true);
            Write(g,"MP4   ·   M4V   ·   WMV",248,79,356,32,12,quiet);
            int i=0;
            string original=OriginalMovie();
            int count=1+(original!=""?1:0)+movies.Count;
            FilmTile(i++,"",T("Windows wallpaper"),"\uE7F4",count);
            if(original!="")FilmTile(i++,original,T("Original wallpaper"),"\uE8B9",count);
            foreach(string path in movies)FilmTile(i++,path,Path.GetFileName(path),"\uE714",count);
            if(movies.Count==0)Write(g,T("Choose a local video. It stays in its current folder."),248,347,605,45,13,quiet);
            Divide(541);
            if(wallError!="")Write(g,T(wallError),248,551,606,46,14,petal,true);
            else if(player!=null){
                Pill(705,555,155,paused?"Resume":"Pause",()=>pauseItem.Checked=!pauseItem.Checked);
                Mark(g,"\uE74F",257,574,16,quiet);
                Write(g,T("Muted playback on repeat"),278,555,410,38,13,quiet);
            }
        }
    }
}
