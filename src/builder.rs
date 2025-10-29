pub struct MarkdownBuilder {
    content: String,
    /// Will insert '/n' between each "add_xxx" call
    auto_new_lines: bool,
}

impl MarkdownBuilder {
    pub fn new() -> Self {
        MarkdownBuilder {
            content: String::new(),
            auto_new_lines: false,
        }
    }

    fn run_after_add_hooks(&mut self) {
        if self.auto_new_lines {
            self.add_new_line();
        }
    }

    pub fn add_new_line(&mut self) -> &mut Self {
        self.content.push('\n');
        self
    }

    pub fn build(&self) -> String {
        self.content.clone()
    }

    pub fn clear(&mut self) -> &mut Self {
        self.content = String::new();
        self
    }

    pub fn add_paragraph(&mut self, value: &str) -> &mut Self {
        self.content.push_str(value);

        self.run_after_add_hooks();
        self
    }

    pub fn add_title(&mut self, level: i32, value: &str) -> &mut Self {
        for _ in 0..level {
            self.content.push('#');
        }
        self.content.push(' ');
        self.content.push_str(value);
        self.content.push('\n');

        self.run_after_add_hooks();
        self
    }

    pub fn toogle_auto_new_lines(&mut self) -> &mut Self {
        self.auto_new_lines = !self.auto_new_lines;
        self
    }

    pub fn set_auto_new_linew(&mut self, state: bool) -> &mut Self {
        self.auto_new_lines = state;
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

        builder.add_title(2, "doup");
        assert_eq!(builder.build(), "# Snoup!\n## doup\n")
    }

    #[test]
    fn test_add_new_line() {
        let mut builder = MarkdownBuilder::new();

        let res = builder.add_new_line().build();

        assert_eq!("\n", res);
    }

    #[test]
    fn test_toogle_new_line() {
        let mut builder = MarkdownBuilder::new();

        assert!(!builder.auto_new_lines);

        builder.toogle_auto_new_lines();

        assert!(builder.auto_new_lines);

        let res = builder.add_title(1, "???").add_title(2, "!").build();

        assert_eq!("# ???\n\n## !\n\n", res, "Auto new lines active");

        let res = builder
            .clear()
            .toogle_auto_new_lines()
            .add_title(1, "???")
            .add_title(2, "!")
            .build();

        assert_eq!("# ???\n## !\n", res, "Auto new lines deactivated");
    }

    #[test]
    fn test_set_auto_new_lines() {
        let mut builder = MarkdownBuilder::new();

        assert!(!builder.auto_new_lines);

        builder.set_auto_new_linew(true);
        assert!(builder.auto_new_lines);

        builder.set_auto_new_linew(true);
        assert!(builder.auto_new_lines);

        builder.set_auto_new_linew(false);
        assert!(!builder.auto_new_lines);
    }
}
