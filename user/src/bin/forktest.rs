#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{exit, fork, getpid, wait};

const MAX_CHILD: usize = 30;

#[no_mangle]
pub fn main() -> i32 {
    for i in 0..MAX_CHILD {
        let pid = fork();
        if pid == 0 {
            println!("I am child {}", getpid());
            exit(-2 * i as i32);
        } else {
            assert_eq!(pid, pid);
        }
        if pid > 0 {
            let mut exit_code: i32 = 0;
            let exit_pid = wait(&mut exit_code);
            assert_eq!(exit_pid, pid);
            assert_eq!(exit_code, -2 * i as i32);
        }
    }
    println!("forktest passed!");
    0
}
