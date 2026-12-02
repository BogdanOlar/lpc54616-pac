#![no_std]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![doc = include_str!("../README.md")]

pub mod common;

#[path = "./lpc54616/mod.rs"]
mod inner;
pub use inner::*;
