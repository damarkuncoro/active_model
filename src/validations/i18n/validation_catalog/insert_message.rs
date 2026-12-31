use super::ValidationCatalog;

impl ValidationCatalog {
    pub fn insert_message(
        &mut self,
        locale: impl Into<String>,
        kind: impl Into<String>,
        template: impl Into<String>,
    ) {
        self.messages
            .insert((locale.into(), kind.into()), template.into());
    }
}
