use std::path::{Path, PathBuf};

use directories::ProjectDirs;

use crate::error::{Error, IoContext, Result};

pub const APP_ID: &str = "onlinefix-launcher";
/// A file with this name next to the binary keeps all data beside it.
pub const PORTABLE_MARKER: &str = "portable.txt";
/// Where a portable copy keeps its data, next to the binary.
const PORTABLE_DIR: &str = "portable-data";

#[derive(Debug, Clone)]
pub struct AppPaths {
	config_dir: PathBuf,
	data_dir: PathBuf,
	cache_dir: PathBuf,
	portable: bool,
}

impl AppPaths {
	/// `~/.config`, `~/.local/share` and `~/.cache`, or their XDG overrides;
	/// a folder next to the binary for debug builds and portable copies.
	pub fn detect() -> Result<Self> {
		if let Some(root) = portable_root() {
			return Ok(Self {
				portable: true,
				..Self::under(root)
			});
		}
		let dirs = ProjectDirs::from("", "", APP_ID).ok_or(Error::NoPlatformDirs)?;
		Ok(Self {
			config_dir: dirs.config_dir().to_path_buf(),
			data_dir: dirs.data_dir().to_path_buf(),
			cache_dir: dirs.cache_dir().to_path_buf(),
			portable: false,
		})
	}

	/// Puts everything under one root; used by tests.
	pub fn under(root: impl AsRef<Path>) -> Self {
		let root = root.as_ref();
		Self {
			config_dir: root.join("config"),
			data_dir: root.join("data"),
			cache_dir: root.join("cache"),
			portable: false,
		}
	}

	/// Data lives next to the binary; nothing goes into the home folder.
	pub fn is_portable(&self) -> bool {
		self.portable
	}

	pub fn ensure_exist(&self) -> Result<()> {
		for dir in [&self.config_dir, &self.cache_dir, &self.logs_dir()] {
			std::fs::create_dir_all(dir).at(dir)?;
		}
		Ok(())
	}

	pub fn settings_file(&self) -> PathBuf {
		self.config_dir.join("settings.toml")
	}

	pub fn games_file(&self) -> PathBuf {
		self.config_dir.join("games.toml")
	}

	/// Window size and view choices kept by the GUI between runs.
	pub fn ui_state_file(&self) -> PathBuf {
		self.config_dir.join("ui.json")
	}

	pub fn logs_dir(&self) -> PathBuf {
		self.data_dir.join("logs")
	}

	/// Output of each game's last run.
	pub fn game_log(&self, id: &str) -> PathBuf {
		self.logs_dir().join("games").join(format!("{id}.log"))
	}

	/// Wine prefixes of games that don't set their own.
	pub fn default_prefixes_dir(&self) -> PathBuf {
		self.data_dir.join("prefixes")
	}

	/// Save backups, a folder per game name.
	pub fn backups_dir(&self) -> PathBuf {
		self.data_dir.join("backups")
	}

	/// Covers and icons, a folder per game.
	pub fn art_dir(&self) -> PathBuf {
		self.data_dir.join("art")
	}

	/// Downloaded helper programs, like winetricks.
	pub fn data_dir(&self) -> &Path {
		&self.data_dir
	}

	/// Proton builds the launcher downloaded.
	pub fn protons_dir(&self) -> PathBuf {
		self.data_dir.join("protons")
	}

	/// Held locked while the launcher runs, so a second copy can tell.
	pub fn lock_file(&self) -> PathBuf {
		// Each portable copy has its own data, so it may run beside the others.
		std::env::var_os("XDG_RUNTIME_DIR")
			.map(PathBuf::from)
			.filter(|dir| !self.portable && dir.is_dir())
			.unwrap_or_else(|| self.cache_dir.clone())
			.join(format!("{APP_ID}.lock"))
	}

	pub fn cache_dir(&self) -> &Path {
		&self.cache_dir
	}
}

fn portable_root() -> Option<PathBuf> {
	let exe = crate::app_update::current_exe().ok()?;
	let dir = exe.parent()?;
	(cfg!(debug_assertions) || dir.join(PORTABLE_MARKER).is_file()).then(|| dir.join(PORTABLE_DIR))
}
