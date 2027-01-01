use super::Translation;
use crate::naming::ActiveModelName;

impl Translation {
    pub fn i18n_scope<T: ActiveModelName>() -> &'static str {
        "activemodel"
    }
}
