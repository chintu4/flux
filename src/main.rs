mod view;
mod webpage;
// use std::env;

use view::report;
use webpage::get_page;

fn main() -> std::io::Result<()> {
    // let path = env::current_dir()?;
    // println!("The current directory is {}", path.display());
    // Ok(())

    // let args: Vec<String> = env::args().collect();

    // dbg!(&args[1]);
    // let _ = report("hello","<html></html>");

let reslet = get_page("https://example.com");
dbg!(&reslet);

    Ok(())
}
