#![no_std]

pub mod string_view;
pub mod string_search;

#[cfg(feature = "std")]
mod string_view_std_;
