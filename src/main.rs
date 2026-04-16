use mdbook_preprocessor::{Preprocessor, PreprocessorContext, book::{Book, BookItem}, errors::Error};
use regex::Regex;
use std::io;
use std::process;

struct SidenotePreprocessor;

impl Preprocessor for SidenotePreprocessor {
    fn name(&self) -> &str {
        "sidenote"
    }

    fn run(&self, _ctx: &PreprocessorContext, mut book: Book) -> Result<Book, Error> {
        let re = Regex::new(r"(?s)\{\{sidenote:\s*(.*?)\}\}").unwrap();

        book.for_each_mut(|item| {
            if let BookItem::Chapter(chapter) = item {
                let mut counter = 0;
                let safe_name = chapter.name.replace(|c: char| !c.is_alphanumeric(), "-").to_lowercase();
                
                chapter.content = re.replace_all(&chapter.content, |caps: &regex::Captures| {
                    counter += 1;
                    let id = format!("sn-{}-{}", safe_name, counter);
                    let content = &caps[1];

                    format!(
                        r#"<label for="{id}" class="margin-toggle"><sup>{counter}</sup></label><input type="checkbox" id="{id}" class="margin-toggle"/><span class="sidenote"><sup class="sidenote-number">{counter}</sup> {content}</span>"#,
                        id = id,
                        counter = counter,
                        content = content
                    )
                }).to_string();
            }
        });

        Ok(book)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() == 3 && args[1] == "supports" {
        process::exit(0);
    }

    // New 0.5 helper for parsing input/output
    let (ctx, book) = mdbook_preprocessor::parse_input(io::stdin()).expect("Failed to parse input");
    let processed_book = SidenotePreprocessor.run(&ctx, book).expect("Failed to process book");
    serde_json::to_writer(io::stdout(), &processed_book).expect("Failed to output book");
}
