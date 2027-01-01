use std::{sync::OnceLock,process::Command,os::windows::process::CommandExt};
static APPS:OnceLock<Vec<crate::Row>>=OnceLock::new();

pub fn start(){
    std::thread::spawn(||{
        let Some(root)=std::env::var_os("SystemRoot") else{return};
        let shell=std::path::PathBuf::from(root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
        let output=Command::new(shell).creation_flags(0x08000000)
            .args(["-NoProfile","-NonInteractive","-Command",r#"[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false); Get-StartApps | ForEach-Object { if($_.AppID.Contains('!')){ $_.Name + [char]9 + $_.AppID } }"#]).output();
        if let Ok(result)=output{
            if result.status.success(){
                let _=APPS.set(parse(&String::from_utf8_lossy(&result.stdout)));
            }
        }
    });
}
fn parse(text:&str)->Vec<crate::Row>{
    text.lines().filter_map(|line|{
        let (title,id)=line.split_once('\t')?;
        if title.is_empty() || !id.contains('!') || id.contains(['/', '\\', ':','\t']){return None;}
        Some((title.into(),format!(r"shell:AppsFolder\{id}")))
    }).collect()
}
pub fn lookup(q:&str)->Vec<crate::Row>{
    let q=q.trim().to_lowercase();
    APPS.get().into_iter().flatten().filter(|(title,_)|{
        let name=title.to_lowercase();
        q.split_whitespace().all(|word|name.contains(word))
    }).cloned().collect()
}
#[test]
fn packaged_app(){
    let rows=parse("ChatGPT\tOpenAI.Codex_2p2nqsd0c76g0!App\r\nBad\tC:\\file.exe");
    assert_eq!(rows,vec![("ChatGPT".into(),r"shell:AppsFolder\OpenAI.Codex_2p2nqsd0c76g0!App".into())]);
}
