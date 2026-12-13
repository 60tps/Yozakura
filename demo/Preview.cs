using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Windows.Forms;

// A read-only screen gallery. No dependency on the desktop application or a user profile.
sealed class Preview : Form {
    [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
    readonly string[] labels={"Desktop","Quick settings","Notifications","Dynamic Island","Colors","Locations"};
    readonly string[] resources={"Desktop","Controls","Center","Island","Colors","Locations"};
    readonly Button[] tabs=new Button[6];
    readonly Color bg=Color.FromArgb(21,18,30), accent=Color.FromArgb(255,195,211);
    readonly Label caption=new Label();
    readonly Panel menu=new Panel();
    readonly PictureBox image=new PictureBox();
    int current;
    Preview(){
        Text="Yozakura   /   Demo";
        Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);
        StartPosition=FormStartPosition.CenterScreen;
        AutoScaleMode=AutoScaleMode.None;BackColor=bg;ForeColor=Color.WhiteSmoke;
        Font=new Font("Segoe UI",10f);
        var bounds=Screen.PrimaryScreen.WorkingArea;
        ClientSize=new Size(Math.Min(956,bounds.Width-64),Math.Min(752,bounds.Height-76));
        MinimumSize=new Size(650,420);
        KeyPreview=true;
        menu.Height=60;menu.Dock=DockStyle.Top;
        caption.Height=42;caption.Dock=DockStyle.Bottom;caption.TextAlign=ContentAlignment.MiddleCenter;
        caption.ForeColor=Color.FromArgb(209,197,221);
        image.Dock=DockStyle.Fill;image.SizeMode=PictureBoxSizeMode.Zoom;image.Padding=new Padding(24,8,24,4);
        Controls.Add(image);Controls.Add(menu);Controls.Add(caption);
        for(int i=0;i<tabs.Length;i++){
            int n=i;
            var b=tabs[i]=new Button{FlatStyle=FlatStyle.Flat,Text=labels[i],Height=36,Top=12,Cursor=Cursors.Hand};
            b.FlatAppearance.BorderSize=0;b.FlatAppearance.MouseOverBackColor=Color.FromArgb(57,43,69);
            b.Click+=(s,e)=>SelectScreen(n);menu.Controls.Add(b);
        }
        menu.Resize+=(s,e)=>LayoutTabs(); LayoutTabs();SelectScreen(0);
    }
    void LayoutTabs(){
        int width=Math.Min(144,(menu.ClientSize.Width-16)/tabs.Length);
        for(int i=0;i<tabs.Length;i++){tabs[i].Width=width;tabs[i].Left=(menu.ClientSize.Width-width*tabs.Length)/2+i*width;}
    }
    void SelectScreen(int n){
        current=(n+tabs.Length)%tabs.Length;
        using(var stream=Assembly.GetExecutingAssembly().GetManifestResourceStream(resources[current]+".png"))
        using(var original=Image.FromStream(stream)){
            var old=image.Image;image.Image=new Bitmap(original);if(old!=null)old.Dispose();
        }
        for(int i=0;i<tabs.Length;i++){
            tabs[i].BackColor=i==current?Color.FromArgb(51,39,62):bg;
            tabs[i].ForeColor=i==current?accent:Color.WhiteSmoke;
        }
        caption.Text="Preview only     ·     "+(current+1)+" / 6     ·     Use the tabs or arrow keys to browse";
    }
    protected override bool ProcessCmdKey(ref Message m,Keys key){
        if(key==Keys.Escape){Close();return true;}
        if(key==Keys.Right||key==Keys.Left){SelectScreen(current+(key==Keys.Right?1:-1));return true;}
        return base.ProcessCmdKey(ref m,key);
    }
    protected override void Dispose(bool disposing){
        if(disposing&&image.Image!=null){image.Image.Dispose();image.Image=null;}
        base.Dispose(disposing);
    }
    [STAThread] static void Main(string[] args){
        SetProcessDPIAware();Application.EnableVisualStyles();
        using(var form=new Preview()){
            if(Array.IndexOf(args,"--check")>=0){
                for(int i=0;i<6;i++)form.SelectScreen(i);
                return;
            }
            Application.Run(form);
        }
    }
}
