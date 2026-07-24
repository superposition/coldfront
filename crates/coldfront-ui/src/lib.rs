pub mod atoms;
pub mod glossary;
pub mod molecules;
pub mod organisms;
pub mod tokens;

use topcoat::asset::{Asset, asset};

pub const AUTH_SCRIPT: Asset = asset!("./auth.js");
pub const STYLES: Asset = asset!("./coldfront.css");
