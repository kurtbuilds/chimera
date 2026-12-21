use super::*;

fn cache_binary(dir: &Path, major: &str, os: &str) -> PathBuf {
    let arch = match std::env::consts::ARCH {
        "x86_64" | "x86" => "x64",
        "aarch64" => "arm64",
        other => other,
    };
    let path = dir.join(format!("node{major}-{os}-{arch}/bin/node"));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"cached").unwrap();
    path
}

#[tokio::test]
async fn host_action_uses_only_its_requested_major() {
    let tmp = tempfile::tempdir().unwrap();
    let os = match std::env::consts::OS {
        "macos" => "darwin",
        other => other,
    };
    let node = cache_binary(tmp.path(), "24", os);
    let runtimes = NodeRuntimes::Host(tmp.path().to_owned());
    assert_eq!(runtimes.resolve(Some("24")).await.unwrap(), node);
    assert_eq!(tmp.path().read_dir().unwrap().count(), 1);
}

#[tokio::test]
async fn container_actions_select_linux_binaries_under_the_mount() {
    let tmp = tempfile::tempdir().unwrap();
    let runtimes = NodeRuntimes::Container(tmp.path().to_owned());
    let cached = |major| {
        let node = cache_binary(tmp.path(), major, "linux");
        Path::new("/github/externals").join(node.strip_prefix(tmp.path()).unwrap())
    };
    let current = cached("24");
    let default = cached("20");
    assert_eq!(runtimes.resolve(Some("24")).await.unwrap(), current);
    for version in [Some("20"), Some("16"), None] {
        assert_eq!(runtimes.resolve(version).await.unwrap(), default);
    }
}

#[test]
fn every_shipped_version_matches_its_major() {
    for (major, version) in NODE_VERSIONS {
        assert!(
            version.starts_with(&format!("v{major}.")),
            "{version} is not a Node {major} release"
        );
    }
    assert!(
        NODE_VERSIONS
            .iter()
            .any(|(major, _)| *major == DEFAULT_MAJOR),
        "the fallback major must be one we ship"
    );
}
