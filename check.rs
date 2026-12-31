#![allow(dead_code,unused_imports)]
mod win; mod paint; mod media; mod data; mod drop;
fn main(){unsafe{win::OleInitialize(0); let mut p=paint::Paint::new(1.);p.start(0.,0.);p.fill(0.,0.,430.,200.,20.,0xff101318);p.text("Drift   ⟶   Focus",35.,45.,280.,23,1,0xffffffff,0);p.icon(0xe768,375.,45.,24,0xff73e2fa);p.cover(40.,82.,70.,0xff75ccff);p.save("work/test.bmp",430,200);}
let (_tx,rx)=media::worker();println!("{:?}",rx.recv_timeout(std::time::Duration::from_secs(4)).map(|(m,_)|(m.connected,m.playing,m.cover.len())));}
