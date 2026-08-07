use core::fmt;

use crate::string_view::TrStringView;

#[derive(Clone)]
pub enum StrRepr<T, S>
where
    T: AsRef<str>,
    S: TrStringView<str>,
{
    Simple(T),
    LargeText(S),
}

impl<T, S> StrRepr<T, S>
where
    T: AsRef<str>,
    S: TrStringView<str>,
{
    #[inline]
    pub fn chars(&self) -> self::Chars<'_, S> {
        match self {
            StrRepr::Simple(s) => self::Chars::<'_, S>::Simple(s.as_ref().chars()),
            StrRepr::LargeText(x) => self::Chars::<'_, S>::LargeText(x.chars()),
        }
    }

    pub fn char_indices(&self) -> self::CharIndices<'_, S> {
        match self {
            StrRepr::Simple(s) => self::CharIndices::<'_, S>::Simple(s.as_ref().char_indices()),
            StrRepr::LargeText(x) => self::CharIndices::<'_, S>::LargeText(x.char_indices()),
        }
    }


    pub fn substrings_iter(&self) -> self::Substrings<'_, S> {
        match self {
            StrRepr::Simple(s) => self::Substrings::<'_, S>::Simple(s.as_ref().substrings_iter()),
            StrRepr::LargeText(x) => self::Substrings::<'_, S>::LargeText(x.substrings_iter()),
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        match self {
            Self::Simple(s) => s.as_ref().len(),
            Self::LargeText(x) => x.len(),
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Simple(s) => s.as_ref().is_empty(),
            Self::LargeText(x) => x.is_empty(),
        }
    }
}

impl<T, S> fmt::Debug for StrRepr<T, S>
where
    T: AsRef<str>,
    S: TrStringView<str>,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StrRepr::Simple(simple) => write!(f, "{}", simple.as_ref()),
            Self::LargeText(large) => {
                let mut it = large.substrings_iter().into_iter();
                if let Option::Some(s) = it.next() {
                    write!(f, "{}...<trunc>", s)
                } else {
                    write!(f, "<empty>")
                }
            }
        }
    }
}

impl<T, S> fmt::Display for StrRepr<T, S>
where
    T: AsRef<str>,
    S: TrStringView<str>,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StrRepr::Simple(simple) => write!(f, "{}", simple.as_ref()),
            Self::LargeText(large) => {
                write!(f, "```")?;
                for s in large.substrings_iter() {
                    write!(f, "{s}")?;
                }
                write!(f, "```")
            }
        }
    }
}

impl<T, S> AsRef<str> for StrRepr<T, S>
where
    T: AsRef<str>,
    S: TrStringView<str>,
{
    fn as_ref(&self) -> &str {
        match self {
            StrRepr::Simple(s) => s.as_ref(),
            StrRepr::LargeText(x) => {
                let mut it = x.substrings_iter().into_iter();
                if let Option::Some(s) = it.next() {
                    s
                } else {
                    ""
                }
            }
        }
    }
}

impl<T, S> TrStringView<str> for StrRepr<T, S>
where
    T: AsRef<str>,
    S: TrStringView<str>,
{
    type CharsIter<'f> = self::Chars<'f, S> where Self: 'f;
    type CharIndicesIter<'f> = self::CharIndices<'f, S> where Self: 'f;
    type SubstringsIter<'f> = self::Substrings<'f, S> where Self: 'f;


    #[inline]
    fn chars(&self) -> Self::CharsIter<'_> {
        StrRepr::chars(self)
    }

    #[inline]
    fn char_indices(&self) -> Self::CharIndicesIter<'_> {
        StrRepr::char_indices(self)
    }

    fn substrings_iter(&self) -> Self::SubstringsIter<'_> {
        StrRepr::substrings_iter(self)
    }

    #[inline]
    fn len(&self) -> usize {
        StrRepr::len(self)
    }

    #[inline]
    fn is_empty(&self) -> bool {
        StrRepr::is_empty(self)
    }
}

pub enum Chars<'a, S>
where
    S: 'a + TrStringView<str>,
{
    Simple(core::str::Chars<'a>),
    LargeText(<S as TrStringView>::CharsIter<'a>),
}

pub enum CharIndices<'a, S>
where
    S: 'a + TrStringView<str>,
{
    Simple(core::str::CharIndices<'a>),
    LargeText(<S as TrStringView>::CharIndicesIter<'a>),
}

pub enum Substrings<'a, S>
where
    S: 'a + TrStringView<str>,
{
    Simple(core::iter::Once<&'a str>),
    LargeText(<S as TrStringView>::SubstringsIter<'a>),
}

//-----------------------------------------
// impl
//-----------------------------------------

impl<'a, S> Iterator for Chars<'a, S>
where
    S: TrStringView<str>,
{
    type Item = char;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Chars::Simple(s) => s.next(),
            Chars::LargeText(x) => x.next(),
        }
    }
}

impl<'a, S> Iterator for CharIndices<'a, S>
where
    S: TrStringView<str>,
{
    type Item = (usize, char);
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            CharIndices::Simple(s) => s.next(),
            CharIndices::LargeText(x) => x.next(),
        }
    }
}

impl<'a, S> Iterator for Substrings<'a, S>
where
    S: TrStringView<str>,
{
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Substrings::Simple(inner) => inner.next(),
            Substrings::LargeText(inner) => inner.next(),
        }
    }
}
