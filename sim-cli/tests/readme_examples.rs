use sim_cli::parsing::SimParams;
use std::fs;
use std::path::PathBuf;

const EXAMPLES: [&str; 3] = ["random-activity", "defined-activity", "sim-network"];

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read_example(name: &str) -> String {
    let path = repo_root()
        .join("docs/examples")
        .join(format!("{name}.json"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()))
}

#[test]
fn example_configs_parse_as_sim_params() {
    for name in EXAMPLES {
        let contents = read_example(name);
        serde_json::from_str::<SimParams>(&contents)
            .unwrap_or_else(|e| panic!("docs/examples/{name}.json does not parse: {e}"));
    }
}

#[test]
fn readme_contains_example_configs() {
    let readme = fs::read_to_string(repo_root().join("README.md")).unwrap();
    for name in EXAMPLES {
        let contents = read_example(name);
        assert!(
            readme.contains(contents.trim_end()),
            "README.md is out of sync with docs/examples/{name}.json"
        );
    }
}
