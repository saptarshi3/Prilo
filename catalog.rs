use std::path::PathBuf;

fn fold(input: &str) -> String {
    input.to_lowercase().chars().filter(|c| *c!='\u{307}').map(|c| match c {
        'ı'=>'i','ş'=>'s','ö'=>'o','ü'=>'u','ğ'=>'g','ç'=>'c',_=>c
    }).collect()
}

fn near(a:&str,b:&str)->bool {
    if a.len()<5 || !a.is_ascii() || !b.is_ascii() || a.len().abs_diff(b.len())>1 {return false;}
    let (short,long)=if a.len()>b.len(){(b,a)}else{(a,b)};
    let offset=short.bytes().zip(long.bytes()).take_while(|(x,y)|x==y).count();
    if offset==short.len(){return true;}
    short[offset+usize::from(short.len()==long.len())..]==long[offset+1..]
}

pub fn lookup(input:&str)->Vec<(String,String)> {
    let q=fold(input);
    let mut results=vec![];
    let root=PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default());
    for line in include_str!("catalog.tsv").lines(){
        let mut fields=line.split('\t');
        let tr=fields.next().unwrap();
        let en=fields.next().unwrap();
        let target=fields.next().unwrap();
        let keywords=fields.next().unwrap_or("");
        let names=fold(&format!("{en} {tr} {keywords} {target}"));
        let rank=if fold(en)==q || fold(tr)==q {0}
            else if fold(en).starts_with(&q) || fold(tr).starts_with(&q){1}
            else if names.contains(&q){2}
            else if q.split_whitespace().all(|part|names.split_whitespace().any(|word|word==part || near(part,word))){3}
            else {continue};
        let dest=if target.contains(':'){target.to_string()}else{
            let path=root.join("System32").join(target);
            let path=if path.is_file(){path}else{root.join(target)};
            if !path.is_file(){continue;}
            path.display().to_string()
        };
        let label=if fold(tr).starts_with(&q){tr}else{en};
        results.push((rank,label.len(),label.to_string(),dest));
    }
    results.sort();
    results.into_iter().take(5).map(|(_,_,title,path)|(title,path)).collect()
}

#[test]
fn aliases(){
    assert_eq!(fold("Aygıt Yöneticisi"),"aygit yoneticisi");
    assert!(near("devise","device") && near("manger","manager"));
    assert!(!near("paint","pointed"));
}
