// A sample for the module items of the Rust grammar library: they are listed in `paths.expected`.

mod plain;
pub mod other;

mod inline {
    use super::plain::Thing;
    mod deeper;
    fn f() -> crate::a::T {
        self::g();
        helper!(crate::skipped::x);
        child::h()
    }
}

use crate::{a::{b, c as d}, e::*, f::{self}};
use std::fmt;

fn code() {
    let _ = crate::m::value();
}
