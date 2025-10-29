mod builder;

fn main() {
    let mut build = builder::MarkdownBuilder::new();
    build
        .add_title(1, "I will build the world!")
        .add_paragraph("snoup!");

    println!("{}", build.build());

    build.clear();
}
