#![cfg(target_os = "android")]

mod android;
mod fast;

pub use android::platform::*;
