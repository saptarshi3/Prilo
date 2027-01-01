$ErrorActionPreference='Stop'
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public class NavTest {
[DllImport("user32.dll")]public static extern bool ShowWindow(IntPtr h,int n);
[DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr a,IntPtr b,string c,string d);
[DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr h,int id);
[DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern bool SetWindowText(IntPtr h,string s);
[DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h,int m,int w,int l);
[DllImport("user32.dll")] public static extern int SendMessage(IntPtr h,int m,int w,int l);
}
"@
$cores=[Environment]::ProcessorCount
$samples=[Collections.Generic.List[object]]::new()
function sample($phase){
 $p.Refresh()
 $now=$clock.Elapsed.TotalMilliseconds
 $cpu=$p.TotalProcessorTime.TotalMilliseconds
 $dt=$now-$script:last
 if($dt -ge 60){
  $samples.Add([pscustomobject]@{run=$run;phase=$phase;ms=[math]::Round($now);ram=$p.WorkingSet64/1MB;private=$p.PrivateMemorySize64/1MB;cpu=100*($cpu-$script:prev)/$dt/$cores})
  $script:last=$now
  $script:prev=$cpu
 }
}
function watchPhase($phase,$ms){
 $until=$clock.ElapsedMilliseconds+$ms
 while($clock.ElapsedMilliseconds -lt $until){Start-Sleep -Milliseconds 100;sample $phase}
}
"Logical CPUs: $cores"
Set-Location $PSScriptRoot
foreach($run in 1..5){
 $report=Join-Path $env:TEMP "scan-$([guid]::NewGuid()).txt"
 $last=0
 $prev=0
 $clock=[Diagnostics.Stopwatch]::StartNew()
 $p=Start-Process ./dist/Prilo.exe -ArgumentList ('"'+$report+'" --scan-report') -PassThru
 try{
 while(!(Test-Path $report)){
  if($p.HasExited -or $clock.Elapsed.TotalMinutes -gt 6){throw 'scan failed'}
  Start-Sleep -Milliseconds 100
  sample Scan
 }
 $scan=Get-Content $report
 "Run $run $scan"
 $h=$p.MainWindowHandle
 $edit=[NavTest]::GetDlgItem($h,1)
 $list=[NavTest]::GetDlgItem($h,2)
 if(!$edit -or !$list){throw 'missing controls'}
 watchPhase Ready 2000
 foreach($q in 'a','display','pdf:','files: report','images: cat','apps:','web: weather','a'){

  $null=[NavTest]::SendMessage($edit,177,0,-1)
  foreach($c in $q.ToCharArray()){$null=[NavTest]::PostMessage($edit,258,[int]$c,1)}
  watchPhase Search 550
 }
 $count=[NavTest]::SendMessage($list,395,0,0)
 if($count -lt 20){throw "results $count"}
 foreach($key in (@(40)*10 + @(34,33,38))){
  $null=[NavTest]::PostMessage($edit,256,$key,1)
  watchPhase Search 100
 }
 $selection=[NavTest]::SendMessage($list,392,0,0)
 if($selection -ne 9){throw "wrong selection $selection"}
 $null=[NavTest]::ShowWindow($h,0)
 watchPhase Hidden 6000
 $p.Refresh()
 "$run,$scan,$count,$($p.PeakWorkingSet64/1MB),$($p.TotalProcessorTime.TotalSeconds)" | Add-Content runs.csv
 $samples | Export-Csv measurements.csv -NoTypeInformation
 }finally{if(Test-Path $report){Remove-Item -LiteralPath $report};if(!$p.HasExited){$p.Kill();$p.WaitForExit()}}
}

