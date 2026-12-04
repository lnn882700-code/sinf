// Take a look at the license at the top of the repository in the LICENSE file.

use crate::*;

#[test]
fn test_components_mac_m1() {
    if let Ok(mut components) = Components::new() {
        components.refresh(false);
        components.refresh(false);
    }
}
