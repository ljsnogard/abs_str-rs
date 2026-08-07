extern crate alloc;

use core::iter;

use crate::string_view::TrStringView;

impl TrStringView<str> for alloc::string::String {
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
        iter::once(self.as_str())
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
