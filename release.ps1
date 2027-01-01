$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
cargo build --release --locked
if($LASTEXITCODE){throw 'Build failed'}
New-Item dist -Type Directory -Force | Out-Null
Copy-Item target/release/prism.exe dist/Prism.exe -Force
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class PrismIcon {
[DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]public static extern IntPtr BeginUpdateResource(string file,bool clear);
[DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]public static extern bool UpdateResource(IntPtr h,IntPtr kind,IntPtr id,ushort lang,byte[] bytes,int len);
[DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]public static extern bool EndUpdateResource(IntPtr h,bool discard);
}
"@
$bytes=[IO.File]::ReadAllBytes("$pwd/assets/Prism.ico")
$count=[BitConverter]::ToUInt16($bytes,4)
$group=[Collections.Generic.List[byte]]::new()
$group.AddRange([byte[]]$bytes[0..5])
$h=[PrismIcon]::BeginUpdateResource("$pwd/dist/Prism.exe",$false)
if(!$h){throw 'Resource edit failed'}
$discard=$true
try {
 for($i=0;$i -lt $count;$i++){
  $offset=6+16*$i
  $size=[BitConverter]::ToInt32($bytes,$offset+8)
  $start=[BitConverter]::ToInt32($bytes,$offset+12)
  $group.AddRange([byte[]]$bytes[$offset..($offset+11)])
  $group.AddRange([BitConverter]::GetBytes([uint16]($i+1)))
  if(![PrismIcon]::UpdateResource($h,3,($i+1),0,$bytes[$start..($start+$size-1)],$size)){throw 'Icon write failed'}
 }
 if(![PrismIcon]::UpdateResource($h,14,1,0,$group.ToArray(),$group.Count)){throw 'Group write failed'}
 $license=[IO.File]::ReadAllBytes("$pwd/LICENSE")
 if(![PrismIcon]::UpdateResource($h,10,1,0,$license,$license.Length)){throw "License write failed"}
 $discard=$false
}finally{if(![PrismIcon]::EndUpdateResource($h,$discard)){throw 'Resource commit failed'}}
Copy-Item LICENSE dist/LICENSE -Force
Compress-Archive dist/Prism.exe,dist/LICENSE -DestinationPath dist/Prism-Windows-x64.zip -Force
(Get-FileHash dist/Prism.exe).Hash+'  Prism.exe' | Set-Content dist/SHA256SUMS.txt -Encoding ascii

