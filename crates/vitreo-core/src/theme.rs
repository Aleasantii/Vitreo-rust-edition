use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ThemeKind { LiquidGlass, Frost, Midnight }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThemeSettings { pub kind: ThemeKind, pub reduce_motion: bool, pub blur_enabled: bool }
impl Default for ThemeSettings {
    fn default() -> Self { Self { kind: ThemeKind::LiquidGlass, reduce_motion: true, blur_enabled: false } }
}
