use std::io::{self, Write};
use std::process::{self, Command};
use libc::{uid_t, geteuid, setreuid};
use std::os::raw::c_int;

/// Attempt to set real and effective UID to the current effective UID.
/// This wraps the unsafe libc call and returns an io::Error on failure.
fn set_reuid_to_euid() -> io::Result<()> {
    unsafe {
        let euid: uid_t = geteuid();
        let ret: c_int = setreuid(euid, euid);
        if ret != 0 {
            return Err(io::Error::last_os_error());
        }
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    // same initial value as the C program
    let mut val: u32 = 0x4141_4141;

    println!("Correct val's value from 0x41414141 -> 0xdeadbeef!");
    print!("Here is your chance: ");
    io::stdout().flush().expect("failed to flush stdout");

    // Read the entire line from stdin
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    // let input = input.trim_end_matches(&['\n', '\r'][..]); // &str view, no allocation

    // Use the input as-is (no length check / truncation)
    println!("buf: {}", input);
    println!("val: 0x{:08x}", val);

    if val == 0xdeadbeef {
        set_reuid_to_euid()?;                 // propagate error if it fails
        let status = Command::new("/bin/sh").status()?; // propagate spawn errors
        eprintln!("shell exited with: {}", status);
    } else {
        println!("WAY OFF!!!!");
        std::process::exit(1);
    }
    Ok(())
}