const STDOUT: u8 = 1;


pub fn print_str(s: &str) {
    unsafe {
        let _ = syscalls::syscall!(syscalls::Sysno::write, STDOUT, s.as_ptr(), s.len());
    }
}

pub fn normalize_negative(number: i32) -> i32 {
    if number < 0 { 0 } else { number }
}
