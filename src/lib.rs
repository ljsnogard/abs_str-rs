#![no_std]

pub mod string_view;
pub mod str_repr;

#[cfg(feature = "use_alloc")]
pub mod string_view_alloc;

#[cfg(test)]
extern crate std;
