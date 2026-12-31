use super::IsPresent;

impl<T, const N: usize> IsPresent for [T; N] {
    fn is_present(&self) -> bool {
        N > 0
    }
}
