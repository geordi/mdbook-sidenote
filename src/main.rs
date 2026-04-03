use mdbook::book::{Book, BookItem};
use mdbook::errors::Error;
use mdbook::preprocess::{CmdPreprocessor, Preprocessor, PreprocessorContext};
use regex::Regex;
use std::io;
use std::process;

struct SidenotePreprocessor;

impl Preprocessor for SidenotePreprocessor {
    fn name(&self) -> &str {
        "sidenote"
    }

    fn run(&self, _ctx: &PreprocessorContext, mut book: Book) -> Result<Book, Error> {
        // Regex to find {{sidenote: ... }} including multi-line notes
        let re = Regex::new(r"(?s)\{\{sidenote:\s*(.*?)\}\}").unwrap();

        book.for_each_mut(|item| {
            if let BookItem::Chapter(chapter) = item {
                // This counter resets to 0 at the start of every chapter
                let mut counter = 0;
                
                chapter.content = re
                    .replace_all(&chapter.content, |caps: &regex::Captures| {
                        counter += 1; // Increment for each note found
                        
                        let safe_name = chapter.name.replace(|c: char| !c.is_alphanumeric(), "-").to_lowercase();
                        let id = format!("sn-{}-{}", safe_name, counter);
                        let content = &caps[1];
                        
                        // We replaced the '⊕' symbol with <sup>{counter}</sup> 
                        // and added <sup>{counter}</sup> inside the sidenote span.
                        format!(
                            r#"<label for="{id}" class="margin-toggle"><sup>{counter}</sup></label><input type="checkbox" id="{id}" class="margin-toggle"/><span class="sidenote"><sup class="sidenote-number">{counter}</sup> {content}</span>"#,
                            id = id,
                            counter = counter,
                            content = content
                        )
                    })
                    .to_string();
            }
        });

        Ok(book)
    }

    fn supports_renderer(&self, renderer: &str) -> bool {
        renderer == "html"
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() == 3 && args[1] == "supports" {
        let renderer = &args[2];
        if SidenotePreprocessor.supports_renderer(renderer) {
            process::exit(0);
        } else {
            process::exit(1);
        }
    }

    let preprocessor = SidenotePreprocessor;
    let (ctx, book) = CmdPreprocessor::parse_input(io::stdin()).expect("Failed to parse input");
    let processed_book = preprocessor.run(&ctx, book).expect("Failed to process book");
    
    serde_json::to_writer(io::stdout(), &processed_book).expect("Failed to output processed book");
}
