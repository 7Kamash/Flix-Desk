use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=native/out");
    println!("cargo:rerun-if-changed=ui");
    println!("cargo:rerun-if-changed=src/battery/hub");
    let mut files = String::from("const FILES: &[(&str, &str)] = &[\n");
    for folder in ["", "drivers/"] {
        let mut names: Vec<_> = std::fs::read_dir(Path::new("src/battery/hub").join(folder)).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).filter(|n| n.ends_with(".js")).collect();
        names.sort();
        for name in names {
            // Without the lines that are comments: more than a third of them.
            let text = std::fs::read_to_string(format!("src/battery/hub/{folder}{name}")).unwrap();
            let code: String = text.lines().filter(|l| !l.trim_start().starts_with("//")).map(|l| format!("{l}\n")).collect();
            files += &format!("({:?}, {:?}),\n", format!("{folder}{name}"), code);
        }
    }
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("hub.rs"), files + "];\n").unwrap();
    tauri_build::build()
}
