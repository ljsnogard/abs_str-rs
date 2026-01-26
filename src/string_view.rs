use core::{
    ops::{Index, Range, RangeFrom, RangeFull, RangeInclusive, RangeTo, RangeToInclusive},
    str,
};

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
    fn chars(&self) -> impl IntoIterator<Item = char>;

    fn char_indices(&self) -> impl IntoIterator<Item = (usize, char)>;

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
    fn len(&self) -> usize {
        str::len(self)
    }

    #[inline]
    fn is_empty(&self) -> bool {
        str::is_empty(self)
    }
}
