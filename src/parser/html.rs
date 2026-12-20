use html5ever::tendril::*;
use html5ever::tokenizer::{BufferQueue, Tokenizer, TokenizerOpts, TokenSink, TokenSinkResult, Token};
struct Printer;
impl TokenSink for Printer {
   type Handle = ();
   fn process_token(&mut self, token: Token, _line: u64) -> TokenSinkResult<()> {
       println!("{:?}", token);
       TokenSinkResult::Continue
   }
}
// fn main() {
//    let html = "<p class='price'>$19.99</p>";
//    let mut input = BufferQueue::new();
//    input.push_back(ByteTendril::from(html).try_reinterpret::<fmt::UTF8>().unwrap());
//    let mut tok = Tokenizer::new(Printer, TokenizerOpts::default());
//    tok.feed(&mut input);
//    tok.end();
// }