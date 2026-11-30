#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
fn unused() {}

#[expect(clippy::needless_return)]
fn returns() -> u8 {
    return 1;
}

#[cfg_attr(test, allow(unused_variables))]
fn conditional() {}
