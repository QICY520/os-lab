//! Linux/RISC-V user-mode: SYSCALL_WRITE, minimal stdout, print!/println! (qemu-riscv64).

use core::arch::asm;
use core::fmt::{self, Write};

pub const SYSCALL_EXIT: usize = 93;
pub const SYSCALL_WRITE: usize = 64;

pub fn syscall(id: usize, args: [usize; 3]) -> isize {
    let mut ret: isize;
    unsafe {
        asm!(
            "ecall",
            in("x10") args[0],
            in("x11") args[1],
            in("x12") args[2],
            in("x17") id,
            lateout("x10") ret,
        );
    }
    ret
}

pub fn sys_exit(xstate: i32) -> ! {
    let _ = syscall(SYSCALL_EXIT, [xstate as usize, 0, 0]);
    loop {}
}

pub fn sys_write(fd: usize, buffer: &[u8]) -> isize {
    syscall(SYSCALL_WRITE, [fd, buffer.as_ptr() as usize, buffer.len()])
}

struct Stdout;

impl Write for Stdout {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        sys_write(1, s.as_bytes());
        Ok(())
    }
}

pub fn print(args: fmt::Arguments) {
    Stdout.write_fmt(args).unwrap();
}

/// 与讲义一致；在 `main.rs` 里调用时必须用 `$crate::...`，否则展开后找不到 `print`。
#[macro_export]
macro_rules! print {
    ($fmt:literal $(, $($arg: tt)+)?) => {
        $crate::console::print(format_args!($fmt $(, $($arg)+)?));
    };
}

#[macro_export]
macro_rules! println {
    ($fmt:literal $(, $($arg: tt)+)?) => {
        $crate::console::print(format_args!(concat!($fmt, "\n") $(, $($arg)+)?));
    };
}
