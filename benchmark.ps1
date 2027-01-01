Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public class NavTest {
[DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr a,IntPtr b,string c,string d);
[DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr h,int id);
[DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern bool SetWindowText(IntPtr h,string s);
[DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h,int m,int w,int l);
[DllImport("user32.dll")] public static extern int SendMessage(IntPtr h,int m,int w,int l);
}
"@
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
foreach($run in 1..5){
 $report=Join-Path $env:TEMP "scan-$([guid]::NewGuid()).txt"
 $p=Start-Process ./dist/Prism.exe -ArgumentList ('"'+$report+'" --scan-report') -PassThru
 try {
  $deadline=(Get-Date).AddMinutes(6)
  do{
   Start-Sleep -Milliseconds 100
   $p.Refresh()
   $h=$p.MainWindowHandle
   if($p.HasExited -or (Get-Date) -gt $deadline){throw 'Startup failed'}
  }until($h)
  $edit=[NavTest]::GetDlgItem($h,1)
  $list=[NavTest]::GetDlgItem($h,2)
  while(!(Test-Path $report)){
   if($p.HasExited -or (Get-Date) -gt $deadline){throw 'Scan failed'}
   Start-Sleep -Milliseconds 100
  }
  Start-Sleep -Milliseconds 600
  $p.Refresh()
  $ram=$p.WorkingSet64/1MB
  $times=foreach($q in 'a','display','pdf: report','web: weather','apps: chatgpt','10 km to mi','files: budget','a'){
   $null=[NavTest]::SendMessage($edit,177,0,-1)
   $sw=[diagnostics.stopwatch]::StartNew()
   foreach($c in $q.ToCharArray()){$null=[NavTest]::PostMessage($edit,258,[int]$c,1)}
   $prior=[NavTest]::SendMessage($list,395,0,0)
   do{
    Start-Sleep -Milliseconds 5
    $n=[NavTest]::SendMessage($list,395,0,0)
   }while($n -eq $prior -and $sw.ElapsedMilliseconds -lt 1000)
   if($n -ne $prior){$sw.ElapsedMilliseconds}
  }
  "$run $(Get-Content $report) MiB $ram peak $($p.PeakWorkingSet64/1MB) ms $times"
 }finally{if(!$p.HasExited){$p.Kill();$p.WaitForExit()};if(Test-Path $report){Remove-Item -LiteralPath $report}}
}
