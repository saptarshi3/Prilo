use std::collections::HashMap;
use std::sync::{Mutex,LazyLock};
use std::path::PathBuf;

fn location()->Option<PathBuf>{
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Prism").join("launches.tsv"))
}
static HISTORY:LazyLock<Mutex<HashMap<u64,u32>>>=LazyLock::new(||{
    let mut map=HashMap::new();
    if let Some(text)=location().and_then(|p|std::fs::read_to_string(p).ok()){
        for line in text.lines().take(512){
            if let Some((key,count))=line.split_once('\t'){
                if let (Ok(id),Ok(n))=(key.parse(),count.parse()){map.insert(id,n);}
            }
        }
    }
    Mutex::new(map)
});

fn id(path:&str)->u64{
    use std::hash::{Hash,Hasher,DefaultHasher};
    let mut hasher=DefaultHasher::new();
    path.hash(&mut hasher);
    hasher.finish()
}
pub fn record(path:&str){
    if !crate::index::is_app(path) || path.contains("://"){return;}
    let Some(file)=location() else{return};
    let mut map=HISTORY.lock().unwrap_or_else(|e|e.into_inner());
    if map.len()>=512 && !map.contains_key(&id(path)){
        if let Some(key)=map.iter().min_by_key(|(_,n)|**n).map(|(&key,_)|key){map.remove(&key);}
    }
    let n=map.entry(id(path)).or_default();
    *n=n.saturating_add(1);
    let content=map.iter().map(|(key,n)|format!("{key}\t{n}\n")).collect::<String>();
    if std::fs::create_dir_all(file.parent().unwrap()).is_ok(){
        let tmp=file.with_extension("tmp");
        if std::fs::write(&tmp,content).is_ok(){let _=std::fs::rename(tmp,file);}
    }
}
pub fn rank(q:&str,apps:&mut [crate::Row]){
    let map=HISTORY.lock().unwrap_or_else(|e|e.into_inner());
    let query=q.to_lowercase();
    apps.sort_by_cached_key(|(name,path)|{
        let title=name.to_lowercase();
        (title!=query,!title.starts_with(&query),std::cmp::Reverse(map.get(&id(path)).copied().unwrap_or_default()))
    });
}
