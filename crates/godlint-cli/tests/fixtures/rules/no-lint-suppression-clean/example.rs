#![deny(clippy::unwrap_used)]

#[derive(Debug)]
#[warn(missing_docs)]
#[cfg(test)]
#[cfg_attr(test, derive(Clone))]
struct Allowed;

// godlint-ignore-next-line maintainability/empty-function owner=tomer expires=2099-01-01 -- fixture
fn empty() {}

fn allow() -> u8 {
    1
}
