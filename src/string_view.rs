use core::{
    iter::{self, Iterator},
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
    type CharsIter<'f>: Iterator<Item = char> where Self: 'f;
    type CharIndicesIter<'f>: Iterator<Item = (usize, char)> where Self: 'f;
    type SubstringsIter<'f>: Iterator<Item = &'f str> where Self: 'f;

    /// See [`core::str::chars`](https://doc.rust-lang.org/nightly/core/primitive.str.html#method.chars) or
    /// [`core::str::Chars`] for information.
    fn chars(&self) -> Self::CharsIter<'_>;

    /// See [`core::str::char_indices`](https://doc.rust-lang.org/nightly/core/primitive.str.html#method.char_indices)
    /// or [`core::str::CharIndices`] for information.
    fn char_indices(&self) -> Self::CharIndicesIter<'_>;

    /// Gets an iterator of substrings of this string view. The substrings are
    /// divided for the implementation's convenience and are content agnostics.
    ///
    /// This is designed for string cloning.
    fn substrings_iter(&self) -> Self::SubstringsIter<'_>;

    /// See [`core::str::len`](https://doc.rust-lang.org/nightly/core/primitive.str.html#method.len)
    fn len(&self) -> usize;

    /// See [`core::str::is_empty`](https://doc.rust-lang.org/nightly/core/primitive.str.html#method.is_empty)
    fn is_empty(&self) -> bool;
}

impl TrStringView<str> for str {
    type CharsIter<'f> = core::str::Chars<'f> where Self: 'f;
    type CharIndicesIter<'f> = core::str::CharIndices<'f> where Self: 'f;
    type SubstringsIter<'f> = core::iter::Once<&'f str> where Self: 'f;

    #[inline]
    fn chars(&self) -> Self::CharsIter<'_> {
        str::chars(self)
    }

    #[inline]
    fn char_indices(&self) -> Self::CharIndicesIter<'_> {
        str::char_indices(self)
    }

    #[inline]
    fn substrings_iter(&self) -> Self::SubstringsIter<'_> {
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

impl TrStringView<str> for &str {
    type CharsIter<'f> = core::str::Chars<'f> where Self: 'f;
    type CharIndicesIter<'f> = core::str::CharIndices<'f> where Self: 'f;
    type SubstringsIter<'f> = core::iter::Once<&'f str> where Self: 'f;

    #[inline]
    fn chars(&self) -> Self::CharsIter<'_> {
        str::chars(self)
    }

    #[inline]
    fn char_indices(&self) -> Self::CharIndicesIter<'_> {
        str::char_indices(self)
    }

    #[inline]
    fn substrings_iter(&self) -> Self::SubstringsIter<'_> {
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
