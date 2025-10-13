#![cfg_attr(feature = "axstd", no_std)]
#![cfg_attr(feature = "axstd", no_main)]

#[cfg(feature = "axstd")]
use axstd::println;
#[cfg(feature = "axstd")]
use axstd::thread::sleep;
#[cfg(feature = "axstd")]
use axstd::time;

use axhal::misc::*;
#[cfg_attr(feature = "axstd", unsafe(no_mangle))]
fn main() {
    println!("Hello, world!");
    //spi_init(16, true);
    init_can();
    sleep(time::Duration::from_secs(2));
    
    let send_time:u32 = 2;
    let recive_time:u32 = 2;
    loop {
    
        for i in 0..recive_time {
            println!("in recive can0{}", i);
            receive_frames().unwrap();
            sleep(time::Duration::from_secs(1));
        }
        for i in 0..send_time {
            println!("in send can0{}", i);
            send_test_frame(0x23, false).unwrap();
            sleep(time::Duration::from_secs(1));
        }

        println!("in looptest");
        
    }
}
