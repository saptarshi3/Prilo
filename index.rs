use std::{env, fs, path::{Path, PathBuf}, sync::{Once, RwLock, atomic::{AtomicBool,Ordering}}, thread, time::Duration};

#[derive(Clone)]
struct Entry {
    end: u32,
    parent: u32,
    app: bool,
}

struct Index {
    names: String,
    rows: Vec<Entry>,
}

static INDEX: RwLock<Index> = RwLock::new(Index { names: String::new(), rows: Vec::new() });
static START: Once = Once::new();
static READY: AtomicBool = AtomicBool::new(false);
pub fn ready() -> bool { READY.load(Ordering::Acquire) }
pub fn count() -> usize { INDEX.read().unwrap_or_else(|e|e.into_inner()).rows.iter().filter(|row| row.parent != ROOT).count() }
const ROOT: u32 = u32::MAX;

pub fn is_app(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_,ext)| {
        ["lnk", "exe", "appref-ms"].iter().any(|candidate| ext.eq_ignore_ascii_case(candidate))
    })
}

const COMMON: [&str;6] = ["Desktop","Downloads","Documents","Pictures","Music","Videos"];

fn excluded_dir(name:&str,at_root:bool)->bool{
    // Avoid skipping user folders such as D:\Projects\Windows on data drives.
    matches!(name,"AppData"|"node_modules"|"Cache"|"__pycache__"|".git"|"WindowsApps"|"target")
        || at_root && matches!(name,"$RECYCLE.BIN"|"System Volume Information"|"$Windows.~BT"|"Windows.old"|"ProgramData"|"Windows"|"Recovery"|"Config.Msi"|"MSOCache")
}

impl Index {
    fn push(&mut self, name: &str, parent: u32, app: bool) -> u32 {
        if self.names.len() + name.len() > u32::MAX as usize || self.rows.len() >= ROOT as usize {
            return ROOT;
        }
        self.names.push_str(name);
        let id = self.rows.len() as u32;
        self.rows.push(Entry { end: self.names.len() as u32, parent, app });
        id
    }

    fn name(&self, i: usize) -> &str {
        let start = if i == 0 { 0 } else { self.rows[i-1].end };
        &self.names[start as usize..self.rows[i].end as usize]
    }

    fn path(&self, mut id: u32) -> PathBuf {
        let mut parts = Vec::new();
        while id != ROOT {
            parts.push(self.name(id as usize));
            id = self.rows[id as usize].parent;
        }
        parts.into_iter().rev().collect()
    }

    fn scan(&mut self, dir: &Path, parent: u32, programs: bool, skip: &[PathBuf]) {
        let Ok(entries) = fs::read_dir(dir) else { return };
        for file in entries.flatten() {
            let Ok(kind) = file.file_type() else { continue };
            if kind.is_symlink() { continue }
            let Ok(name) = file.file_name().into_string() else { continue };
            if name.is_empty() { continue }
            if kind.is_dir() {
                if excluded_dir(&name,dir.parent().is_none()){continue;}
                let child=file.path();
                if skip.iter().any(|p|p==&child) {continue;}
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if file.metadata().map_or(true, |m| m.file_attributes() & 0x400 != 0) { continue }
                }
                let id = self.push(&name, parent, false);
                if id != ROOT { self.scan(&child, id, programs, skip); }
            } else {
                if matches!(name.as_str(),"pagefile.sys"|"swapfile.sys"|"hiberfil.sys"|"desktop.ini"|"Thumbs.db"){continue;}
                let app = is_app(&name);
                if app || !programs { self.push(&name, parent, app); }
            }
        }
    }
}


// Windows signals directory changes without keeping a queue of sensitive paths.
// Coalesce downloads and bulk copies before replacing the current snapshot.
#[cfg(windows)]
mod changes {
    use super::*;
    use std::os::windows::ffi::OsStrExt;
    #[link(name="kernel32")]
    extern "system" {
        fn FindFirstChangeNotificationW(path:*const u16, subtree:i32, filter:u32)->isize;
        fn FindNextChangeNotification(handle:isize)->i32;
        fn FindCloseChangeNotification(handle:isize)->i32;
        fn WaitForMultipleObjects(n:u32, handles:*const isize, all:i32, timeout:u32)->u32;
    }

    pub struct Watch(Vec<isize>);
    impl Watch {
        pub fn new(roots:&[(PathBuf,bool)])->Self {
            let mut handles=Vec::new();
            for (path,_) in roots {
                let wide:Vec<u16>=path.as_os_str().encode_wide().chain(Some(0)).collect();
                let handle=unsafe{FindFirstChangeNotificationW(wide.as_ptr(),1,3)};
                if handle != -1 { handles.push(handle); }
            }
            Self(handles)
        }

        pub fn wait(&mut self) {
            if self.0.is_empty() { thread::sleep(Duration::from_secs(1800)); return; }
            let first=std::time::Instant::now();
            let mut timeout=1_800_000;
            loop {
                let slot=unsafe{WaitForMultipleObjects(self.0.len() as u32,self.0.as_ptr(),0,timeout)};
                if slot==258 {return;}
                let Some(&handle)=self.0.get(slot as usize) else {thread::sleep(Duration::from_secs(60));return;};
                if unsafe{FindNextChangeNotification(handle)}==0 {return;}
                if first.elapsed()>=Duration::from_secs(8) {return;}
                timeout=700;
            }
        }
    }
    impl Drop for Watch {
        fn drop(&mut self) {
            for &handle in &self.0 { unsafe{FindCloseChangeNotification(handle);} }
        }
    }
}

#[cfg(windows)]
fn drives() -> Vec<PathBuf> {
    #[link(name="kernel32")]
    extern "system" {
        fn GetLogicalDrives()->u32;
        fn GetDriveTypeW(path:*const u16)->u32;
    }
    let mask=unsafe{GetLogicalDrives()};
    let mut paths=Vec::new();
    for n in 0..26 {
        if mask & (1<<n)==0 {continue;}
        let letter=(b'A'+n) as char;
        let root=[letter as u16,58,92,0];
        let kind=unsafe{GetDriveTypeW(root.as_ptr())};
        if matches!(kind,2|3|6){
            paths.push(PathBuf::from(format!("{letter}:\\")));
        }
    }
    paths
}
#[cfg(not(windows))]
fn drives()->Vec<PathBuf>{Vec::new()}

pub fn start() {
    START.call_once(|| {
        thread::spawn(|| {
            let mut roots=Vec::new();
            for key in ["ProgramData","APPDATA"] {
                if let Some(root)=env::var_os(key) {
                    roots.push((PathBuf::from(root).join(r"Microsoft\Windows\Start Menu\Programs"),true));
                }
            }
            if let Some(profile)=env::var_os("USERPROFILE") {
                let profile=PathBuf::from(profile);
                for folder in COMMON {
                    roots.push((profile.join(folder),false));
                }
            }
            let skip: Vec<_>=roots.iter().map(|(p,_)|p.clone()).collect();
            loop {
                #[cfg(windows)]
                let mut watcher=changes::Watch::new(&roots);
                let mut next = Index { names: String::new(), rows: Vec::new() };
                for (path,programs) in &roots {
                    let id = next.push(&path.to_string_lossy(), ROOT, false);
                    next.scan(path, id, *programs,&[]);
                }
                if !ready() {
                    let mut live = INDEX.write().unwrap_or_else(|e|e.into_inner());
                    live.names.clone_from(&next.names);
                    live.rows.clone_from(&next.rows);
                }
                let mut volumes=drives();
                if volumes.is_empty(){
                    if let Some(profile)=env::var_os("USERPROFILE"){volumes.push(PathBuf::from(profile));}
                }
                for path in volumes{
                    let id=next.push(&path.to_string_lossy(),ROOT,false);
                    next.scan(&path,id,false,&skip);
                }
                *INDEX.write().unwrap_or_else(|e|e.into_inner()) = next;
                READY.store(true, Ordering::Release);
                #[cfg(windows)]
                watcher.wait();
                #[cfg(not(windows))]
                thread::sleep(Duration::from_secs(1800));
            }
        });
    });
}

pub fn search(q:&str)->Vec<(String,String)>{filtered(q, |_|true)}
pub fn filtered(q:&str,accept:impl Fn(&str)->bool)->Vec<(String,String)> {
    let query = q.trim().to_lowercase();

    let words: Vec<_> = query.split_whitespace().collect();
    let index = INDEX.read().unwrap_or_else(|e|e.into_inner());
    let mut best = std::collections::BinaryHeap::new();
    let mut lower = String::new();
    for (i, row) in index.rows.iter().enumerate() {
        if row.parent == ROOT { continue }
        let name = index.name(i);
        lower.clear();
        if name.is_ascii() {
            lower.push_str(name);
            lower.make_ascii_lowercase();
        } else {
            lower.extend(name.chars().flat_map(char::to_lowercase));
        }
        if !words.iter().all(|word| lower.contains(*word)) { continue }
        if !accept(name){continue;}
        let stem = lower.strip_suffix(".lnk").unwrap_or(&lower);
        let rank = if stem == query { 0 } else if stem.starts_with(&query) { 1 } else { 2 };
        let hit = (rank, !row.app, name.len(), i);
        if best.len() < 256 || Some(&hit) < best.peek() {
            best.push(hit);
            if best.len() > 256 { best.pop(); }
        }
    }
    best.into_sorted_vec().into_iter().map(|(_,_,_,i)| {
        let name = index.name(i);
        let title = name.strip_suffix(".lnk").unwrap_or(name);
        (title.to_string(), index.path(i as u32).to_string_lossy().into_owned())
    }).collect()
}



#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_exclusions_preserve_nested_windows_folders(){
        assert!(excluded_dir("Windows",true));
        assert!(!excluded_dir("Windows",false));
        assert!(excluded_dir("AppData",false));
        assert!(!excluded_dir("Pictures",false));
    }

    #[test]
    fn classify_app_extensions() {
        assert!(is_app(r"C:\Programs\Editor.LNK"));
        assert!(is_app("browser.exe"));
        assert!(!is_app("browser.exe.pdf"));
        assert!(!is_app("exe"));
    }

    #[test]
    fn compact_paths_preserve_unicode_and_parent_links() {
        let mut index = Index { names:String::new(), rows:Vec::new() };
        let root=index.push("Documents",ROOT,false);
        let dir=index.push("日本語",root,false);
        let file=index.push("photo.png",dir,false);
        assert_eq!(index.path(file),Path::new("Documents").join("日本語").join("photo.png"));
    }
}
