use anyhow::anyhow;
use scraper::{Html, Selector};
mod docs;
mod scrape_query;
use scrape_query::*;

type ProgramResult = anyhow::Result<(), anyhow::Error>;
const EXIT_SUCCESS: ProgramResult = Ok(());

// TODO: Use file as input instead of URL: -f | --file

fn main() -> ProgramResult {
  // コマンドライン引数を取得
  let raw_args: Vec<String> = std::env::args().skip(1).collect();

  // オプション処理 & 引数抽出
  let mut args: Vec<String> = Vec::with_capacity(raw_args.len());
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
      "-t" | "--type" => {
        args.push("--type".to_string());
      }
      arg_str => {
        if arg_str.starts_with("-") {
          return Err(anyhow!("No such option: {}", arg_str));
        } else {
          args.push(arg);
        }
      }
    }
  }

  // 引数をURLとクエリに分割
  let (url, args) = match &args[..] {
    [] | [_] => {
      // 引数が不足している場合、Usageを表示して終了
      docs::print_usage();
      return EXIT_SUCCESS;
    }
    [u, a @ ..] => (u, a),
  };

  // URL以降の引数を解釈し、QueryTypeに整形してVecにまとめる
  let queries = parse_query(args)?;

  // 指定されたURLへHTTPリクエストを送信し、HTMLを取得
  let body = reqwest::blocking::get(url)?.text()?;

  // HTMLをパース
  let document = Html::parse_document(&body);

  // 各クエリの結果をソートのためのNodeIdとともに格納するベクタを用意
  let mut matched_elements = Vec::new();

  // クエリを順次処理
  for query in queries {
    // クエリからセレクタを取り出す
    let selectors = match &query {
      QueryType::Attr { sel, .. } => sel,
      QueryType::Html { sel } => sel,
      QueryType::InnerHtml { sel } => sel,
      QueryType::Text { sel } => sel,
    };

    // セレクタをパース
    let selector = match Selector::parse(&selectors) {
      Ok(s) => s,
      Err(e) => return Err(anyhow!(e.to_string())),
    };

    // セレクタを用いて要素を取得
    let elements = document.select(&selector);

    // 取得した全要素を(NodeId, [出力したい文字列])に整形
    let id_and_matched: Vec<_> = match &query {
      QueryType::Attr { sel, attr } => {
        let err_msg = format!("No attribute '{}' found in element '{}'", attr, sel);
        elements
          .map(|elm_ref| {
            let attribute = elm_ref.attr(attr).unwrap_or(err_msg.as_str());
            (elm_ref.id(), attribute.to_string())
          })
          .collect()
      }
      QueryType::Html { sel: _ } => elements
        .map(|elm_ref| (elm_ref.id(), elm_ref.html()))
        .collect(),
      QueryType::InnerHtml { sel: _ } => elements
        .map(|elm_ref| (elm_ref.id(), elm_ref.inner_html()))
        .collect(),
      QueryType::Text { sel: _ } => elements
        .filter(|elm_ref| elm_ref.text().next().is_some())
        .map(|elm_ref| (elm_ref.id(), elm_ref.text().next().unwrap().to_string()))
        .collect(),
    };

    // 別クエリのものとマージ
    matched_elements.extend(id_and_matched);
  }

  // 各クエリでマッチしたものをHTMLの出現順にソート
  matched_elements.sort_by_key(|(id, _)| *id);

  // 出力
  println!(
    "{}",
    matched_elements
      .into_iter()
      .map(|(_, matched)| matched)
      .collect::<Vec<_>>()
      .join("\n")
  );

  EXIT_SUCCESS
}

/// URL以降の引数を解釈し、QueryTypeに整形してVecにまとめる<br>
/// 各引数の形式は\[<--type> \<qtype\>\] \<qselector\> ( []内の引数はオプション )<br>
/// qtypeの指定がない場合はQueryType::Textとして扱う
fn parse_query(args: &[String]) -> anyhow::Result<Vec<QueryType>, anyhow::Error> {
  let mut queries = Vec::with_capacity(args.len());
  let mut args_iter = args.into_iter();

  // イテレータを使用してargsを走査してクエリに整形
  while let Some(arg) = args_iter.next() {
    let query = match arg.as_str() {
      // タイプ指定ありの場合
      "--type" => {
        // --type <qtype> <qselector>のqtypeを取得
        if let Some(qtype) = args_iter.next() {
          // --type <qtype> <qselector>のqselectorを取得
          if let Some(qselector) = args_iter.next() {
            let qselector = qselector.clone();

            // qtypeごとにクエリを生成、queriesにまとめる
            match qtype.as_ref() {
              "attr" => {
                // --type attr <attr> <qselector>のため、qselectorをattrに入れ直す
                let attr = qselector;
                // 改めてqselectorを取得
                let qselector = args_iter
                  .next()
                  .expect("`--type attr` requires attribute.")
                  .clone();
                QueryType::Attr {
                  sel: qselector,
                  attr,
                }
              }
              "html" => QueryType::Html { sel: qselector },
              "inner" => QueryType::InnerHtml { sel: qselector },
              "text" => QueryType::Text { sel: qselector },
              _ => return Err(anyhow!("No such QueryType: {}", qtype)),
            }
          } else {
            return Err(anyhow!("No selector specified."));
          } // If let Some(qselector)
        } else {
          return Err(anyhow!("Option `--type` requires QueryType."));
        } // if let Some(qtype)
      } // arg = "--type"
      _ => {
        // タイプ指定なしの場合
        QueryType::Text { sel: arg.clone() }
      }
    }; // let query

    queries.push(query);
  }

  Ok(queries)
}
