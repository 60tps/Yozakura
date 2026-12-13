using System;
using System.IO;
using System.Net;
using System.Drawing;
using System.Globalization;
using System.Linq;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Web.Script.Serialization;
using F=System.Windows.Forms;

partial class Sakura {
    [DllImport("icu.dll", CharSet=CharSet.Unicode, ExactSpelling=true)]
    static extern int ucal_getWindowsTimeZoneID(string zone,int length,System.Text.StringBuilder result,int capacity,ref int error);
    static TimeZoneInfo ZoneFor(string id){
        try{return TimeZoneInfo.FindSystemTimeZoneById(id);}catch(TimeZoneNotFoundException){}
        var name=new System.Text.StringBuilder(256);int error=0;
        int n=ucal_getWindowsTimeZoneID(id,id.Length,name,name.Capacity,ref error);
        if(n<1||error>0)throw new FormatException();
        return TimeZoneInfo.FindSystemTimeZoneById(name.ToString());
    }
    class Place {
        public string Name,Region,Zone;
        public double Lat,Lon;
        public TimeZoneInfo TimeZone;
        public DateTime Now{get{return TimeZoneInfo.ConvertTimeFromUtc(DateTime.UtcNow,TimeZone);}}
        public Place(string name,string region,string zone,double lat,double lon){
            if(String.IsNullOrWhiteSpace(name)||String.IsNullOrWhiteSpace(zone)||!(Math.Abs(lat)<=90&&Math.Abs(lon)<=180))throw new FormatException();
            Name=name;Region=region;Zone=zone;Lat=lat;Lon=lon;TimeZone=ZoneFor(zone);
        }
        public string Encode(){return String.Join("\t",Name,Region,Zone,Num(Lat),Num(Lon));}
        public static Place Decode(string s){
            if(s=="-")return null;
            var a=s.Split('\t');if(a.Length!=5)throw new FormatException();
            return new Place(a[0],a[1],a[2],double.Parse(a[3],CultureInfo.InvariantCulture),double.Parse(a[4],CultureInfo.InvariantCulture));
        }
    }
    static string Num(double n){return n.ToString("R",CultureInfo.InvariantCulture);}
    static Place weatherPlace,clockPlace;
    static string PlaceFile{get{return Path.Combine(dir,"locations.txt");}}
    static void LoadPlaces(){
        foreach(string file in new[]{PlaceFile,PlaceFile+".bak"}){
            if(!File.Exists(file))continue;
            try{
                string[] lines=File.ReadAllLines(file);if(lines.Length!=2)continue;
                Place a=Place.Decode(lines[0]),b=Place.Decode(lines[1]);
                weatherPlace=a;clockPlace=b;
                if(file!=PlaceFile)recoveredFiles.Add(PlaceFile);
                return;
            }catch{Log("Invalid location settings");}
        }
    }
    static string WorldLine(){
        string solar=sunrise==""||sunset==""?"":"↑ "+sunrise+"     ↓ "+sunset;
        if(clockPlace==null)return solar;
        string name=clockPlace.Name;
        var label=new StringInfo(name);
        int limit=solar==""?22:12;
        if(label.LengthInTextElements>limit)name=label.SubstringByTextElements(0,limit-1)+"…";
        return solar+(solar==""?"":"     ")+name+" "+clockPlace.Now.ToString("HH:mm");
    }
    static string ForecastUrl(Place p){
        return "https://api.open-meteo.com/v1/forecast?latitude="+Num(p.Lat)+"&longitude="+Num(p.Lon)+
            "&current=temperature_2m,weather_code&daily=sunrise,sunset&timezone="+Uri.EscapeDataString(p.Zone)+"&forecast_days=1";
    }
    static async System.Threading.Tasks.Task<string> FetchPlaceData(string url){
        using(var wc=new WebClient{Encoding=System.Text.Encoding.UTF8})
        using(var stop=new System.Threading.Timer(o=>{try{wc.CancelAsync();}catch(ObjectDisposedException){}},null,8000,-1))
            return await wc.DownloadStringTaskAsync(url);
    }
    static string PlaceField(Dictionary<string,object> row,string key){
        object value;
        return row.TryGetValue(key,out value)?Convert.ToString(value,CultureInfo.InvariantCulture).Replace('\t',' ').Replace('\r',' ').Replace('\n',' ').Trim():"";
    }
    static async System.Threading.Tasks.Task<List<Place>> FindPlaces(string query){
        string url="https://geocoding-api.open-meteo.com/v1/search?name="+Uri.EscapeDataString(query)+"&count=5&language="+locales[lang].Substring(0,2);
        var data=new JavaScriptSerializer().Deserialize<Dictionary<string,object>>(await FetchPlaceData(url));
        var result=new List<Place>();object rows;
        if(!data.TryGetValue("results",out rows))return result;
        foreach(Dictionary<string,object> row in (System.Collections.IEnumerable)rows){
            try{
                string name=PlaceField(row,"name"),country=PlaceField(row,"country"),area=PlaceField(row,"admin1");
                string region=String.Join(", ",new[]{area,country}.Where(t=>t!=""&&t!=name).Distinct());
                result.Add(new Place(name,region,PlaceField(row,"timezone"),Convert.ToDouble(row["latitude"],CultureInfo.InvariantCulture),Convert.ToDouble(row["longitude"],CultureInfo.InvariantCulture)));
            }catch(FormatException){}catch(TimeZoneNotFoundException){}
        }
        return result;
    }
    partial class PreferencesView {
        F.TextBox city;
        int placeTarget,lookupId;
        List<Place> foundPlaces=new List<Place>();
        string placeHint="";
        void EnterPlaces(){
            if(city==null){
                city=new F.TextBox{Left=294,Top=227,Width=400,MaxLength=90,BorderStyle=F.BorderStyle.None,Font=new Font("Segoe UI",16,GraphicsUnit.Pixel)};
                Controls.Add(city);city.GotFocus+=(s,e)=>Invalidate();city.LostFocus+=(s,e)=>Invalidate();
                city.KeyDown+=(s,e)=>{if(e.KeyCode==F.Keys.Enter){e.SuppressKeyPress=true;SearchPlaces();}};
                city.TextChanged+=(s,e)=>{lookupId++;foundPlaces.Clear();placeHint="";Invalidate();};
            }
            city.AccessibleName=T("City or country");city.ForeColor=snow;city.BackColor=field;city.Visible=true;city.Focus();
        }
        async void SearchPlaces(){
            string query=city.Text.Trim();if(query.Length<2){placeHint="Enter at least two letters";Invalidate();return;}
            int id=++lookupId;
            foundPlaces.Clear();placeHint="Searching…";Invalidate();
            try{
                var results=await FindPlaces(query);
                if(IsDisposed||id!=lookupId)return;
                foundPlaces=results;placeHint=results.Count==0?"No locations found":"";
            }catch{if(IsDisposed||id!=lookupId)return;placeHint="Search unavailable. Try again.";}
            Invalidate();
        }
        void ChoosePlace(Place selected){
            Place a=placeTarget==0?selected:weatherPlace,b=placeTarget==1?selected:clockPlace;
            try{SaveLines(PlaceFile,new[]{a==null?"-":a.Encode(),b==null?"-":b.Encode()});}
            catch{placeHint="Save failed";foundPlaces.Clear();Invalidate();return;}
            if(a!=weatherPlace){
                weatherPlace=a;weather=forecast=sunrise=sunset="";next=DateTime.MinValue;
                if(tray!=null)TrayForecast();
                Weather();
            }
            clockPlace=b;city.Clear();foundPlaces.Clear();placeHint="Saved";Invalidate();
            if(widget!=IntPtr.Zero)Draw();
        }
        void LocationsView(Graphics g){
            Hairline(g,248,161,612,slate);
            for(int i=0;i<2;i++){
                int k=i,x=248+316*i;Place item=i==0?weatherPlace:clockPlace;
                bool h=Hot(x,81,296,80,()=>{placeTarget=k;city.Clear();placeHint="";city.Focus();});
                bool on=i==placeTarget;
                if(h)Box(g,x,85,296,73,6,rail);
                if(on)Box(g,x,159,296,3,1,petal);
                Mark(g,i==0?"\uE753":"\uE909",x+14,105,17,on?petal:quiet);
                Write(g,T(i==0?"Weather":"World clock"),x+36,88,250,34,14,on?petal:snow,true);
                Write(g,item==null?T("Not set"):item.Name,x+36,119,188,30,13,quiet);
                if(item!=null)HorizontalEnd(g,item.Now.ToString("HH:mm"),x+288,119,61,30,13,quiet,true);
            }
            Write(g,T("City or country"),248,175,357,34,13,snow,true);
            Box(g,248,213,462,47,8,field);
            Magnifier(g,271,236,quiet,.84f);
            if(city!=null&&city.Focused)Box(g,256,258,446,2,1,petal);
            Hot(248,213,462,47,()=>city.Focus());
            Pill(720,217,140,"Search",SearchPlaces,true);
            if(foundPlaces.Count==0)Write(g,T(placeHint==""?"Select a result to save it.":placeHint),248,279,603,38,13,quiet);
            for(int i=0;i<foundPlaces.Count;i++){
                Place item=foundPlaces[i];int y=274+51*i;
                bool hot=Hot(248,y,612,50,()=>ChoosePlace(item));
                if(hot)Box(g,248,y,612,50,7,rail);
                Write(g,item.Name,260,y,235,50,14,snow,true);
                Write(g,item.Region,501,y,260,50,13,quiet);
                HorizontalEnd(g,item.Now.ToString("HH:mm"),848,y,75,50,13,lavender,true);
            }
            Divide(541);Write(g,T("Search and weather by Open-Meteo"),248,553,391,42,12,quiet);
            if((placeTarget==0?weatherPlace:clockPlace)!=null)Pill(655,555,205,"Clear location",()=>ChoosePlace(null));
        }
    }
}
