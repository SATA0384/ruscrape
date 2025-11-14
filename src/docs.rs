const PKG_NAME: &'static str = env!("CARGO_PKG_NAME");
const PKG_VERSION: &'static str = env!("CARGO_PKG_VERSION");

pub(crate) fn print_usage() {
  println!("Usage: {PKG_NAME} [URL] [Selector]");
}

pub(crate) fn print_help() {
  print!("{PKG_NAME} - v");
  print_version();
  println!(
    "{}",
    ["Description: Get HTML elements using CSS selector", ""].join("\n")
  );
  print_usage();
  println!(
    "{}",
    [
      "",
      "Options:",
      "  -h | --help    : Print this help message and exit.",
      "  -v | --version : Print version and exit."
    ]
    .join("\n")
  );
}

pub(crate) fn print_version() {
  println!("{PKG_VERSION}");
}
