pub struct MarkdownBuilder {
    content: String,
}

impl MarkdownBuilder {
    pub fn new() -> Self {
        MarkdownBuilder {
            content: String::new(),
        }
    }

    pub fn build(&self) -> String {
        self.content.clone()
    }

    pub fn clear(&mut self) {
        self.content = String::new();
    }

    pub fn add_paragraph(&mut self, value: &str) -> &mut Self {
        self.content.push_str(value);
        self
    }

    pub fn add_title(&mut self, level: i32, value: &str) -> &mut Self {
        for _ in 0..level {
            self.content.push('#');
        }
        self.content.push(' ');
        self.content.push_str(value);
        self.content.push('\n');
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_builder() {
        let builder = MarkdownBuilder::new();
        assert_eq!(builder.build(), "");
    }

    #[test]
    fn test_paragraph() {
        let mut builder = MarkdownBuilder::new();
        let result = builder.add_paragraph("Hello, world!").build();
        assert_eq!(result, "Hello, world!");
    }

    #[test]
    fn test_clear() {
        let mut builder = MarkdownBuilder::new();
        builder.add_title(1, "I will disapear!").clear();

        assert_eq!(builder.build(), "");
    }

    #[test]
    fn test_titles() {
        let mut builder = MarkdownBuilder::new();

        let res = builder.add_title(1, "Snoup!").build();
        assert_eq!(res, "# Snoup!\n");
    }
}
