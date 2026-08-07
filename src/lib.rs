#![no_std]

pub mod string_view;

#[cfg(feature = "use_alloc")]
pub mod string_view_alloc;

#[cfg(test)]
extern crate std;
