extern crate alloc;

use core::iter;

use crate::string_view::TrStringView;

impl TrStringView<str> for alloc::string::String {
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

#[cfg(test)]
mod tests_ {
    extern crate std;

    use crate::string_view::TrStringView;

    fn make_sure_impls_string_view_<T: ?Sized + TrStringView>(t: &T) {
        let _ = t;
    }

    #[test]
    fn make_sure_str_impls_string_view() {
        let s = "_";
        make_sure_impls_string_view_(s);

        let s = std::string::String::new();
        make_sure_impls_string_view_(&s);
    }
}
