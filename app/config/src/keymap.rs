use serde::{Deserialize, Serialize};
use zurich_helix::HelixKeymaps;
use zurich_modeless::ModelessKeymap;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Keymaps {
    pub standard: ModelessKeymap,
    pub helix: HelixKeymaps,
}
