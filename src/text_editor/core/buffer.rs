pub trait Buffer {
    fn char_at(
        &self,
        offset: usize,
    ) -> Option<char>;
    fn line_at(
        &self,
        line_number: usize,
    ) -> Option<String>;
    fn line_count(&self) -> usize;
    fn len(&self) -> usize;
    fn text_at(
        &self,
        start_offset: usize,
        length: usize,
    ) -> Option<String>;
    fn full_text(&self) -> String;
    fn offset_to_line_col(
        &self,
        offset: usize,
    ) -> Option<(usize, usize)>;
    fn line_col_to_offset(
        &self,
        line: usize,
        col: usize,
    ) -> Option<usize>;

    fn insert(
        &mut self,
        offset: usize,
        text: &str,
    );
    fn delete(
        &mut self,
        offset: usize,
        length: usize,
    );
    fn replace(
        &mut self,
        offset: usize,
        length: usize,
        text: &str,
    );

    // fn on_change(callback) -> subscription_handle
}
