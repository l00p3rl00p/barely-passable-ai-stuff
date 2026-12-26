#[tokio::main]
async fn main() -> anyhow::Result<()> {
    jitk_universal_extractor::initialize()?;
    for uri in std::env::args().skip(1) {
        for doc in jitk_universal_extractor::emit(&uri).await? {
            println!("{}", doc.content);
        }
    }
    Ok(())
}
