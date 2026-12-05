use std::{borrow::Cow, process::Command};

use itertools::Itertools;
use multimap::MultiMap;

use crate::collect::FileInfo;

pub fn build_services(files: &[FileInfo], project_name: &str, output_dir: &str) {
    // Convert services to a hashmap
    let services_map = build_services_map(files);
}

fn build_services_map(files: &[FileInfo]) -> MultiMap<&str, &FileInfo> {
    let mut services_map = MultiMap::new();

    for file in files {
        services_map.insert(file.service_name.as_str(), file);
    }

    services_map
}

/// Given a service map, generate dev and prod input arguments for compose2nix. They array will
/// consist of comma-separated paths to each file for the service
fn build_commands(services_map: MultiMap<&str, &FileInfo>) -> Vec<String> {
    let mut commands = Vec::new();

    for (key, values) in services_map.iter_all() {
        // Generate the dev service
        let dev_paths = values
            .iter()
            .filter(|f| f.specialisation.include_in_dev())
            .map(|f| f.path.to_string_lossy());

        let dev_inputs = itertools::intersperse(dev_paths, Cow::Borrowed(",")).fold(
            String::from(""),
            |mut inputs, path| {
                inputs.push_str(path.as_ref());

                inputs
            },
        );
    }

    commands
}
