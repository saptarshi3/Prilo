use std::ptr::null_mut;
include!("panel.rs");
#[path="monitors.rs"] mod monitors;
type H = isize;
type Proc = unsafe extern "system" fn(H,u32,usize,H)->H;
#[repr(C)]
struct Class {
    style:u32, proc:Proc, extra:i32, window_extra:i32, instance:H, icon:H,
    cursor:H, background:H, menu:*const u16, name:*const u16,
}
#[repr(C)]
#[derive(Default)]
struct Message {
    hwnd:H, id:u32, w:usize, l:H, time:u32, x:i32, y:i32, private:u32,
}
#[link(name="user32")]
extern "system" {
    fn GetKeyState(key:i32)->i16;
    fn PostMessageW(h:H,m:u32,w:usize,l:H)->i32;
    fn SystemParametersInfoW(action:u32,param:u32,data:*mut i32,flags:u32)->i32;
    fn SetClassLongPtrW(h:H,index:i32,value:H)->H;
    fn RegisterClassW(class:*const Class)->u16;
    fn CreateWindowExW(ex:u32,class:*const u16,title:*const u16,style:u32,x:i32,y:i32,width:i32,height:i32,parent:H,id:H,module:H,data:*mut u8)->H;
    fn DefWindowProcW(h:H,m:u32,w:usize,l:H)->H;
    fn GetMessageW(msg:*mut Message,h:H,min:u32,max:u32)->i32;
    fn TranslateMessage(msg:*const Message)->i32;
    fn DispatchMessageW(msg:*const Message)->H;
    fn LoadIconW(instance:H,name:usize)->H;
    fn RegisterHotKey(h:H,id:i32,mods:u32,key:u32)->i32;
    fn ShowWindow(h:H,n:i32)->i32;
    fn IsWindowVisible(h:H)->i32;
    fn SetForegroundWindow(h:H)->i32;
    fn SetFocus(h:H)->H;
    fn GetSystemMetrics(n:i32)->i32;
    fn GetWindowTextW(h:H,s:*mut u16,n:i32)->i32;
    fn SendMessageW(h:H,m:u32,w:usize,l:H)->H;
    fn GetDlgItem(h:H,id:i32)->H;
    fn PostQuitMessage(code:i32);
    fn SetWindowPos(h:H,after:H,x:i32,y:i32,width:i32,height:i32,flags:u32)->i32;
    fn LoadCursorW(instance:H,id:usize)->H;
    fn SetTimer(h:H,id:usize,ms:u32,callback:usize)->usize;
    fn KillTimer(h:H,id:usize)->i32;
}
#[link(name="kernel32")]
extern "system" {fn GetModuleHandleW(name:*const u16)->H;}
#[link(name="gdi32")]
extern "system" {
    fn CreateFontW(height:i32,width:i32,esc:i32,orient:i32,weight:i32,italic:u32,underline:u32,strike:u32,charset:u32,out:u32,clip:u32,quality:u32,pitch:u32,name:*const u16)->H;
    fn DeleteObject(h:H)->i32;
}
#[link(name="shell32")]
extern "system" {fn ShellExecuteW(h:H,verb:*const u16,path:*const u16,args:*const u16,dir:*const u16,show:i32)->H;}
fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
unsafe extern "system" fn window(h:H,m:u32,w:usize,l:H)->H {
    match m {
        15 => {frame(h);return 0;}
        5 => {shape(h);InvalidateRect(h,std::ptr::null(),0);return 0;}
        0x2c if w==2 && l!=0 => { *((l as *mut u32).add(4))=56; return 1;}
        0x2b if w==5 && l!=0 => {
            let d=&*(l as *const DrawItem);
            THEME.with(|t|{
                FillRect(d.dc,&d.rect,t.brush);
                SetBkMode(d.dc,1);
                SetTextColor(d.dc,t.muted);
                let old=SelectObject(d.dc,t.symbol);
                let mut bounds=d.rect;
                DrawTextW(d.dc,wide("\u{e721}").as_ptr(),-1,&mut bounds,37);
                SelectObject(d.dc,old);
            });
            return 1;
        }
        0x133 | 0x134 | 0x138 => return THEME.with(|theme| {
            SetTextColor(w as H,if l==GetDlgItem(h,1) {theme.text}else{theme.muted});
            SetBkColor(w as H,theme.surface);
            theme.brush
        }),
        0x2b if w==2 && l!=0 => {
            THEME.with(|theme|theme.draw(&*(l as *const DrawItem)));
            return 1;
        }
        2 => PostQuitMessage(0),
        // Child WM_COMMAND notifications are delivered synchronously, outside GetMessage.
        0x111 if w==3 => {PostMessageW(h,0x8001,w,l);}
        0x111 if w>>16==0x300 => {InvalidateRect(l,std::ptr::null(),1);SetTimer(h,1,90,0);}
        6 if w&65535==0 => {ShowWindow(h,0);}
        _ => return DefWindowProcW(h,m,w,l),
    }
    0
}
pub fn run(search:fn(&str)->Vec<(String,String)>) {
 unsafe {
    let module=GetModuleHandleW(std::ptr::null());
    let name=wide("PriloLauncher");
    let class=Class{style:0,proc:window,extra:0,window_extra:0,instance:module,icon:LoadIconW(module,1),cursor:LoadCursorW(0,32512),background:THEME.with(|t|t.brush),menu:std::ptr::null(),name:name.as_ptr()};
    assert_ne!(RegisterClassW(&class),0);
    let mut pointer=monitors::Pointer::new();
    let width=720.min(GetSystemMetrics(0)-24);
    let h=CreateWindowExW(0x88,name.as_ptr(),wide("Prilo").as_ptr(),0x82000000,(GetSystemMetrics(0)-width)/2,GetSystemMetrics(1)/5,width,76,0,0,module,null_mut());
    assert_ne!(h,0);
    let mut width=pointer.place(h,76);
    SetTimer(h,4,1000,0);
    glass(h);
    let mut motion=Motion::new(width,76);
    motion.reveal(h);
    let child=|kind:&str,title:&str,style:u32,x,y,b,d,id| CreateWindowExW(0,wide(kind).as_ptr(),wide(title).as_ptr(),0x50000000|style,x,y,b,d,h,id,module,null_mut());
    let edit=child("EDIT","",128,64,17,width-94,38,1);
    let list=child("LISTBOX","",0x161,10,76,width-20,520,2);
    let lens=child("STATIC","\u{e721}",13,18,15,34,38,5);

    let status=child("STATIC","",0x201,16,80,width-32,28,4);
    let mut fonts=vec![];
    for (control,size) in [(status,13),(edit,25),(list,18)] {
        let font=CreateFontW(-size,0,0,0,400,0,0,0,1,0,0,5,0,wide("Segoe UI Variable Text").as_ptr());
        fonts.push(font);
        SendMessageW(control,48,font as usize,1);
    }
    let lens_font=font(25,400,"Segoe MDL2 Assets");
    fonts.push(lens_font);
    SendMessageW(lens,48,lens_font as usize,1);
    SetWindowSubclass(edit,hint,1,0);
    SendMessageW(list,0x1a0,0,56);
    let hotkey=RegisterHotKey(h,1,0x4001,32)!=0;
    if !hotkey {eprintln!("Alt+Space unavailable");}
    ShowWindow(h,5);
    SetForegroundWindow(h);
    SetFocus(edit);
    let mut msg=Message::default();
    let mut rows:Vec<(String,String)>=Vec::new();

    let mut previous=String::new();
    let mut scanned=crate::index::ready();
    if !scanned {SetTimer(h,3,400,0);}
    let update=|_count:usize|{
        SendMessageW(status,12,0,wide("").as_ptr() as H);
    };
    update(0);
    let mut pressed:Option<crate::Row>=None;
    while GetMessageW(&mut msg,0,0,0)>0 {
        if msg.id==0x113 && msg.w==4 {pointer.poll();continue;}
        let completed=msg.id==0x113 && msg.w==3;
        if completed {
            if scanned || !crate::index::ready(){continue;}
            KillTimer(h,3);
            scanned=true;
        }
        if msg.id==0x113 && msg.w==2 {
            motion.frame(h);
            continue;
        }
        if msg.id==0x312 {
            if IsWindowVisible(h)!=0 {ShowWindow(h,0);} else {
                width=pointer.place(h,motion.target);
                motion.width=width;
                SetWindowPos(edit,0,64,17,width-94,38,4);
                SetWindowPos(list,0,10,76,width-20,if rows.len()>8{512}else{rows.iter().enumerate().map(|(i,_)|SendMessageW(list,0x1a1,i,0) as i32).sum()},4);
                motion.reveal(h);
                ShowWindow(h,5);
                SetForegroundWindow(h);
                SetFocus(edit);
                SendMessageW(edit,177,0,-1);
            }
            continue;
        }
        if msg.id==0x8001 && msg.w&65535==3 {break;}

        let enter=msg.id==256 && msg.w==13;
        let navigate = msg.id==256 && matches!(msg.w,33|34|38|40);
        if completed || (msg.id==0x113 && msg.w==1) || ((enter || navigate) && KillTimer(h,1)!=0) {
            KillTimer(h,1);

            let mut buf=[0u16;1024];
            let len=GetWindowTextW(edit,buf.as_mut_ptr(),1024);
            let query=String::from_utf16_lossy(&buf[..len as usize]);
            if completed || query!=previous {
            let restore=if completed && query==previous {
                rows.get(SendMessageW(list,0x188,0,0) as usize).cloned()
            }else{None};
            previous=query.clone();
            rows=if query.trim().is_empty(){vec![]}else{search(query.trim())};

            SendMessageW(list,11,0,0);
            SendMessageW(list,0x184,0,0);
            let mut group="";
            let mut height=0;
            for (i,(title,path)) in rows.iter().enumerate() {
                let kind=category(path);
                let heading=if kind!=group{kind}else{""};
                group=kind;
                let size=if heading.is_empty(){56}else{88};
                if i<8{height+=size;}
                let line=format!("{title}\t{path}\t{heading}");
                SendMessageW(list,0x180,0,wide(&line).as_ptr() as H);
                SendMessageW(list,0x1a0,i,size as H);
            }
            let selected=restore.and_then(|old|rows.iter().position(|row|row==&old)).unwrap_or(0);
            SendMessageW(list,0x186,selected,0);
            SendMessageW(list,11,1,0);
            let height=if rows.len()>8{512}else{height};
            SetWindowPos(list,0,10,76,width-20,height,4);
            SetWindowPos(status,0,22,77+height,width-44,22,4);
            motion.resize(h,if rows.is_empty(){70}else if rows.iter().any(|(_,path)|path.starts_with("pref:")){110+height}else{89+height});
            InvalidateRect(list,std::ptr::null(),0);
            update(rows.len());
            }
            if !enter && !navigate {continue;}
        }
        // Activate on release only when both ends of the click hit the same result.
        // Native selection changes also occur during keyboard navigation and dragging.
        if msg.hwnd==list && matches!(msg.id,0x201|0x203){
            pressed=hit_row(list,msg.l,&rows).cloned();
        }
        let click=if msg.id==0x202 {
            let down=pressed.take();
            if msg.hwnd==list {
                DispatchMessageW(&msg);
                update(rows.len());
                down.is_some() && down.as_ref()==hit_row(list,msg.l,&rows)
                    && down.as_ref()==rows.get(SendMessageW(list,0x188,0,0) as usize)
            }else{false}
        }else{false};
        if enter || click {
            let index=SendMessageW(list,0x188,0,0) as usize;
            if let Some((title,path))=rows.get(index){
                if path=="pref:quit" {break;}
                if let Some(value)=path.strip_prefix("pref:") {
                    let applied=if value.starts_with("startup-"){crate::settings::apply(value)}else{crate::preferences::apply(value,true)};
                    let label=if !applied{"Could not save preferences"}
                        else if matches!(value,"light"|"dark"){"Theme saved. Reopen Prilo to apply."}
                        else if value.starts_with("startup-"){
                            match (value,crate::settings::registered()){
                                ("startup-on",Some(true))=>"Enabled: Prilo will launch at sign-in.",
                                ("startup-off",Some(false))=>"Disabled: Prilo will not launch at sign-in.",
                                _=>"Unable to verify startup. Check Windows Startup Apps."
                            }
                        }else {"Search engine saved"};
                    if value.starts_with("startup-"){
                        let action=if crate::settings::registered()==Some(true){"Launch at sign-in   (enabled)"}else{"Launch at sign-in"};
                        if let Some(i)=rows.iter().position(|(_,p)|p=="pref:startup-on"){
                            rows[i].0=format!("Startup   \u{b7}   {action}");
                            let line=format!("{}\tpref:startup-on\t",rows[i].0);
                            SendMessageW(list,0x182,i,0);
                            SendMessageW(list,0x181,i,wide(&line).as_ptr() as H);
                            SendMessageW(list,0x1a0,i,56);
                            SendMessageW(list,0x186,index,0);
                        }
                    }
                    SendMessageW(status,12,0,wide(label).as_ptr() as H);
                    SetFocus(edit);
                    SendMessageW(edit,177,0,-1);
                    continue;
                }
                if path.is_empty(){
                    let label=if crate::preferences::copy(h,title.trim_start_matches("= ")){"Copied to clipboard"}else{"Clipboard unavailable"};
                    SendMessageW(status,12,0,wide(label).as_ptr() as H);
                    continue;
                }
                if !path.is_empty() && ShellExecuteW(h,std::ptr::null(),wide(path).as_ptr(),std::ptr::null(),std::ptr::null(),1)>32 {crate::history::record(path); ShowWindow(h,0);}
            }
            continue;
        }
        if msg.id==256 {
            match msg.w {
                65 if GetKeyState(17)<0 => {SetFocus(edit);SendMessageW(edit,177,0,-1);continue;}
                81 if GetKeyState(17)<0 => {ShowWindow(h,0);continue;}
                27 => {ShowWindow(h,0);continue;}
                33|34|38|40 => {
                    if rows.is_empty(){continue;}
                    let current=SendMessageW(list,0x188,0,0) as i32;
                    let delta=match msg.w {33=>-8,34=>8,38=>-1,_=>1};
                    let next=(current+delta).clamp(0,rows.len() as i32-1);
                    SendMessageW(list,0x186,next as usize,0);
                    let top=SendMessageW(list,0x18e,0,0) as i32;
                    let first=top.clamp((next-7).max(0),next);
                    SendMessageW(list,0x197,first as usize,0);
                    InvalidateRect(list,std::ptr::null(),0);
            update(rows.len());
                    continue;}
                _ if msg.hwnd==list => {SetFocus(edit);msg.hwnd=edit;}
                _=>{}
            }
        }
        if msg.hwnd==list && msg.id==0x202 {continue;}
        TranslateMessage(&msg);
        DispatchMessageW(&msg);

    }
    for font in fonts {DeleteObject(font);}
 }
}


#[repr(C)]
#[derive(Clone,Copy)]
struct Rect {left:i32,top:i32,right:i32,bottom:i32}
#[repr(C)]
struct DrawItem {kind:u32,id:u32,item:u32,action:u32,state:u32,control:H,dc:H,rect:Rect,data:usize}
#[link(name="user32")]
extern "system" {
    fn FillRect(dc:H,r:*const Rect,brush:H)->i32;
    fn DrawTextW(dc:H,text:*const u16,n:i32,r:*mut Rect,flags:u32)->i32;
    fn InvalidateRect(hwnd:H,r:*const Rect,erase:i32)->i32;
}
#[link(name="gdi32")]
extern "system" {
    fn CreateSolidBrush(color:u32)->H;
    fn SetTextColor(dc:H,color:u32)->u32;
    fn SetBkColor(dc:H,color:u32)->u32;
    fn SetBkMode(dc:H,mode:i32)->i32;
    fn SelectObject(dc:H,obj:H)->H;
    fn RoundRect(dc:H,x:i32,y:i32,right:i32,bottom:i32,rx:i32,ry:i32)->i32;
    fn GetStockObject(id:i32)->H;
}
#[link(name="kernel32")]
extern "system" {
    fn LoadLibraryW(name:*const u16)->H;
    fn GetProcAddress(module:H,name:*const u8)->H;
    fn FreeLibrary(module:H)->i32;
}
// A single timer tracks the current visual height. A new query redirects
// the current transition without delaying input or changing list selection.
struct Motion {
    width:i32, height:i32, from:i32, target:i32,
    started:std::time::Instant, duration:f32, enabled:bool,
}
impl Motion {
    unsafe fn new(width:i32,height:i32)->Self{
        let mut enabled=1;
        SystemParametersInfoW(0x1042,0,&mut enabled,0);
        Self{width,height,from:height,target:height,started:std::time::Instant::now(),duration:0.0,enabled:enabled!=0}
    }
    unsafe fn reveal(&mut self,h:H){
        if self.enabled {
            self.height=(self.target-32).max(1);
            SetWindowPos(h,0,0,0,self.width,self.height,0x16);
            self.resize(h,self.target);
        }
    }
    unsafe fn resize(&mut self,h:H,target:i32){
        self.from=self.height;
        self.target=target;
        self.started=std::time::Instant::now();
        self.duration=if self.enabled && self.from!=target && SetTimer(h,2,15,0)!=0 {0.18}else{0.0};
        self.frame(h);
    }
    unsafe fn frame(&mut self,h:H){
        let t=if self.duration>0.0 {(self.started.elapsed().as_secs_f32()/self.duration).min(1.0)}else{1.0};
        let ease=1.0-(1.0-t).powi(4);
        self.height=self.from+((self.target-self.from) as f32*ease).round() as i32;
        SetWindowPos(h,0,0,0,self.width,self.height,0x16);
        if t>=1.0 {KillTimer(h,2);}
    }
}

// Windows 11 22H2+ transient backdrop (desktop acrylic). Windows 10
// falls back to the tinted accent policy, or the opaque class brush.
unsafe fn glass(h:H){
    let lib=LoadLibraryW(wide("dwmapi.dll").as_ptr());
    if lib==0{return;}
    let ptr=GetProcAddress(lib,b"DwmSetWindowAttribute\0".as_ptr());
    if ptr!=0 {
        let set:unsafe extern "system" fn(H,u32,*const i32,u32)->i32=std::mem::transmute(ptr);
        set(h,33,&2,4);
        let dark=i32::from(std::env::var("PRILO_THEME").as_deref()!=Ok("light"));
        set(h,20,&dark,4);
        let extend=GetProcAddress(lib,b"DwmExtendFrameIntoClientArea\0".as_ptr());
        if extend!=0 && set(h,38,&3,4)>=0 {
            let extend:unsafe extern "system" fn(H,*const i32)->i32=std::mem::transmute(extend);
            if extend(h,[-1i32;4].as_ptr())>=0 {
                // The zero-alpha black frame exposes the live compositor.
                SetClassLongPtrW(h,-10,GetStockObject(4));
                FreeLibrary(lib);
                return;
            }
        }
        let user=GetModuleHandleW(wide("user32.dll").as_ptr());
        let accent=GetProcAddress(user,b"SetWindowCompositionAttribute\0".as_ptr());
        if accent!=0 {
            #[repr(C)]
            struct Composition { attribute:u32, data:*const u32, size:usize }
            let apply:unsafe extern "system" fn(H,*const Composition)->i32=std::mem::transmute(accent);
            let tint=if dark!=0 {0x882b2018}else{0x94fffaf8};
            let policy=[4u32,2,tint,0];
            let config=Composition{attribute:19,data:policy.as_ptr(),size:16};
            if apply(h,&config)!=0 {SetClassLongPtrW(h,-10,GetStockObject(4));}
        }
    }
    FreeLibrary(lib);
}
struct Theme {
    surface:u32, text:u32, muted:u32, accent:u32, selected:u32, brush:H,
    title:H, detail:H, symbol:H,
}
unsafe fn font(size:i32,weight:i32,family:&str)->H {
    CreateFontW(-size,0,0,0,weight,0,0,0,1,0,0,5,0,wide(family).as_ptr())
}
impl Theme {
    unsafe fn new()->Self {
        let light=std::env::var("PRILO_THEME").as_deref()==Ok("light");
        let (surface,text,muted,accent,selected)=if light {
            (0,0x241811,0x504137,0x71533a,0xd86308)
        } else {
            (0,0xffffff,0xeee7e3,0xfff8ec,0xd86308)
        };
        Self{surface,text,muted,accent,selected,brush:CreateSolidBrush(surface),
            title:font(16,600,"Segoe UI Variable Text"),detail:font(13,400,"Segoe UI Variable Text"),symbol:font(21,400,"Segoe MDL2 Assets")}
    }
    unsafe fn draw(&self,d:&DrawItem){
        let dc=d.dc;
        let mut r=d.rect;
        FillRect(dc,&r,self.brush);
        if d.item==u32::MAX{return;}
        let selected=d.state&1!=0;
        let len=SendMessageW(d.control,0x18a,d.item as usize,0);
        if len<0{return;}
        let mut buffer=vec![0u16;len as usize+1];
        SendMessageW(d.control,0x189,d.item as usize,buffer.as_mut_ptr() as H);
        let line=String::from_utf16_lossy(&buffer[..len as usize]);
        let (title,path)=line.split_once('\t').unwrap_or((&line,""));
        let (path,heading)=path.split_once('\t').unwrap_or((path,""));
        SetBkMode(dc,1);
        if !heading.is_empty(){
            let mut cap=Rect{left:12,top:r.top+4,right:r.right-10,bottom:r.top+32};
            let old=SelectObject(dc,self.detail);
            SetTextColor(dc,self.muted);
            DrawTextW(dc,wide(heading).as_ptr(),-1,&mut cap,0x824);
            SelectObject(dc,old);
            r.top+=32;
        }
        if selected {
            let brush=CreateSolidBrush(self.selected);
            let old=SelectObject(dc,brush);
            let pen=SelectObject(dc,GetStockObject(8));
            RoundRect(dc,r.left,r.top+1,r.right,r.bottom-1,26,26);
            SelectObject(dc,pen);
            SelectObject(dc,old);
            DeleteObject(brush);
        }
        let detail=description(title,path);
        SetBkMode(dc,1);
        let paint=|s:&str,f:H,color:u32,x,y,end,height|{
            let old=SelectObject(dc,f);
            SetTextColor(dc,color);
            let mut bounds=Rect{left:x,top:r.top+y,right:end,bottom:r.top+y+height};
            DrawTextW(dc,wide(s).as_ptr(),-1,&mut bounds,0x8824);
            SelectObject(dc,old);
        };
        let fg=if selected{0xffffff}else{self.text};
        let sub=if selected{0xfff6ee}else{self.muted};
        if !icon(dc,path,r.top){
            let glyph=if path.starts_with("http"){"\u{e774}"}else if path.is_empty(){"\u{e8ef}"}else{"\u{e713}"};
            paint(glyph,self.symbol,if selected{fg}else{self.accent},22,0,53,56);
        }
        paint(title.strip_suffix(".lnk").unwrap_or(title),self.title,fg,61,6,r.right-18,23);
        paint(&detail,self.detail,sub,61,28,r.right-18,20);
    }
}
thread_local!{static THEME: Theme=unsafe{Theme::new()};}
impl Drop for Theme {
    fn drop(&mut self){unsafe{for object in [self.brush,self.title,self.detail,self.symbol]{DeleteObject(object);}}}
}




unsafe fn hit_row<'a>(list:H,point:H,rows:&'a [crate::Row])->Option<&'a crate::Row>{
    let hit=SendMessageW(list,0x1a9,0,point);
    if hit>>16!=0{return None;}
    let index=hit as usize;
    let row=rows.get(index)?;
    let mut bounds:Rect=std::mem::zeroed();
    if SendMessageW(list,0x198,index,&mut bounds as *mut Rect as H)<0{return None;}
    let y=(point>>16) as i16 as i32;
    // The optional 32-pixel section heading belongs to the item's layout.
    (y>=bounds.bottom-56 && y<bounds.bottom).then_some(row)
}
