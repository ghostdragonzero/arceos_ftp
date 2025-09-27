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
    can_communication_example();
   // let send_time:u32 = 10;
    let recive_time:u32 = 10;
    loop {
        /* 
        for i in 0..send_time {
            println!("in send {}", i);
            send_test_frame(0x123, false).unwrap();
            sleep(time::Duration::from_secs(1));
        }
        */
        for i in 0..recive_time {
            receive_frames().unwrap();
            sleep(time::Duration::from_secs(1));
        }

        println!("in looptest");
        
    }
}
