use super::{H,Rect,GetSystemMetrics,SetWindowPos};
use std::time::{Duration,Instant};
#[repr(C)]
#[derive(Default,Copy,Clone,PartialEq)]
struct Point { x:i32,y:i32 }
#[repr(C)]
struct MonitorInfo {size:u32,screen:Rect,work:Rect,flags:u32,device:[u16;32]}
#[link(name="user32")]
extern "system"{
    fn GetCursorPos(point:*mut Point)->i32;
    fn MonitorFromPoint(point:Point,flags:u32)->H;
    fn GetMonitorInfoW(m:H,info:*mut MonitorInfo)->i32;
    fn GetDisplayConfigBufferSizes(flags:u32,paths:*mut u32,modes:*mut u32)->i32;
    fn QueryDisplayConfig(flags:u32,paths:*mut u32,paths_buf:*mut [u32;18],modes:*mut u32,modes_buf:*mut [u64;8],topology:*mut u32)->i32;
    fn DisplayConfigGetDeviceInfo(info:*mut SourceName)->i32;
}
#[repr(C)]
struct SourceName {kind:u32,size:u32,adapter:[u32;2],id:u32,name:[u16;32]}

// Resolve the internal panel from active display paths, even if the external
// monitor is primary. A disconnected laptop panel has no active path.
unsafe fn laptop()->Option<H>{
    let (mut n,mut count)=(0,0);
    if GetDisplayConfigBufferSizes(2,&mut n,&mut count)!=0{return None;}
    let mut paths=vec![[0u32;18];n as usize];
    let mut modes=vec![[0u64;8];count as usize];
    if QueryDisplayConfig(2,&mut n,paths.as_mut_ptr(),&mut count,modes.as_mut_ptr(),std::ptr::null_mut())!=0{return None;}
    for path in paths.iter().take(n as usize){
        if !matches!(path[8],6|11|13|0x80000000){continue;}
        let mut source=SourceName{kind:1,size:std::mem::size_of::<SourceName>() as u32,adapter:[path[0],path[1]],id:path[2],name:[0;32]};
        if DisplayConfigGetDeviceInfo(&mut source)!=0{continue;}
        let idx=path[3] as usize;
        if idx>=modes.len(){continue;}
        let origin=Point{x:modes[idx][3] as i32,y:(modes[idx][3]>>32) as i32};
        let monitor=MonitorFromPoint(origin,0);
        if monitor!=0 && info(monitor).is_some_and(|i|i.device==source.name){return Some(monitor);}
    }
    None
}
unsafe fn info(m:H)->Option<MonitorInfo>{
    let mut data:MonitorInfo=std::mem::zeroed();
    data.size=std::mem::size_of::<MonitorInfo>() as u32;
    (GetMonitorInfoW(m,&mut data)!=0).then_some(data)
}
pub struct Pointer{last:Point,moved:Instant}
impl Pointer{
    pub unsafe fn new()->Self{
        let mut last=Point::default();
        GetCursorPos(&mut last);
        Self{last,moved:Instant::now()}
    }
    pub unsafe fn poll(&mut self){
        let mut point=Point::default();
        if GetCursorPos(&mut point)!=0 && point!=self.last{
            self.last=point;
            self.moved=Instant::now();
        }
    }
    pub unsafe fn place(&mut self,h:H,height:i32)->i32{
        self.poll();
        let primary=MonitorFromPoint(Point::default(),1);
        let monitor=if GetSystemMetrics(80)<=1{primary}
            else if self.moved.elapsed()>=Duration::from_secs(180){laptop().unwrap_or(primary)}
            else{MonitorFromPoint(self.last,2)};
        let work=info(monitor).map(|i|i.work).unwrap_or(Rect{left:0,top:0,right:GetSystemMetrics(0),bottom:GetSystemMetrics(1)});
        let (x,y,width)=layout(work,height);
        SetWindowPos(h,0,x,y,width,height,0x14);
        width
    }
}
fn layout(r:Rect,height:i32)->(i32,i32,i32){
    let w=r.right-r.left;
    let h=r.bottom-r.top;
    let width=720.min((w-24).max(1));
    let y=(h/5).min((h-height.max(601)-10).max(0));
    (r.left+(w-width)/2,r.top+y,width)
}
#[test]
fn placement(){
    for (left,right) in [(-1920,0),(0,1920),(1920,4480),(48,1920),(0,630)]{
        let (x,y,width)=layout(Rect{left,right,top:-120,bottom:840},70);
        assert_eq!(x*2+width,left+right);
        assert!(x>=left && x+width<=right && y>=-120 && y+601<=840);
    }
}
