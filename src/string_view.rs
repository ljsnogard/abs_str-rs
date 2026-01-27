use core::{
    iter,
    ops::{
        Index, Range, RangeFrom, RangeFull, 
        RangeInclusive, RangeTo, RangeToInclusive
    },
    str,
};

/// An abstract trait for string like types, of which memory is allocated by
/// different allocators, which may use vec or tree to organize its content.
pub trait TrStringView<TStr = str>
where
    TStr: ?Sized
        + Index<Range<usize>, Output: TrStringView<TStr>>
        + Index<RangeFrom<usize>, Output: TrStringView<TStr>>
        + Index<RangeTo<usize>, Output: TrStringView<TStr>>
        + Index<RangeFull, Output: TrStringView<TStr>>
        + Index<RangeInclusive<usize>, Output: TrStringView<TStr>>
        + Index<RangeToInclusive<usize>, Output: TrStringView<TStr>>
{
    /// See [`core::str::chars`](primitive@core::str#fn.chars) or
    /// [`core::str::Chars`] for information.
    fn chars(&self) -> impl IntoIterator<Item = char>;

    /// See [`core::str::char_indices`](primitive@core::str#fn.char_indices)
    /// or [`core::str::CharIndices`] for information.
    fn char_indices(&self) -> impl IntoIterator<Item = (usize, char)>;

    /// Gets an iterator of substrings of this string view. This is designed
    /// for string cloning.
    fn substrings_iter(&self) -> impl IntoIterator<Item = &str>;

    fn len(&self) -> usize;

    fn is_empty(&self) -> bool;
}

impl TrStringView<str> for str {
    #[inline]
    fn chars(&self) -> impl IntoIterator<Item = char> {
        str::chars(self)
    }

    #[inline]
    fn char_indices(&self) -> impl IntoIterator<Item = (usize, char)> {
        str::char_indices(self)
    }

    #[inline]
    fn substrings_iter(&self) -> impl IntoIterator<Item = &str> {
        iter::once(self)
    }

    #[inline]
    fn len(&self) -> usize {
        str::len(self)
    }

    #[inline]
    fn is_empty(&self) -> bool {
        str::is_empty(self)
    }
}

impl<'a> TrStringView<str> for &'a str {
    #[inline]
    fn chars(&self) -> impl IntoIterator<Item = char> {
        str::chars(self)
    }

    #[inline]
    fn char_indices(&self) -> impl IntoIterator<Item = (usize, char)> {
        str::char_indices(self)
    }

    #[inline]
    fn substrings_iter(&self) -> impl IntoIterator<Item = &str> {
        iter::once(*self)
    }

    #[inline]
    fn len(&self) -> usize {
        str::len(self)
    }

    #[inline]
    fn is_empty(&self) -> bool {
        str::is_empty(self)
    }
}
