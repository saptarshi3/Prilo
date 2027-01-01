#![windows_subsystem = "windows"]
mod packaged;
mod history;
mod settings;

mod preferences;
mod catalog;
mod converter;
mod extras;
mod index;
mod ui;

type Row=(String,String);

fn search(query:&str)->Vec<Row>{
    let q=query.trim();
    if q.is_empty(){return vec![];}
    if q.eq_ignore_ascii_case("prilo settings") || q.starts_with('>'){
        return preferences::options(q.strip_prefix('>').unwrap_or("").trim().to_lowercase().as_str());
    }
    if let Some(answer)=converter::convert(q){return vec![(answer,String::new())];}
    let (filter,term)=q.split_once(':').unwrap_or(("",q));
    let kind=filter.to_ascii_lowercase();
    if matches!(kind.as_str(),"pdf"|"image"|"images"|"app"|"apps"|"file"|"files"|"web"){
        if kind=="web"{return extras::search(term).into_iter().filter(|(_,p)|p.starts_with("http")).collect();}
        if matches!(kind.as_str(),"app"|"apps"){
            let mut apps=packaged::lookup(term);
            apps.extend(index::filtered(term,index::is_app));
            history::rank(term,&mut apps);
            return apps;
        }
        return index::filtered(term,|path|{
            let ext=path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
            match kind.as_str(){
                "pdf"=>ext=="pdf",
                "image"|"images"=>matches!(ext.as_str(),"png"|"jpg"|"jpeg"|"gif"|"bmp"|"webp"|"heic"|"svg"|"avif"|"tiff"|"tif"),

                _=>!index::is_app(path)
            }
        });
    }
    let extra=extras::search(q);
    if extra.first().is_some_and(|(_,p)|p.is_empty() || p.starts_with("http") && extra.len()==1 && q.contains("://")) || std::path::Path::new(q.trim_matches('"')).is_absolute(){return extra;}
    let (mut apps,files):(Vec<_>,Vec<_>)=index::search(q).into_iter().partition(|(_,path)|index::is_app(path));
    let mut results=catalog::lookup(q);
    apps.extend(packaged::lookup(q));
    history::rank(q,&mut apps);
    apps.truncate(12);
    results.extend(apps);
    results.extend(extra);
    results.extend(files);
    let mut seen=std::collections::HashSet::new();
    results.retain(|(_,path)|seen.insert(path.to_lowercase()));
    results
}

fn main(){
    if let Some(report)=std::env::args_os().nth(1).filter(|_|std::env::args_os().nth(2).as_deref()==Some(std::ffi::OsStr::new("--scan-report"))){
        std::thread::spawn(move || {
            let start=std::time::Instant::now();
            while !index::ready(){std::thread::sleep(std::time::Duration::from_millis(100));}
            let _=std::fs::OpenOptions::new().write(true).create_new(true).open(report).and_then(|mut file|{
                use std::io::Write;
                writeln!(file,"{} entries in {} ms",index::count(),start.elapsed().as_millis())
            });
        });
    }
    // Preserve preferences from a previous installation without overwriting Prilo data.
    if let Some(base)=std::env::var_os("LOCALAPPDATA"){
        let base=std::path::PathBuf::from(base);
        let dest=base.join("Prilo");
        if !dest.exists() && base.join("Prism").is_dir() && std::fs::create_dir(&dest).is_ok(){
            for name in ["preferences.txt","launches.tsv"]{
                let _=std::fs::copy(base.join("Prism").join(name),dest.join(name));
            }
        }
    }
    preferences::load();
    packaged::start();
    index::start();
    ui::run(search);
}
