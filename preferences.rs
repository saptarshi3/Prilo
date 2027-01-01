use std::path::PathBuf;
fn file()->Option<PathBuf>{
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Prilo").join("preferences.txt"))
}
pub fn load(){
    if let Some(text)=file().and_then(|path|std::fs::read_to_string(path).ok()){
        for line in text.lines(){apply(line,false);}
    }
}

pub fn options(q:&str)->Vec<(String,String)>{
    let mut rows:Vec<_>=["Google","Bing","DuckDuckGo","Light","Dark"].iter().filter(|name|name.to_lowercase().contains(q))
        .map(|name|{
            let group=if matches!(*name,"Light"|"Dark"){"Theme"}else{"Search engine"};
            (format!("{group}   ·   {name}"),format!("pref:{}",name.to_lowercase()))
        }).collect();
    rows.extend(crate::settings::options().into_iter().filter(|(title,_)|crate::settings::matches_query(title,q)));
    if "quit prilo".contains(q){rows.push(("Quit Prilo".into(),"pref:quit".into()));}
    rows
}

pub fn apply(value:&str,save:bool)->bool{

    let key=match value {
        "google"|"bing"|"duckduckgo"=>"PRILO_ENGINE",
        "light"|"dark"=>"PRILO_THEME",
        _=>return false,
    };
    std::env::set_var(key,value);
    if !save{return true;}
    let Some(path)=file() else{return false};
    let engine=std::env::var("PRILO_ENGINE").unwrap_or_else(|_|"google".into());
    let theme=std::env::var("PRILO_THEME").unwrap_or_else(|_|"dark".into());
    std::fs::create_dir_all(path.parent().unwrap()).is_ok() && std::fs::write(path,format!("{engine}\n{theme}")).is_ok()
}

#[link(name="user32")]
extern "system" {
    fn OpenClipboard(hwnd:isize)->i32;
    fn EmptyClipboard()->i32;
    fn SetClipboardData(format:u32,data:isize)->isize;
    fn CloseClipboard()->i32;
}
#[link(name="kernel32")]
extern "system" {
    fn GlobalAlloc(flags:u32,bytes:usize)->isize;
    fn GlobalLock(mem:isize)->*mut u16;
    fn GlobalUnlock(mem:isize)->i32;
    fn GlobalFree(mem:isize)->isize;
}
pub unsafe fn copy(hwnd:isize,text:&str)->bool{
    let data:Vec<_>=text.encode_utf16().chain(Some(0)).collect();
    let mem=GlobalAlloc(2,data.len()*2);
    if mem==0{return false;}
    let ptr=GlobalLock(mem);
    if ptr.is_null(){GlobalFree(mem);return false;}
    std::ptr::copy_nonoverlapping(data.as_ptr(),ptr,data.len());
    GlobalUnlock(mem);
    if OpenClipboard(hwnd)==0{GlobalFree(mem);return false;}
    let ok=EmptyClipboard()!=0 && SetClipboardData(13,mem)!=0;
    CloseClipboard();
    if !ok{GlobalFree(mem);}
    ok
}
