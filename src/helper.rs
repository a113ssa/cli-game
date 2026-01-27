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
            lateout("rcx") _,
            lateout("r11") _,
        );
    }

    ret
}

fn syscall_write(fd: i32, buf: &[u8]) {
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

pub fn print(s: &str) {
    syscall_write(STDOUT, s.as_bytes());
}

pub fn print_int(mut n: i32) {
    if n == 0 {
        print("0");
        return;
    }

    if n < 0 {
        print("-");
        // make number positive for later transformation
        n = -n;
    }

    // amount of chars for i32 number
    const INT_CHAR_AMOUNT: u8 = 11;
    // add 1 padding to char amount for safety
    let mut buf = [0u8; INT_CHAR_AMOUNT as usize + 1];
    let mut index = INT_CHAR_AMOUNT as usize;

    while n > 0 {
        // take last digit place
        buf[index] = (n % 10) as u8 + b'0';
        n /= 10;
        index -= 1;
    }

    syscall_write(STDOUT, &buf[index+1..]);
}
