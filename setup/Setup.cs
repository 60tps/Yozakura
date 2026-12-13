using System;
using System.IO;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Windows.Forms;
using System.Runtime.InteropServices;
using System.Reflection;
using System.Threading.Tasks;
using System.Security.Cryptography;

sealed class Setup : Form {
    [DllImport("msi.dll", CharSet=CharSet.Unicode)] static extern uint MsiInstallProduct(string package,string properties);
    [DllImport("msi.dll")] static extern uint MsiSetInternalUI(uint level,IntPtr owner);
    [DllImport("msi.dll", CharSet=CharSet.Unicode)] static extern int MsiQueryProductState(string product);
    const string Product="{3C245AC1-BA37-4268-826C-8E0A73C45872}";
    readonly Color bg=Color.FromArgb(26,23,35), surface=Color.FromArgb(45,37,56), pink=Color.FromArgb(255,195,211), light=Color.FromArgb(252,245,251), sub=Color.FromArgb(197,186,211);
    readonly Label title=new Label(), intro=new Label(), location=new Label(), panels=new Label(), prefs=new Label(), status=new Label();
    readonly Button browse=new Button(), cancel=new Button(), install=new Button();
    readonly Button languages=new Button();
    readonly string[] names={"English","Polski","Français"};
    readonly TextBox folder=new TextBox();
    readonly CheckBox[] choices=new CheckBox[7];
    readonly ProgressBar progress=new ProgressBar();
    int lang;
    bool working,finished;
    string T(string en,string pl,string fr){return lang==1?pl:lang==2?fr:en;}
    string DefaultPath{get{return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Programs","Yozakura");}}
    void Place(Control c,int x,int y,int w,int h){
        c.SetBounds(x,y,w,h);Controls.Add(c);
    }
    void Caption(Label l,int x,int y,int w,int h,int size,bool bold,Color color){
        l.AutoSize=false;l.Font=new Font(bold?"Segoe UI Semibold":"Segoe UI",size,GraphicsUnit.Pixel);
        l.ForeColor=color;l.TextAlign=ContentAlignment.MiddleLeft;l.UseMnemonic=false;Place(l,x,y,w,h);
    }
    void ActionButton(Button b,int x,int y,int width,bool primary,EventHandler action){
        b.FlatStyle=FlatStyle.Flat;b.FlatAppearance.BorderSize=0;
        b.BackColor=primary?pink:surface;b.ForeColor=primary?bg:light;
        b.Font=new Font("Segoe UI Semibold",14,GraphicsUnit.Pixel);b.Cursor=Cursors.Hand;
        b.Click+=action;Place(b,x,y,width,36);
    }
    public Setup(){
        Text="Yozakura Setup";Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);
        Font=new Font("Segoe UI",14,GraphicsUnit.Pixel);BackColor=bg;ForeColor=light;
        AutoScaleMode=AutoScaleMode.None;StartPosition=FormStartPosition.CenterScreen;
        FormBorderStyle=FormBorderStyle.FixedSingle;MaximizeBox=false;DoubleBuffered=true;
        ClientSize=new Size(650,568);
        var flower=new PictureBox{Image=Icon.ToBitmap(),SizeMode=PictureBoxSizeMode.Zoom};
        Place(flower,30,30,36,36);
        Caption(title,79,20,350,48,26,true,light);
        var menu=new ContextMenuStrip();
        for(int i=0;i<names.Length;i++){
            int n=i;menu.Items.Add(names[n],null,(o,e)=>{lang=n;Translate();});
        }
        ActionButton(languages,476,28,142,false,(o,e)=>menu.Show(languages,0,36));
        Caption(intro,30,75,590,28,14,false,sub);
        Caption(location,30,119,580,26,15,true,pink);
        var box=new Panel{BackColor=surface};Place(box,32,151,459,36);
        folder.BorderStyle=BorderStyle.None;folder.ForeColor=light;folder.BackColor=surface;
        folder.Text=DefaultPath;folder.SetBounds(10,8,437,20);box.Controls.Add(folder);
        ActionButton(browse,501,151,117,false,(s,e)=>{
            using(var f=new FolderBrowserDialog{SelectedPath=folder.Text,Description=location.Text}){
                if(f.ShowDialog(this)==DialogResult.OK)folder.Text=f.SelectedPath;
            }
        });
        Caption(panels,30,211,590,27,15,true,pink);
        Caption(prefs,30,335,590,27,15,true,pink);
        for(int i=0;i<7;i++){
            int n=i%4;
            var c=choices[i]=new CheckBox{FlatStyle=FlatStyle.Flat,Cursor=Cursors.Hand,UseMnemonic=false};
            c.FlatAppearance.CheckedBackColor=surface;c.FlatAppearance.MouseOverBackColor=surface;
            Place(c,33+(n%2)*304,(i<4?245:370)+(n/2)*36,284,32);
        }
        choices[6].Checked=true;
        Caption(status,30,454,590,42,13,false,sub);
        Place(progress,32,494,586,5);progress.Visible=false;progress.Style=ProgressBarStyle.Marquee;
        ActionButton(cancel,350,511,119,false,(s,e)=>Close());
        ActionButton(install,481,511,137,true,Install);
        CancelButton=cancel;
        Translate();
        FormClosing+=(s,e)=>{if(working)e.Cancel=true;};
    }
    protected override void OnPaint(PaintEventArgs e){
        base.OnPaint(e);
        using(var p=new Pen(surface))foreach(int y in new[]{204,328,450})e.Graphics.DrawLine(p,32,y,618,y);
    }
    void Translate(){
        languages.Text=names[lang]+"      ▾";
        title.Text=T("Install Yozakura","Zainstaluj Yozakurę","Installer Yozakura");
        intro.Text=T("Only your Windows account will use this installation.","Program zostanie zainstalowany tylko dla Twojego konta Windows.","Cette installation est réservée à votre compte Windows.");
        location.Text=T("Install folder","Folder instalacji","Dossier d’installation");
        browse.Text=T("Browse…","Wybierz…","Parcourir…");
        panels.Text=T("Which panels should Yozakura open?","Które panele ma otwierać Yozakura?","Quels panneaux voulez-vous ouvrir avec Yozakura ?");
        choices[0].Text=T("Start and Search","Start i wyszukiwanie","Démarrer et recherche");
        choices[1].Text=T("Quick settings and mixer","Szybkie ustawienia i mikser","Réglages rapides et mélangeur");
        choices[2].Text=T("Clipboard history","Historia schowka","Historique du presse-papiers");
        choices[3].Text=T("Notifications and calendar","Powiadomienia i kalendarz","Notifications et calendrier");
        prefs.Text=T("Shortcuts and startup","Skróty i uruchamianie","Raccourcis et démarrage");
        choices[4].Text=T("Create a desktop shortcut","Utwórz skrót na pulpicie","Créer un raccourci sur le bureau");
        choices[5].Text=T("Start when I sign in","Uruchamiaj po zalogowaniu","Lancer à la connexion");
        choices[6].Text=T("Launch after installation","Uruchom po instalacji","Lancer après l’installation");
        cancel.Text=T("Cancel","Anuluj","Annuler");
        install.Text=T("Install","Zainstaluj","Installer");
        status.Text=T("Leave all four panels unchecked to keep the Windows menus.","Zostaw cztery panele odznaczone, aby zachować menu Windows.","Laissez les quatre cases décochées pour garder les menus Windows.");
    }
    int Mask(){
        int value=0;for(int i=0;i<4;i++)if(choices[i].Checked)value|=1<<i;return value;
    }
    string Properties(string target){
        return "INSTALLDIR=\""+target+"\" LOCALE="+new[]{"en","pl","fr"}[lang]+" PANELS="+Mask()
            +" DESKTOPLINK="+(choices[4].Checked?1:0)+" SIGNINLINK="+(choices[5].Checked?1:0)+" REBOOT=ReallySuppress";
    }
    static string Extract(){
        string path=Path.Combine(Path.GetTempPath(),"Yozakura-"+Guid.NewGuid().ToString("N")+".msi");
        using(var stream=Assembly.GetExecutingAssembly().GetManifestResourceStream("Yozakura.msi"))
        using(var file=new FileStream(path,FileMode.CreateNew,FileAccess.Write,FileShare.None))stream.CopyTo(file);
        return path;
    }
    static uint RunInstall(string props){
        string path=Extract();
        try{
            uint old=MsiSetInternalUI(2,IntPtr.Zero);
            try{return MsiInstallProduct(path,props);}
            finally{MsiSetInternalUI(old,IntPtr.Zero);}
        }finally{try{File.Delete(path);}catch(IOException){}}
    }
    void Busy(bool state){
        working=state;progress.Visible=state;
        foreach(Control item in Controls)if(item!=progress&&item!=status)item.Enabled=!state;
    }
    async void Install(object sender,EventArgs args){
        if(finished){Close();return;}
        if(working)return;
        string path=folder.Text.Trim().TrimEnd('\\');
        try{
            if(!Path.IsPathRooted(path)||path.Length<4||path[1]!=':'||path[2]!='\\'||path.Contains("\"")||path.IndexOfAny(Path.GetInvalidPathChars())>=0)
                throw new ArgumentException();
            path=Path.GetFullPath(path);
            if(path.Length>220||path.Length<=3||File.Exists(path))throw new ArgumentException();
        }catch{status.Text=T("Choose a local folder.","Wybierz folder na dysku lokalnym.","Choisissez un dossier local.");return;}
        if(MsiQueryProductState(Product)==5){
            status.Text=T("This version is already installed. Open Yozakura from Start.","Ta wersja jest już zainstalowana. Otwórz Yozakurę z menu Start.","Cette version est déjà installée. Ouvrez Yozakura depuis Démarrer.");return;
        }
        string exe=Path.Combine(path,"Yozakura.exe");
        if(File.Exists(exe)||Directory.Exists(exe)){
            status.Text=T("Yozakura.exe already exists here. Choose another folder.","W tym folderze jest już Yozakura.exe. Wybierz inny folder.","Yozakura.exe existe déjà ici. Choisissez un autre dossier.");return;
        }
        string props=Properties(path);
        Busy(true);status.Text=T("Installing Yozakura…","Instalowanie Yozakury…","Installation de Yozakura…");
        uint result;
        try{result=await Task.Run(()=>RunInstall(props));}
        catch(Exception ex){Busy(false);status.Text=ex.Message;return;}
        if(result!=0&&result!=3010){
            Busy(false);
            status.Text=T("Windows Installer could not finish. Error ","Instalacja nie powiodła się. Kod błędu ","Échec de l’installation. Code ")+result+". "+new System.ComponentModel.Win32Exception((int)result).Message;
            return;
        }
        working=false;finished=true;install.Enabled=true;cancel.Visible=false;
        progress.Style=ProgressBarStyle.Continuous;progress.Value=100;
        title.Enabled=true;install.Text=T("Finish","Zakończ","Terminer");
        title.Text=T("Yozakura is ready","Yozakura jest gotowa","Yozakura est prête");
        status.Text=T("Installed. You can uninstall Yozakura in Windows Settings under Apps.","Gotowe. Yozakurę odinstalujesz w ustawieniach Windows w sekcji Aplikacje.","Vous pouvez désinstaller Yozakura dans Paramètres Windows > Applications.");
        if(choices[6].Checked&&result==0){
            try{Process.Start(new ProcessStartInfo(exe,"--resume"){WorkingDirectory=path});Close();}
            catch{status.Text=T("Open Yozakura from Start.","Otwórz Yozakurę z menu Start.","Ouvrez Yozakura depuis Démarrer.");}
        }
    }
    [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
    [STAThread] static void Main(string[] args){
        SetProcessDPIAware();Application.EnableVisualStyles();
        using(var form=new Setup()){
            if(Array.IndexOf(args,"--check")>=0){
                form.FormBorderStyle=FormBorderStyle.None;
                form.ClientSize=new Size(650,568);
                var handle=form.Handle;
                foreach(Control item in form.Controls){handle=item.Handle;foreach(Control nested in item.Controls)handle=nested.Handle;}
                string payload=Extract();
                try{
                    if(new FileInfo(payload).Length<100000||form.Mask()!=0||form.choices[5].Checked)throw new InvalidDataException();
                    for(int i=0;i<3;i++){
                        form.lang=i;form.Translate();
                        form.folder.Text=@"%LOCALAPPDATA%\Programs\Yozakura";
                        using(var image=new Bitmap(form.Width,form.Height)){
                            form.DrawToBitmap(image,form.ClientRectangle);
                            if(args.Length==3&&args[1]=="--screens")image.Save(Path.Combine(args[2],"Setup-"+new[]{"en","pl","fr"}[i]+".png"));
                        }
                    }
                    for(int i=0;i<4;i++)form.choices[i].Checked=true;
                    if(form.Mask()!=15)throw new InvalidDataException();
                }finally{File.Delete(payload);}
                return;
            }
            Application.Run(form);
        }
    }
}
