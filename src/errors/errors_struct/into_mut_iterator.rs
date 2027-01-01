use super::Errors;
use crate::error::Error;
use std::slice;

impl<'a> IntoIterator for &'a mut Errors {
    type Item = &'a mut Error;
    type IntoIter = slice::IterMut<'a, Error>;

    fn into_iter(self) -> Self::IntoIter {
        self.errors.iter_mut()
    }
}
