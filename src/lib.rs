// 默认构建走 stable（`core::alloc::Allocator` 已稳定）；只有 `nightly` feature
// 才使用 `allocator_ext` 的 `AllocatorClone` / `AllocatorNightly`。
#![cfg_attr(feature = "nightly", feature(allocator_ext))]
#![no_std]

pub mod string_view;
pub mod str_repr;

#[cfg(feature = "use_alloc")]
pub mod string_view_alloc;

#[cfg(feature = "str_alloc")]
pub mod str_alloc;

#[cfg(feature = "str_alloc")]
pub use str_alloc::String;

pub use string_view::TrStringView;

#[cfg(test)]
extern crate std;
