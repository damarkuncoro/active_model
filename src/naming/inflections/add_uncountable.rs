use super::Inflections;

impl Inflections {
    /// Registers a word that should keep the same singular and plural form.
    pub fn uncountable(&mut self, word: impl Into<String>) {
        let word = word.into();
        if !self.uncountable.contains(&word) {
            self.uncountable.push(word);
        }
    }
}
