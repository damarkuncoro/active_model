pub trait HasLength {
    fn length(&self) -> usize;
    fn is_nil(&self) -> bool {
        false
    }
    fn is_blank(&self) -> bool {
        false
    }
}
