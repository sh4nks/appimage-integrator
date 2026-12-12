use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::Error;

#[derive(Debug, Clone)]
pub struct Dirs {
    pub appimages: PathBuf,
    pub extra_appimages: Vec<PathBuf>,
    pub watched: Vec<PathBuf>,
    pub desktop_entries: PathBuf,
    pub icons: PathBuf,
}

#[derive(Deserialize, Serialize, Default)]
#[serde(deny_unknown_fields)]
struct ConfigFile {
    appimage_dir: Option<String>,
    extra_appimage_dirs: Option<Vec<String>>,
    watch_dirs: Option<Vec<String>>,
}

impl Dirs {
    pub fn load() -> Result<Dirs, Error> {
        let home = std::env::home_dir().ok_or(Error::NoHomeDir)?;
        let data = xdg_dir("XDG_DATA_HOME", &home, ".local/share");
        let config_file = config_file(&home);
        let content = match fs::read_to_string(&config_file) {
            Ok(content) => content,
            Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(error.into()),
        };
        let (appimages, extra_appimages, watched) =
            parse(&content, &home).map_err(|message| Error::Config(config_file, message))?;
        Ok(Dirs {
            appimages,
            extra_appimages,
            watched,
            desktop_entries: data.join("applications"),
            icons: data.join("appimage-integrator/icons"),
        })
    }

    pub fn save(&self) -> Result<(), Error> {
        let home = std::env::home_dir().ok_or(Error::NoHomeDir)?;
        let config_file = config_file(&home);
        write(
            &config_file,
            &render(&self.appimages, &self.extra_appimages, &self.watched, &home),
        )
        .map_err(|error| Error::Config(config_file, error.to_string()))
    }
}

fn xdg_dir(variable: &str, home: &Path, fallback: &str) -> PathBuf {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home.join(fallback))
}

fn config_file(home: &Path) -> PathBuf {
    xdg_dir("XDG_CONFIG_HOME", home, ".config").join("appimage-integrator/config.toml")
}

fn write(config_file: &Path, content: &str) -> io::Result<()> {
    fs::create_dir_all(config_file.parent().unwrap())?;
    fs::write(config_file, content)
}

fn render(
    appimages: &Path,
    extra_appimages: &[PathBuf],
    watched: &[PathBuf],
    home: &Path,
) -> String {
    let collapse_all = |dirs: &[PathBuf]| {
        (!dirs.is_empty()).then(|| dirs.iter().map(|dir| collapse(dir, home)).collect())
    };
    let config = ConfigFile {
        appimage_dir: Some(collapse(appimages, home)),
        extra_appimage_dirs: collapse_all(extra_appimages),
        watch_dirs: collapse_all(watched),
    };
    toml::to_string(&config).unwrap()
}

fn collapse(path: &Path, home: &Path) -> String {
    match path.strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => path.display().to_string(),
    }
}

fn parse(content: &str, home: &Path) -> Result<(PathBuf, Vec<PathBuf>, Vec<PathBuf>), String> {
    let config: ConfigFile = toml::from_str(content).map_err(|error| error.to_string())?;
    let appimages = match &config.appimage_dir {
        Some(dir) => expand(dir, home)?,
        None => home.join("Applications"),
    };
    let mut extra_appimages = Vec::new();
    for dir in config.extra_appimage_dirs.iter().flatten() {
        let dir = expand(dir, home)?;
        if dir != appimages {
            extra_appimages.push(dir);
        }
    }
    let mut watched = Vec::new();
    for dir in config.watch_dirs.iter().flatten() {
        let dir = expand(dir, home)?;
        if dir != appimages && !extra_appimages.contains(&dir) {
            watched.push(dir);
        }
    }
    Ok((appimages, extra_appimages, watched))
}

fn expand(value: &str, home: &Path) -> Result<PathBuf, String> {
    if value == "~" {
        Ok(home.to_path_buf())
    } else if let Some(rest) = value.strip_prefix("~/") {
        Ok(home.join(rest))
    } else if Path::new(value).is_absolute() {
        Ok(PathBuf::from(value))
    } else {
        Err(format!(
            "\"{value}\" must be an absolute path or start with ~/"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{parse, render, write};
    use std::fs;
    use std::path::{Path, PathBuf};

    const HOME: &str = "/home/user";

    fn parsed(content: &str) -> Result<(PathBuf, Vec<PathBuf>, Vec<PathBuf>), String> {
        parse(content, Path::new(HOME))
    }

    #[test]
    fn defaults_to_applications_in_home() {
        let (appimages, extra_appimages, watched) = parsed("").unwrap();
        assert_eq!(appimages, Path::new("/home/user/Applications"));
        assert!(extra_appimages.is_empty());
        assert!(watched.is_empty());
    }

    #[test]
    fn reads_both_dir_lists_and_drops_repeated_dirs() {
        let (appimages, extra_appimages, watched) = parsed(
            "appimage_dir = \"/opt/apps\"\n\
             extra_appimage_dirs = [\"~/Games/AppImages\", \"/opt/apps\", \"/srv/apps\"]\n\
             watch_dirs = [\"~/Downloads\", \"/opt/apps\", \"/srv/apps\", \"~\"]",
        )
        .unwrap();
        assert_eq!(appimages, Path::new("/opt/apps"));
        assert_eq!(
            extra_appimages,
            [
                Path::new("/home/user/Games/AppImages"),
                Path::new("/srv/apps")
            ]
        );
        assert_eq!(
            watched,
            [Path::new("/home/user/Downloads"), Path::new("/home/user")]
        );
    }

    #[test]
    fn rejects_relative_paths_unknown_keys_and_wrong_types() {
        assert!(
            parsed("appimage_dir = \"Apps\"")
                .unwrap_err()
                .contains("must be an absolute path")
        );
        assert!(parsed("watch_dirs = [\"~user/Apps\"]").is_err());
        assert!(parsed("extra_appimage_dirs = [\"Apps\"]").is_err());
        assert!(
            parsed("watch_dir = \"~/Apps\"")
                .unwrap_err()
                .contains("unknown field")
        );
        assert!(parsed("watch_dirs = \"~/Apps\"").is_err());
    }

    #[test]
    fn renders_what_parse_reads_back() {
        let home = Path::new(HOME);
        let appimages = PathBuf::from("/home/user/My \"Apps\"");
        let extra_appimages = vec![PathBuf::from("/srv/apps")];
        let watched = vec![PathBuf::from("/home/user"), PathBuf::from("/home/username")];
        let content = render(&appimages, &extra_appimages, &watched, home);
        assert!(
            content.contains("extra_appimage_dirs = [\"/srv/apps\"]"),
            "{content}"
        );
        assert!(
            content.contains("watch_dirs = [\"~\", \"/home/username\"]"),
            "{content}"
        );
        assert_eq!(
            parsed(&content).unwrap(),
            (appimages, extra_appimages, watched)
        );

        let content = render(Path::new("/home/user/Apps"), &[], &[], home);
        assert_eq!(content, "appimage_dir = \"~/Apps\"\n");
        assert_eq!(
            parsed(&content).unwrap(),
            (PathBuf::from("/home/user/Apps"), vec![], vec![])
        );
    }

    #[test]
    fn writes_the_config_file_into_a_new_directory() {
        let dir =
            std::env::temp_dir().join(format!("appimage-integrator-config-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let config_file = dir.join("appimage-integrator/config.toml");
        write(&config_file, "appimage_dir = \"~/Apps\"\n").unwrap();
        write(&config_file, "appimage_dir = \"~/Other\"\n").unwrap();
        assert_eq!(
            fs::read_to_string(&config_file).unwrap(),
            "appimage_dir = \"~/Other\"\n"
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
