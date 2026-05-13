use std::{io, mem};

use super::{cvt, Termios};
use super::libc::c_int;

pub fn get_terminal_attr() -> io::Result<Termios> {
    extern "C" {
        pub fn tcgetattr(fd: c_int, termptr: *mut Termios) -> c_int;
    }
    println!("Termion (att.rs): Time to tcgetattr");
    unsafe {
        let mut termios = mem::zeroed();
        cvt(tcgetattr(1, &mut termios))?;
        println!("Termion (att.rs): Made it through tcgetattr");
        Ok(termios)
    }
}

pub fn set_terminal_attr(termios: &Termios) -> io::Result<()> {
    extern "C" {
        pub fn tcsetattr(fd: c_int, opt: c_int, termptr: *const Termios) -> c_int;
    }
    println!("Termion (att.rs): Time to tcsetattr");
    cvt(unsafe { tcsetattr(1, 0, termios) }).and(Ok(()))
}

pub fn raw_terminal_attr(termios: &mut Termios) {
    extern "C" {
        pub fn cfmakeraw(termptr: *mut Termios);
    }
    println!("Termion (att.rs): Time to cfmakeraw");
    unsafe { cfmakeraw(termios) }
}
