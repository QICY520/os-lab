#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{get_time, yield_};

#[no_mangle]
fn main() -> i32 {
    println!("Hello from exp6 new app!");
    println!("Student ID: 23301002");
    let start = get_time();
    for i in 1..=5 {
        println!("Count: {}", i);
        yield_();
    }
    let elapsed = get_time() - start;
    println!("Elapsed: {} ms", elapsed);
    println!("Test 04hello OK!");
    0
}
