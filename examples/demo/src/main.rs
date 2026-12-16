use static_files_tide::ResourceFiles;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

#[async_std::main]
async fn main() -> tide::Result<()> {
    let bind = std::env::var("BIND").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    let files = ResourceFiles::new("/", generate()).resolve_not_found_to_root();
    let mut app = tide::new();
    app.at("/").get(files.clone());
    app.at("/*path").get(files);
    println!("Listening on http://{bind}");
    app.listen(bind).await?;
    Ok(())
}
