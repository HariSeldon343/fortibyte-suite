//! One check on request from the command line, with this process's environment:
//! `cargo run --example check -- <id> <name> <version>`, for example `pdfcraft Pdfbyte 0.22.1`.
//! It prints the outcome and asks the catalog even when the check at start would wait.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [id, name, version] = args.as_slice() else {
        eprintln!("usage: check <id> <name> <version>");
        std::process::exit(2);
    };
    let app = fortibyte_update::App { id: leak(id), name: leak(name), version: leak(version) };
    let settings = fortibyte_update::Settings::from_env();
    println!("source: {:?}", settings.source);
    println!("{:?}", fortibyte_update::check(&app, fortibyte_update::Trigger::OnRequest, &settings));
}

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_string().into_boxed_str())
}
