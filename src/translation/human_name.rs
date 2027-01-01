use super::Translation;
use crate::naming::ActiveModelName;
use crate::validations::ValidationCatalog;

impl Translation {
    pub fn human_name<T: ActiveModelName>(locale: &str, catalog: &ValidationCatalog) -> String {
        let model_name = T::model_name();
        catalog.human_model_name(locale, &model_name.i18n_key, &model_name.human)
    }
}
