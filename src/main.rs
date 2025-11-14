use anyhow::anyhow;
use scraper::{Html, Selector};
mod docs;

type ProgramResult = anyhow::Result<(), anyhow::Error>;
const EXIT_SUCCESS: ProgramResult = Ok(());

// enum ElementType {
//   Attr(String),
//   Html,
//   InnerHtml,
//   Text,
// }

fn main() -> ProgramResult {
  // コマンドライン引数を取得
  let raw_args: Vec<String> = std::env::args().skip(1).collect();

  // オプション処理 & 引数抽出
  let mut args = Vec::with_capacity(raw_args.len());
  for arg in raw_args {
    match arg.as_str() {
      "-h" | "--help" => {
        docs::print_help();
        return EXIT_SUCCESS;
      }
      "-v" | "--version" => {
        docs::print_version();
        return EXIT_SUCCESS;
      }
      // "-t" | "--type" => {}
      arg_str => {
        if arg_str.starts_with("-") {
          return Err(anyhow!("No such option: {}", arg_str));
        } else {
          args.push(arg);
        }
      }
    }
  }

  let (url, selectors) = match &args[..] {
    [] | [_] => {
      // 引数が不足している場合、Usageを表示して終了
      docs::print_usage();
      return EXIT_SUCCESS;
    }
    [u, s, ..] => (u, s),
  };

  // 指定されたURLへHTTPリクエストを送信し、HTMLを取得
  let body = reqwest::blocking::get(url)?.text()?;

  // HTMLをパース
  let document = Html::parse_document(&body);

  // セレクターをパース
  let selector = match Selector::parse(&selectors) {
    Ok(s) => s,
    Err(e) => return Err(anyhow!(e.to_string())),
  };

  // セレクターを用いて要素を取得
  let elements = document.select(&selector);

  // 全要素を出力
  elements.for_each(|elm_ref| {
    // let inner = elm_ref.html();
    // println!("{inner}");
    if let Some(elm_text) = elm_ref.text().next() {
      println!("{elm_text}");
    }
  });

  EXIT_SUCCESS
}
