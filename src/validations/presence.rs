use crate::errors::Errors;

pub trait IsPresent {
    fn is_present(&self) -> bool;
}

impl IsPresent for String {
    fn is_present(&self) -> bool {
        !self.trim().is_empty()
    }
}

impl IsPresent for &str {
    fn is_present(&self) -> bool {
        !self.trim().is_empty()
    }
}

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

impl<T> IsPresent for Vec<T> {
    fn is_present(&self) -> bool {
        !self.is_empty()
    }
}

pub fn validate_presence<T: IsPresent>(attribute: &str, value: &T, errors: &mut Errors, custom_message: Option<&str>) {
    if !value.is_present() {
        let msg = custom_message.unwrap_or("can't be blank");
        errors.add(attribute, "blank", msg);
    }
}

pub fn validate_absence<T: IsPresent>(attribute: &str, value: &T, errors: &mut Errors, custom_message: Option<&str>) {
    if value.is_present() {
        let msg = custom_message.unwrap_or("must be blank");
        errors.add(attribute, "present", msg);
    }
}
