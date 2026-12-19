use std::path::{Path, PathBuf};
use std::process::Command;

// The packaged macOS executable is also the control CLI.
#[cfg(not(test))]
const BUNDLE_BINARY: &str = "/Applications/Herdr.app/Contents/MacOS/Herdr";

fn find_binary(
    bundle: &Path,
    home: Option<&Path>,
    paths: Option<&std::ffi::OsStr>,
) -> Option<PathBuf> {
    std::iter::once(bundle.to_path_buf())
        .chain(home.map(|home| home.join(".local/bin/herdr-app")))
        .chain(
            paths
                .into_iter()
                .flat_map(std::env::split_paths)
                .map(|p| p.join("herdr-app")),
        )
        .find(|path| path.is_file())
}

#[cfg(not(test))]
pub fn default_binary() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let paths = std::env::var_os("PATH");
    find_binary(Path::new(BUNDLE_BINARY), home.as_deref(), paths.as_deref())
        .ok_or_else(|| "Herdr executable not found; install Herdr or add herdr-app to PATH".into())
}

pub fn command(binary: &Path, cmd: &str, target: &str, title: &str) -> Result<Command, String> {
    let (action, args) = match target {
        "new" => (
            "space.new",
            serde_json::json!({"name": title, "argv": ["/bin/sh", "-c", cmd]}),
        ),
        "tab" => (
            "terminal.open",
            serde_json::json!({"place": "tab", "name": title, "argv": ["/bin/sh", "-c", cmd]}),
        ),
        _ => {
            return Err(format!(
                "Herdr does not support target '{target}'; use new or tab"
            ))
        }
    };
    let mut command = Command::new(binary);
    command.args(["do", action, &args.to_string()]);
    Ok(command)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_bundle_then_cli_then_path() {
        let dir = tempfile::tempdir().unwrap();
        let bundle = dir.path().join("bundle");
        let home = dir.path().join("home");
        let cli = home.join(".local/bin/herdr-app");
        let path = dir.path().join("bin");
        std::fs::create_dir_all(cli.parent().unwrap()).unwrap();
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("herdr-app"), "").unwrap();
        assert_eq!(
            find_binary(&bundle, Some(&home), Some(path.as_os_str())),
            Some(path.join("herdr-app"))
        );
        std::fs::write(&cli, "").unwrap();
        assert_eq!(
            find_binary(&bundle, Some(&home), Some(path.as_os_str())),
            Some(cli)
        );
        std::fs::write(&bundle, "").unwrap();
        assert_eq!(
            find_binary(&bundle, Some(&home), Some(path.as_os_str())),
            Some(bundle)
        );
        assert_eq!(find_binary(Path::new("/nonexistent"), None, None), None);
    }

    #[test]
    fn constructs_json_arguments_without_shell_interpolation() {
        let cmd = "printf '%s' \"hi\\there\"\nnext";
        for (target, action) in [("new", "space.new"), ("tab", "terminal.open")] {
            let command = command(Path::new("/Herdr"), cmd, target, "A \"title\"").unwrap();
            let args: Vec<_> = command
                .get_args()
                .map(|arg| arg.to_str().unwrap())
                .collect();
            assert_eq!(command.get_program(), "/Herdr");
            assert_eq!(&args[..2], &["do", action]);
            let value: serde_json::Value = serde_json::from_str(args[2]).unwrap();
            assert_eq!(value["argv"], serde_json::json!(["/bin/sh", "-c", cmd]));
            assert_eq!(value["name"], "A \"title\"");
            if target == "tab" {
                assert_eq!(value["place"], "tab");
            }
        }
        assert!(command(Path::new("/Herdr"), cmd, "current", "x").is_err());
        assert!(command(Path::new("/Herdr"), cmd, "virtual", "x").is_err());
    }
}
