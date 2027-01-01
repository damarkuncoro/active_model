use super::Translation;
use crate::naming::ActiveModelName;
use crate::validations::ValidationCatalog;

impl Translation {
    pub fn human_attribute_name<T: ActiveModelName>(
        locale: &str,
        attribute: &str,
        catalog: &ValidationCatalog,
    ) -> String {
        let model_name = T::model_name();
        catalog.human_attribute_name_for_model(locale, &model_name.i18n_key, attribute)
    }
}
