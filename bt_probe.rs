#![allow(unused)]
mod win;mod media;mod bluetooth;
fn main(){let data=bluetooth::read();println!("devices={} failed={} active={}",data.devices.len(),data.failed,data.devices.iter().filter(|d|d.connected).count());for d in data.devices{println!("{:?} {:?} {}",d.kind,d.percent,d.connected)}}
