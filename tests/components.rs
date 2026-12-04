// Take a look at the license at the top of the repository in the LICENSE file.

#![cfg(feature = "component")]

use sinf::Error;
use std::env::var;

#[test]
fn test_components() {
    let mut c = match sinf::component::Components::new() {
        Ok(c) => c,
        Err(error) => {
            if !matches!(error, Error::Unsupported) {
                panic!("Failed to initialize `Components`");
            }
            return;
        }
    };
    assert!(c.is_empty());

    // Components cannot be retrieved in CI.
    if cfg!(windows) || var("CI").is_ok() {
        return;
    }

    c.refresh(false);
    assert!(!c.is_empty());
}
