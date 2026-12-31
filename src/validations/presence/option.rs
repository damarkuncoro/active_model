use super::IsPresent;

impl<T> IsPresent for Option<T>
where
    T: IsPresent,
{
    fn is_present(&self) -> bool {
        match self {
            Some(val) => val.is_present(),
            None => false,
        }
    }
}
