use std::{borrow::Cow, process::Command};

use multimap::MultiMap;

use crate::collect::{FileInfo, Specialisation};

pub fn build_services(files: &[FileInfo], project_name: &str, output_dir: &str) {
    // Convert services to a hashmap
    let services_map = build_services_map(files);

    let commands = build_commands(services_map, project_name, output_dir);

    for mut command in commands {
        command.spawn().unwrap().wait().unwrap();
    }
}

/// Given a slice of FileInfos, generate a MultiMap between service names and FileInfos.
fn build_services_map(files: &[FileInfo]) -> MultiMap<&str, &FileInfo> {
    let mut services_map = MultiMap::new();

    for file in files {
        services_map.insert(file.service_name.as_str(), file);
    }

    services_map
}

/// Given a MultiMap between service names and FileInfos, generate a Vec of all Commands needs to
/// generate the nix files.
fn build_commands(
    services_map: MultiMap<&str, &FileInfo>,
    project_name: &str,
    output_dir: &str,
) -> Vec<Command> {
    let mut commands = Vec::new();

    for (service_name, files) in services_map.iter_all() {
        let dev_command = build_service_command(
            service_name,
            files,
            Specialisation::Development,
            project_name,
            output_dir,
        );

        let prod_command = build_service_command(
            service_name,
            files,
            Specialisation::Production,
            project_name,
            output_dir,
        );

        commands.push(dev_command);
        commands.push(prod_command);
    }

    commands
}

/// Generate a compose2nix command for a given service for all FileInfos that have a Specialisation
/// that matches the spec (i.e., the spec or Specialisation::All).
fn build_service_command(
    service_name: &str,
    files: &[&FileInfo],
    spec: Specialisation,
    project_name: &str,
    output_dir: &str,
) -> Command {
    let mut command = Command::new("compose2nix");

    let spec_file_part = spec.to_file_part();
    let output_path = format!("{output_dir}/{service_name}{spec_file_part}.nix");

    command.args([
        "-project",
        project_name,
        "-inputs",
        &build_inputs_arg(files, spec),
        "-output",
        &output_path,
    ]);

    command
}

/// Given a slice of FileInfos and a specialisation, generate a comma-separated String of all
/// paths matching that.
fn build_inputs_arg(files: &[&FileInfo], spec: Specialisation) -> String {
    let paths = files
        .iter()
        .filter(|f| f.specialisation == spec || f.specialisation == Specialisation::All)
        .map(|f| f.path.to_string_lossy());

    itertools::intersperse(paths, Cow::Borrowed(",")).fold(String::new(), |mut inputs, path| {
        inputs.push_str(path.as_ref());
        inputs
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn test_build_inputs_arg() {
        let files = [
            &FileInfo {
                service_name: String::from("foo"),
                path: PathBuf::from("./compose.foo.yaml"),
                tag: None,
                specialisation: Specialisation::All,
            },
            &FileInfo {
                service_name: String::from("foo"),
                path: PathBuf::from("./compose.foo.dev.yaml"),
                tag: Some(String::from("dev")),
                specialisation: Specialisation::Development,
            },
            &FileInfo {
                service_name: String::from("foo"),
                path: PathBuf::from("./compose.foo.prod.yaml"),
                tag: Some(String::from("prod")),
                specialisation: Specialisation::Production,
            },
        ];

        assert_eq!(
            build_inputs_arg(&files, Specialisation::Development),
            "./compose.foo.yaml,./compose.foo.dev.yaml"
        );
        assert_eq!(
            build_inputs_arg(&files, Specialisation::Production),
            "./compose.foo.yaml,./compose.foo.prod.yaml"
        );
    }
}
