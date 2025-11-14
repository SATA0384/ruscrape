type CssSelector = String;
type Attribute = String;

#[derive(Debug, Clone)]
pub(crate) enum QueryType {
  Attr { sel: CssSelector, attr: Attribute },
  Html { sel: CssSelector },
  InnerHtml { sel: CssSelector },
  Text { sel: CssSelector },
}
