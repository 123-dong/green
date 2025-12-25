use std::{
    env, fs,
    path::{Path, PathBuf},
};

const GENERATED_DIR: &str = "grpc";
const PROTO_DIR: &str = "proto";
const DESCRIPTOR_FILE: &str = "descriptor.bin";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let crate_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    let proto_path = crate_root.join(PROTO_DIR);
    let generated_dir = crate_root.join(GENERATED_DIR);

    // regenerate
    if generated_dir.exists() {
        fs::remove_dir_all(&generated_dir)?;
    }
    fs::create_dir_all(&generated_dir)?;

    // skip "generated"
    let proto_files = collect_proto_files(&proto_path)?;

    println!("cargo:rerun-if-changed=proto");
    println!("Found proto files:");
    for file in &proto_files {
        println!("  {:?}", file.strip_prefix(&crate_root).unwrap_or(file));
    }

    tonic_build::configure()
        .file_descriptor_set_path(generated_dir.join(DESCRIPTOR_FILE))
        .build_server(true)
        .build_client(true)
        .out_dir(&generated_dir)
        .type_attribute(".", "#[derive(serde::Serialize, serde::Deserialize)]")
        .compile_protos(&proto_files, &[&proto_path])?;

    Ok(())
}

fn collect_proto_files(dir: &Path) -> Result<Vec<PathBuf>, std::io::Error> {
    let mut protos = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            protos.extend(collect_proto_files(&path)?);
        } else if path.extension().and_then(|e| e.to_str()) == Some("proto") {
            protos.push(path);
        }
    }
    Ok(protos)
}
