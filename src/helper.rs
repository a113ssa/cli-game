use core::arch::asm;

pub const STDIN: i32 = 0;
pub const STDOUT: i32 = 1;

pub fn normalize_negative(number: i32) -> i32 {
    if number < 0 { 0 } else { number }
}

pub fn syscall_read(fd: i32, buf: &mut [u8]) -> isize {
    let ret: isize;

    /* Calling Convention for Linux on x86_64
    Register Purpose
    rax	     syscall_number (0 - read, 1 - write)
    rdi	     destination (in read syscall it's file descriptor)
    rsi	     pointer to buffer
    rdx	     size of buffer
    rax      (after)	Return Value (Success count or Error code)
    detailed info here https://www.chromium.org/chromium-os/developer-library/reference/linux-constants/syscalls/
    */
    unsafe {
        asm!(
            "syscall",
            in("rax") 0, // sys_read number
            in("rdi") fd,
            in("rsi") buf.as_mut_ptr(),
            in("rdx") buf.len(),
            lateout("rax") ret,
        );
    }

    ret
}

pub fn syscall_write(fd: i32, buf: &[u8]) {
    unsafe {
        asm!(
            "syscall",
            in("rax") 1, // write
            in("rdi") fd,
            in("rsi") buf.as_ptr(),
            in("rdx") buf.len(),
            lateout("rcx") _,
            lateout("r11") _,
            lateout("rax") _,
        );
    }
}
