#[repr(C)]
struct ShellInfo { icon:H, index:i32, attributes:u32, name:[u16;260], kind:[u16;80] }
#[link(name="shell32")]
extern "system" {fn SHGetFileInfoW(path:*const u16,attr:u32,info:*mut ShellInfo,size:u32,flags:u32)->usize;}
#[link(name="user32")]
extern "system" {
    fn DrawIconEx(dc:H,x:i32,y:i32,icon:H,width:i32,height:i32,step:u32,brush:H,flags:u32)->i32;
    fn DestroyIcon(icon:H)->i32;
    fn BeginPaint(hwnd:H,paint:*mut PaintData)->H;
    fn EndPaint(hwnd:H,paint:*const PaintData)->i32;
    fn GetClientRect(hwnd:H,rect:*mut Rect)->i32;


    fn SetWindowRgn(hwnd:H,rgn:H,redraw:i32)->i32;
}
#[link(name="gdi32")]
extern "system" {
    fn CreateRoundRectRgn(x:i32,y:i32,w:i32,h:i32,rx:i32,ry:i32)->H;
}
unsafe fn shape(h:H){
    let mut r=Rect{left:0,top:0,right:0,bottom:0};
    GetClientRect(h,&mut r);
    let region=CreateRoundRectRgn(0,0,r.right+1,r.bottom+1,54,54);
    if region!=0 && SetWindowRgn(h,region,1)==0 {DeleteObject(region);}
}

fn category(path:&str)->&'static str{
    if path.starts_with("shell:AppsFolder"){return "Applications";}
    if path.starts_with("http") || path.is_empty() || path.starts_with("pref:"){return "";}
    if path.starts_with("ms-settings:") || path.starts_with("shell:") || path.to_lowercase().contains("\\windows\\system32\\"){"System & Settings"}
    else if path.to_lowercase().ends_with(".lnk"){"Applications"}
    else {"Files & Folders"}
}
fn description<'a>(title:&str,path:&'a str)->String{
    if path.starts_with("shell:AppsFolder"){return "Application".into();}
    if path.starts_with("http"){
        return if path.contains("/search?") || path.contains("duckduckgo.com/?") {
            let engine=if path.contains("bing.com/"){"Bing"}else if path.contains("duckduckgo.com/"){"DuckDuckGo"}else{"Google"};
            format!("{engine} · opens in your default browser")
        }else{path.to_string()};
    }
    if path.starts_with("pref:"){return "Prism settings".into();}
    if path.is_empty(){return "Enter to copy".into();}
    if let Some(alias)=include_str!("catalog.tsv").lines().find_map(|line|{
        let mut f=line.split('\t');
        let tr=f.next()?;let en=f.next()?;let command=f.next()?;
        if (en==title || tr==title) && path.to_lowercase().ends_with(&command.to_lowercase()){
            Some(if title==en{tr}else{en})
        }else{None}
    }){
        let kind=if path.starts_with("ms-settings:"){"Settings"}else{"Windows tool"};
        return format!("{kind} · {alias}");
    }
    std::path::Path::new(path).parent().map(|p|p.display().to_string()).unwrap_or_else(||path.into())
}
unsafe fn icon(dc:H,path:&str,y:i32)->bool{
    if !std::path::Path::new(path).is_absolute(){return false;}
    let mut info:ShellInfo=std::mem::zeroed();
    let flags=if crate::index::is_app(path) || path.ends_with(".msc"){0x100}else{0x110};
    if SHGetFileInfoW(wide(path).as_ptr(),128,&mut info,std::mem::size_of::<ShellInfo>() as u32,flags)==0 || info.icon==0{return false;}
    let ok=DrawIconEx(dc,14,y+10,info.icon,36,36,0,0,3);
    DestroyIcon(info.icon);
    ok!=0
}

#[repr(C)]
struct PaintData{dc:H,erase:i32,area:Rect,restore:i32,update:i32,space:[u8;32]}
unsafe fn frame(h:H){
    let mut data:PaintData=std::mem::zeroed();
    let dc=BeginPaint(h,&mut data);
    let mut rect=data.area;
    GetClientRect(h,&mut rect);
    THEME.with(|t|{
        FillRect(dc,&rect,t.brush);
        if rect.bottom>76 {
            let separator=CreateSolidBrush(if t.text==0xffffff{0x39312c}else{0x9b8d85});
            let line=Rect{left:20,top:68,right:rect.right-20,bottom:69};
            FillRect(dc,&line,separator);
            DeleteObject(separator);
        }
    });
    EndPaint(h,&data);
}
#[link(name="comctl32")]
extern "system"{
    fn SetWindowSubclass(h:H,callback:unsafe extern "system" fn(H,u32,usize,H,usize,usize)->H,id:usize,data:usize)->i32;
    fn DefSubclassProc(h:H,m:u32,w:usize,l:H)->H;
}
#[link(name="user32")]
extern "system"{
    fn GetDC(h:H)->H;
    fn ReleaseDC(h:H,dc:H)->i32;
    fn HideCaret(h:H)->i32;
    fn ShowCaret(h:H)->i32;
}
unsafe extern "system" fn hint(h:H,m:u32,w:usize,l:H,_:usize,_:usize)->H{
    let result=DefSubclassProc(h,m,w,l);
    if m==15 && SendMessageW(h,14,0,0)==0{
        let dc=GetDC(h);
        if dc!=0 {
            HideCaret(h);
            let old=SelectObject(dc,SendMessageW(h,49,0,0));
            SetBkMode(dc,1);
            THEME.with(|theme|{SetTextColor(dc,if theme.text==0xffffff{0xada9a6}else{0x69615a});});
            let mut area=Rect{left:5,top:0,right:0,bottom:0};
            GetClientRect(h,&mut area);
            area.left=5;
            DrawTextW(dc,wide("Search Prism").as_ptr(),-1,&mut area,0x820);
            SelectObject(dc,old);
            ReleaseDC(h,dc);
            ShowCaret(h);
        }
    }
    result
}
