pub trait IsPresent {
    fn is_present(&self) -> bool;
}

mod array;
mod bool;
mod hash_map;
mod hash_set;
mod json_value;
mod numeric;
mod option;
mod slice;
mod str;
mod string;
mod validate_absence;
mod validate_presence;
mod vec;

pub use validate_absence::validate_absence;
pub use validate_presence::validate_presence;
