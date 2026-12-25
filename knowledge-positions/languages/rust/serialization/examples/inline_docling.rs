fn main() -> anyhow::Result<()> {
    let path = std::env::args_os().nth(1).expect("input path");
    let path = std::path::Path::new(&path);
    let bytes = std::fs::read(path)?;
    let mut count = 0;
    let result = jitk_extractor::extract(path, &bytes, |out| {
        let kind = jitk_native_serialization::kind(&out);
        anyhow::ensure!(kind == "docling", "unexpected parser: {kind}");
        println!("{}", jitk_native_serialization::serialized(&out)?);
        count += 1;
        Ok(())
    })?;
    anyhow::ensure!(count > 0 && result == jitk_extractor::Completion::Complete, "incomplete: {:?}", result);
    Ok(())
}
