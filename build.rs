fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_build::configure()
        .build_server(true)
        .build_client(true)
        .out_dir("src/kvstore/v1")
        .compile(
            &["proto/kvstore/v1/kv.proto"],
            &["proto"],
        )?;
    Ok(())
}




