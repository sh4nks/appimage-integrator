use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use inotify::{EventMask, Inotify, WatchMask};

use crate::integrate::integrate_in_place;
use crate::{Dirs, Error, Integrated, appimage_type, integrate, list, remove};

const PARTIAL_DOWNLOAD_SUFFIXES: [&str; 3] = [".zsync-tmp", ".part", ".crdownload"];

#[derive(Debug)]
pub enum Change {
    Integrated(Integrated),
    Removed(Integrated),
    Failed(PathBuf, Error),
}

struct WatchedDirs {
    in_place: Vec<PathBuf>,
    moved_in: Vec<PathBuf>,
}

pub fn sync(dirs: &Dirs, report: &mut dyn FnMut(Change)) -> Result<(), Error> {
    let watched = watched_dirs(dirs)?;
    for item in list(dirs)? {
        let is_watched = item.appimage.parent().is_some_and(|parent| {
            watched
                .in_place
                .iter()
                .chain(&watched.moved_in)
                .any(|dir| dir == parent)
        });
        if is_watched && !item.appimage.exists() {
            report(Change::Removed(remove(&item.id, dirs, true)?));
        }
    }
    for dir in &watched.in_place {
        for file in sorted_files(dir)? {
            integrate_file(&file, false, dirs, report)?;
        }
    }
    for dir in &watched.moved_in {
        for file in sorted_files(dir)? {
            move_in(&file, dirs, report);
        }
    }
    Ok(())
}

fn sorted_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        files.push(entry?.path());
    }
    files.sort();
    Ok(files)
}

pub fn watch(dirs: &Dirs, report: &mut dyn FnMut(Change)) -> Result<(), Error> {
    let mut inotify = Inotify::init()?;
    let mut watches = Vec::new();
    let watched = watched_dirs(dirs)?;
    let in_place = watched.in_place.into_iter().map(|dir| (dir, false));
    let moved_in = watched.moved_in.into_iter().map(|dir| (dir, true));
    for (dir, moves_in) in in_place.chain(moved_in) {
        let descriptor = inotify.watches().add(
            &dir,
            WatchMask::CLOSE_WRITE
                | WatchMask::MOVED_TO
                | WatchMask::DELETE
                | WatchMask::MOVED_FROM
                | WatchMask::DELETE_SELF
                | WatchMask::MOVE_SELF,
        )?;
        watches.push((descriptor, dir, moves_in));
    }
    sync(dirs, report)?;

    let mut buffer = [0u8; 4096];
    loop {
        for event in inotify.read_events_blocking(&mut buffer)? {
            let Some((_, dir, moves_in)) = watches
                .iter()
                .find(|(descriptor, _, _)| *descriptor == event.wd)
            else {
                continue;
            };
            let gone = EventMask::DELETE_SELF | EventMask::MOVE_SELF | EventMask::IGNORED;
            if event.mask.intersects(gone) {
                return Err(Error::WatchedDirGone(dir.clone()));
            }
            let Some(name) = event.name else { continue };
            if event.mask.contains(EventMask::ISDIR) {
                continue;
            }
            let file = dir.join(name);
            if event
                .mask
                .intersects(EventMask::CLOSE_WRITE | EventMask::MOVED_TO)
            {
                if *moves_in {
                    move_in(&file, dirs, report);
                } else {
                    integrate_file(&file, true, dirs, report)?;
                }
            } else if remove_integration(&file, dirs, report)? {
                sync(dirs, report)?;
            }
        }
    }
}

fn watched_dirs(dirs: &Dirs) -> io::Result<WatchedDirs> {
    let in_place = canonical(std::iter::once(&dirs.appimages).chain(&dirs.extra_appimages))?;
    let mut moved_in = canonical(dirs.watched.iter())?;
    moved_in.retain(|dir| !in_place.contains(dir));
    Ok(WatchedDirs { in_place, moved_in })
}

fn canonical<'a>(dirs: impl Iterator<Item = &'a PathBuf>) -> io::Result<Vec<PathBuf>> {
    let mut canonical = Vec::new();
    for dir in dirs {
        fs::create_dir_all(dir)?;
        canonical.push(fs::canonicalize(dir)?);
    }
    canonical.sort();
    canonical.dedup();
    Ok(canonical)
}

fn is_complete_appimage(file: &Path) -> bool {
    let name = file.file_name().unwrap().to_string_lossy();
    !name.starts_with('.')
        && !PARTIAL_DOWNLOAD_SUFFIXES
            .iter()
            .any(|suffix| name.ends_with(suffix))
        && matches!(appimage_type(file), Ok(Some(_)))
}

fn move_in(file: &Path, dirs: &Dirs, report: &mut dyn FnMut(Change)) {
    if !is_complete_appimage(file) {
        return;
    }
    match integrate(file, dirs) {
        Ok(integrated) => report(Change::Integrated(integrated)),
        Err(error) => report(Change::Failed(file.to_path_buf(), error)),
    }
}

fn integrate_file(
    file: &Path,
    refresh: bool,
    dirs: &Dirs,
    report: &mut dyn FnMut(Change),
) -> Result<(), Error> {
    if !is_complete_appimage(file) {
        return Ok(());
    }
    let current = list(dirs)?.into_iter().find(|item| item.appimage == file);
    if current.is_some() && !refresh {
        return Ok(());
    }
    match integrate_in_place(file, dirs) {
        Ok(integrated) if current.as_ref() == Some(&integrated) => {}
        Ok(integrated) => report(Change::Integrated(integrated)),
        Err(error) => report(Change::Failed(file.to_path_buf(), error)),
    }
    Ok(())
}

fn remove_integration(
    file: &Path,
    dirs: &Dirs,
    report: &mut dyn FnMut(Change),
) -> Result<bool, Error> {
    let Some(item) = list(dirs)?.into_iter().find(|item| item.appimage == file) else {
        return Ok(false);
    };
    report(Change::Removed(remove(&item.id, dirs, true)?));
    Ok(true)
}
