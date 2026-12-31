//! Compiles every example with core's compiler, and fails on any error. Each
//! one is compiled twice, because it's read in two ways:
//!
//! - from disk with its own `config.idp`, as `comline package build` does;
//! - from its schemas alone, with core's default settings, as the playground
//!   does. It never sees the `config.idp`, so an example that needs a setting
//!   from there builds with the CLI and still shows red in the playground.
//!
//! An example is a directory with a `meta.json` and a `package/` (see the
//! README). Each `.ids` under `package/src/` is a schema, in the namespace its
//! path spells.

use std::{
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use comline_core::package::build::{compile_package, PackageSources};

/// A schema's namespace, one segment per folder and one for the file, and its
/// source.
type Schema = (Vec<String>, String);

/// Compiles `schemas` with core's default settings, as the playground does.
fn compile(schemas: &[Schema]) -> Result<(), String> {
    let mut sources = PackageSources::new();
    for (namespace, text) in schemas {
        sources = sources.schema(namespace.clone(), text.clone());
    }
    sources.compile().map(|_| ()).map_err(|e| format!("{e:?}"))
}

/// Cases the rule must refuse, and one it must accept: if the compiler under
/// test doesn't enforce the rule, the examples passing says nothing.
fn controls() -> Result<(), String> {
    let types = "struct User {\n    id: u32\n}\n".to_string();
    let with = |api: &str| {
        vec![
            (vec!["types".to_string()], types.clone()),
            (vec!["api".to_string()], api.to_string()),
        ]
    };
    let refused_cases = [
        (
            "use package::types::User\n\nstruct Account {\n    owner: types::User\n}\n",
            "reference::qualifier-not-in-scope",
        ),
        (
            "use package::types\n\nstruct Account {\n    owner: User\n}\n",
            "reference::not-in-scope",
        ),
    ];
    for (api, code) in refused_cases {
        match compile(&with(api)) {
            Err(e) if e.contains(code) => println!("control: refused with {code}"),
            Err(e) => return Err(format!("control refused, but not with {code}:\n{e}")),
            Ok(()) => return Err(format!("control compiled, expected {code}:\n{api}")),
        }
    }
    let accepted = "use package::types\n\nstruct Account {\n    owner: types::User\n}\n";
    compile(&with(accepted)).map_err(|e| format!("control refused, expected to compile:\n{e}"))?;
    println!("control: accepted");
    Ok(())
}

/// Every `.ids` file under `dir`, in a stable order.
fn schema_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("read {}: {e}", dir.display()))?;
    let mut files = Vec::new();
    for entry in entries {
        let path = entry.map_err(|e| format!("read {}: {e}", dir.display()))?.path();
        if path.is_dir() {
            files.extend(schema_files(&path)?);
        } else if path.extension().is_some_and(|ext| ext == "ids") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// The schemas of the package at `package`. None at all is an error: an empty
/// package compiles, and would pass without having checked anything.
fn schemas(package: &Path) -> Result<Vec<Schema>, String> {
    let src = package.join("src");
    let mut schemas = Vec::new();
    for file in schema_files(&src)? {
        let namespace = file
            .strip_prefix(&src)
            .expect("listed under src")
            .with_extension("")
            .iter()
            .map(|segment| segment.to_string_lossy().into_owned())
            .collect();
        let text =
            fs::read_to_string(&file).map_err(|e| format!("read {}: {e}", file.display()))?;
        schemas.push((namespace, text));
    }
    if schemas.is_empty() {
        return Err(format!("no schemas in {}", src.display()));
    }
    Ok(schemas)
}

/// Compiles the example at `dir` both ways.
fn check(dir: &Path) -> Result<(), String> {
    let package = dir.join("package");
    let schemas = schemas(&package)?;
    compile_package(&package).map_err(|e| format!("as a package: {e:?}"))?;
    compile(&schemas).map_err(|e| format!("as the playground compiles it: {e}"))
}

fn main() -> ExitCode {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    if let Err(e) = controls() {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }

    // Absolute, because core refuses a package path that starts with `./`: its
    // glob drops the prefix, and then no schema is under the package.
    let root = fs::canonicalize(&root).expect("find the examples directory");
    let mut dirs: Vec<_> = fs::read_dir(&root)
        .expect("read the examples directory")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.join("meta.json").is_file())
        .collect();
    dirs.sort();

    let mut failed = false;
    for dir in &dirs {
        let name = dir.file_name().unwrap().to_string_lossy();
        match check(dir) {
            Ok(()) => println!("{name}: compiles"),
            Err(e) => {
                println!("{name}: REFUSED\n{e}");
                failed = true;
            }
        }
    }
    println!("{} examples", dirs.len());
    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
