const PKG_NAME: &'static str = env!("CARGO_PKG_NAME");
const PKG_VERSION: &'static str = env!("CARGO_PKG_VERSION");

pub(crate) fn print_usage() {
  println!("Usage: {PKG_NAME} [URL] [Queries..]");
}

pub(crate) fn print_help() {
  print!("{PKG_NAME} - v");
  print_version();
  println!(
    "{}",
    [
      "Description: Get HTML elements using query like CSS selector",
      ""
    ]
    .join("\n")
  );
  print_usage();
  println!(
    "{}",
    [
      "",
      "Query:",
      "  [--type <type> [<attr>]] <selector>",
      "  *1: Arguments in [] are options.",
      "  *2: [<attr>] is required only if <type> == attr.",
      "",
      "Query types:",
      "  text        : Plain text in element (Default)",
      "                (i.e. text p + <p><span>Hello</span></p> -> Hello)",
      "  attr <attr> : Element tag attribute",
      "                (i.e. attr href a + <a href=\"./index.html\"></a> -> ./index.html)",
      "  html        : Whole HTML element",
      "                (i.e. html p + <p><span>Hello</span></p> -> <p><span>Hello</span></p>)",
      "  inner       : Inner HTML element",
      "                (i.e. inner a + <a><span>Hello</span></a> -> <span>Hello</span>)",
      "",
      "Options:",
      "  -t | --type <type> : Set query type.",
      "  -h | --help        : Print this help message and exit.",
      "  -v | --version     : Print version and exit.",
    ]
    .join("\n")
  );
}

pub(crate) fn print_version() {
  println!("{PKG_VERSION}");
}
