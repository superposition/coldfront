pub mod atoms;
pub mod components;
pub mod glossary;
pub mod molecules;
pub mod organisms;
pub mod tokens;

use topcoat::asset::{Asset, asset};

pub const AUTH_SCRIPT: Asset = asset!("./auth.js");
pub const COMPONENT_STYLES: Asset = topcoat::tailwind::stylesheet!();
pub const STYLES: Asset = asset!("./coldfront.css");
pub const WALLET_SCRIPT: Asset = asset!("./wallet.js");
