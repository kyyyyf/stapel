//! The only place where the binary writes to standard output and standard error.
//!
//! A closed pipe makes a write fail with `BrokenPipe`. The macros drop that error, so a command
//! that prints between two writes still finishes its work and keeps its exit code. Any other write
//! error panics with the text `println!` uses. No output handle leaves this module.

use std::io::Write;

fn finish(result: std::io::Result<()>, name: &str) {
    match result {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => {}
        Err(e) => panic!("failed printing to {name}: {e}"),
    }
}

thread_local! {
    static CAPTURE: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Runs `f` with the standard output of this thread kept in a string instead of written; returns the
/// result of `f` and the text.
pub fn capture<T>(f: impl FnOnce() -> T) -> (T, String) {
    CAPTURE.with(|c| *c.borrow_mut() = Some(String::new()));
    let value = f();
    let text = CAPTURE.with(|c| c.borrow_mut().take()).unwrap_or_default();
    (value, text)
}

#[doc(hidden)]
pub fn stdout(args: std::fmt::Arguments<'_>, newline: bool) {
    let kept = CAPTURE.with(|c| {
        c.borrow_mut().as_mut().map(|text| {
            use std::fmt::Write as _;
            let _ = text.write_fmt(args);
            if newline {
                text.push('\n');
            }
        })
    });
    if kept.is_some() {
        return;
    }
    let mut out = std::io::stdout().lock();
    let result = out.write_fmt(args);
    let result = match (result, newline) {
        (Ok(()), true) => out.write_all(b"\n"),
        (result, _) => result,
    };
    finish(result, "stdout");
}

#[doc(hidden)]
pub fn stderr(args: std::fmt::Arguments<'_>) {
    let mut err = std::io::stderr().lock();
    let result = err.write_fmt(args).and_then(|()| err.write_all(b"\n"));
    finish(result, "stderr");
}

/// An owned duplicate of the standard error descriptor, for a child process.
pub fn stderr_duplicate() -> std::io::Result<std::os::fd::OwnedFd> {
    use std::os::fd::AsFd;
    std::io::stderr().as_fd().try_clone_to_owned()
}

/// Flushes standard output: a closed pipe is not an error, any other error is returned.
pub fn flush() -> std::io::Result<()> {
    match std::io::stdout().flush() {
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
        other => other,
    }
}

/// A line to standard output.
macro_rules! say {
    () => {
        $crate::out::stdout(format_args!(""), true)
    };
    ($($arg:tt)*) => {
        $crate::out::stdout(format_args!($($arg)*), true)
    };
}

/// Text to standard output, without a newline.
macro_rules! say_raw {
    ($($arg:tt)*) => {
        $crate::out::stdout(format_args!($($arg)*), false)
    };
}

/// A line to standard error.
macro_rules! warn {
    () => {
        $crate::out::stderr(format_args!(""))
    };
    ($($arg:tt)*) => {
        $crate::out::stderr(format_args!($($arg)*))
    };
}
