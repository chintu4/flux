use std::env;
use std::io::Write;
use std::fs::File;
// use std::io::Error;

//this function will not return any thing but write conenect to current path and display
pub fn report(website_name:&str,content: &str) ->std::io::Result<()> {
    //returns nothings.
    let path = env::current_dir()?;
    // println!("The current directory is {}", path.display());
    //    get current directly file system.
    let mut file = File::create(format!("{website_name}.html"))?;
    file.write_all(content.as_bytes())?;
    println!("Your Report saved at {}/{website_name}.html", path.display());
Ok(())
}
