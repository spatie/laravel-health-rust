use std::{env, fs, path::Path};

fn guides(path: &Path, files: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(path).expect("read documentation directory") {
        let path = entry.expect("documentation entry").path();
        if path.is_dir() {
            guides(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "md") {
            files.push(path);
        }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=docs");
    let mut files = vec![];
    if Path::new("docs").exists() {
        guides(Path::new("docs"), &mut files);
    }
    files.sort();
    let mut source = String::new();
    for (index, path) in files.iter().enumerate() {
        let absolute = path.canonicalize().expect("documentation path");
        source.push_str(&format!(
            "#[doc = include_str!({:?})] mod guide_{index} {{}}\n",
            absolute
        ));
    }
    fs::write(
        Path::new(&env::var("OUT_DIR").expect("OUT_DIR")).join("guides.rs"),
        source,
    )
    .expect("write doctest modules");
}
