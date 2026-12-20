// use reqwest;

pub fn get_page(url: &str) -> Result<String, reqwest::Error> {
    reqwest::blocking::get(url)?.text()
}