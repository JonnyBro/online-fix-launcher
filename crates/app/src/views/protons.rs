use rust_i18n::t;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::component::button::{Button, ButtonVariant, ButtonVariants};
use gpui_kit::component::progress::Progress;
use gpui_kit::component::{
	ActiveTheme, Icon, IconName, Selectable, Sizable, StyledExt, WindowExt, h_flex, v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::*;
use jonny_rust_ui::badge::{Badge, Tone};
use jonny_rust_ui::page::{PageHeader, toolbar};
use jonny_rust_ui::settings::segments;
use jonny_rust_ui::table::{framed_table, table_head, table_row};
use jonny_rust_ui::theme::Mono;
use onlinefix_launcher_core::proton::{ProtonBuild, Source};
use onlinefix_launcher_core::proton_releases::{Provider, Release};
use onlinefix_launcher_core::{Command, Engine, Settings};

use crate::icons::AppIcon;
use crate::widgets::open_path;

const RELEASES_SHOWN: usize = 15;
const SOURCE_WIDTH: Rems = rems(12.);
const BUILD_ACTIONS_WIDTH: Rems = rems(13.);

/// Proton builds on this computer, and releases to download.
pub struct ProtonsView {
	engine: Rc<Engine>,
	folder: PathBuf,
	settings: Settings,
	builds: Vec<ProtonBuild>,
	missing_runtimes: Vec<u32>,
	provider: Provider,
	/// Missing until asked for, which happens when a source first shows.
	releases: HashMap<Provider, Result<Vec<Release>, String>>,
	loading: Vec<Provider>,
	/// Tag to download progress; `None` while unpacking.
	installing: HashMap<String, Option<f32>>,
}

impl ProtonsView {
	pub fn new(engine: Rc<Engine>, folder: PathBuf, settings: Settings) -> Self {
		Self {
			engine,
			folder,
			settings,
			builds: Vec::new(),
			missing_runtimes: Vec::new(),
			provider: Provider::GeProton,
			releases: HashMap::new(),
			loading: Vec::new(),
			installing: HashMap::new(),
		}
	}

	/// A source's releases are fetched once, when it's first shown.
	pub fn shown(&mut self, cx: &mut Context<Self>) {
		if !self.releases.contains_key(&self.provider) && !self.loading.contains(&self.provider) {
			self.reload(cx);
		}
	}

	fn reload(&mut self, cx: &mut Context<Self>) {
		if !self.loading.contains(&self.provider) {
			self.loading.push(self.provider);
		}
		self.engine.send(Command::ListProtonReleases(self.provider));
		self.engine.send(Command::RefreshProtons);
		cx.notify();
	}

	fn set_provider(&mut self, provider: Provider, cx: &mut Context<Self>) {
		self.provider = provider;
		self.shown(cx);
		cx.notify();
	}

	pub fn set_settings(&mut self, settings: Settings, cx: &mut Context<Self>) {
		self.settings = settings;
		cx.notify();
	}

	pub fn set_builds(&mut self, builds: Vec<ProtonBuild>, cx: &mut Context<Self>) {
		self.builds = builds;
		cx.notify();
	}

	pub fn set_missing_runtimes(&mut self, ids: Vec<u32>, cx: &mut Context<Self>) {
		self.missing_runtimes = ids;
		cx.notify();
	}

	pub fn set_releases(
		&mut self,
		provider: Provider,
		releases: Result<Vec<Release>, String>,
		cx: &mut Context<Self>,
	) {
		self.loading.retain(|p| *p != provider);
		self.releases.insert(provider, releases);
		cx.notify();
	}

	pub fn set_installing(&mut self, tag: String, progress: Option<f32>, cx: &mut Context<Self>) {
		self.installing.insert(tag, progress);
		cx.notify();
	}

	pub fn install_ended(&mut self, tag: &str, cx: &mut Context<Self>) {
		self.installing.remove(tag);
		cx.notify();
	}

	fn set_default(&mut self, dir: Option<PathBuf>) {
		let mut settings = self.settings.clone();
		settings.default_proton = dir;
		self.engine.send(Command::SaveSettings(settings));
	}

	fn confirm_remove(&self, build: &ProtonBuild, window: &mut Window, cx: &mut Context<Self>) {
		let engine = self.engine.clone();
		let dir = build.dir.clone();
		let text = t!("proton.remove_text", name = build.name).into_owned();
		window.open_alert_dialog(cx, move |alert, _, _| {
			let engine = engine.clone();
			let dir = dir.clone();
			alert
				.title(t!("proton.remove_title").into_owned())
				.description(text.clone())
				.confirm()
				.ok_text(t!("game.remove").into_owned())
				.cancel_text(t!("common.cancel").into_owned())
				.ok_variant(ButtonVariant::Danger)
				.on_ok(move |_, _, _| {
					engine.send(Command::RemoveProton(dir.clone()));
					true
				})
		});
	}

	fn default_choice(&self, cx: &mut Context<Self>) -> Div {
		let auto = Button::new("default-auto")
			.label(match self.builds.first() {
				Some(newest) => t!("proton.auto_is", name = newest.name),
				None => t!("proton.auto"),
			})
			.small()
			.outline()
			.selected(self.settings.default_proton.is_none())
			.on_click(cx.listener(|this, _, _, _| this.set_default(None)));
		toolbar()
			.child(
				div()
					.text_color(cx.theme().muted_foreground)
					.child(t!("proton.default").into_owned()),
			)
			.child(auto)
	}

	fn installed(&self, cx: &mut Context<Self>) -> AnyElement {
		if self.builds.is_empty() {
			let muted = cx.theme().muted_foreground;
			return note(t!("proton.none_installed").into_owned(), muted);
		}
		let head = table_head(cx)
			.child(div().flex_1().child(t!("proton.col_build").into_owned()))
			.child(
				div()
					.w(SOURCE_WIDTH)
					.flex_shrink_0()
					.child(t!("proton.col_source").into_owned()),
			)
			.child(div().w(BUILD_ACTIONS_WIDTH).flex_shrink_0());
		let mut height = px(0.);
		let mut rows = Vec::new();
		for (ix, build) in self.builds.iter().enumerate() {
			let runtime = build
				.runtime_app_id
				.filter(|id| self.missing_runtimes.contains(id));
			let lines = match runtime {
				Some(_) => 5.,
				None => 3.5,
			};
			let row_height = cx.theme().font_size * lines;
			height += row_height;
			rows.push(self.build_row(ix, build, runtime, row_height, cx));
		}
		// The rows differ in height, so the table gets them as one tall row.
		framed_table(head, v_flex().children(rows), 1, height, cx).into_any_element()
	}

	fn build_row(
		&self,
		ix: usize,
		build: &ProtonBuild,
		missing_runtime: Option<u32>,
		height: Pixels,
		cx: &mut Context<Self>,
	) -> Stateful<Div> {
		let muted = cx.theme().muted_foreground;
		let source = match build.source {
			Source::Launcher => t!("proton.src_launcher"),
			Source::CompatTools => t!("proton.src_compat"),
			Source::Steam => t!("proton.src_steam"),
		}
		.into_owned();
		let runtime_note = missing_runtime.map(|id| {
			h_flex()
				.gap_2()
				.text_sm()
				.child(
					div()
						.truncate()
						.text_color(cx.theme().warning)
						.child(t!("proton.runtime_missing").into_owned()),
				)
				.child(
					Button::new(("install-runtime", ix))
						.label(t!("proton.install_runtime"))
						.link()
						.xsmall()
						.on_click(move |_, _, cx| cx.open_url(&format!("steam://install/{id}"))),
				)
		});
		let name = v_flex()
			.flex_1()
			.min_w_0()
			.child(div().truncate().font_medium().child(build.name.clone()))
			.child(
				div()
					.text_sm()
					.text_color(muted)
					.mono(cx)
					.truncate()
					.child(build.dir.display().to_string()),
			)
			.children(runtime_note);
		let default = if self.settings.default_proton.as_ref() == Some(&build.dir) {
			Badge::new(Tone::Success, t!("proton.is_default")).into_any_element()
		} else {
			let dir = build.dir.clone();
			Button::new(("make-default", ix))
				.label(t!("proton.make_default"))
				.small()
				.outline()
				.on_click(cx.listener(move |this, _, _, _| this.set_default(Some(dir.clone()))))
				.into_any_element()
		};
		let remove = (build.source == Source::Launcher).then(|| {
			let build = build.clone();
			Button::new(("remove-build", ix))
				.icon(Icon::from(AppIcon::Trash))
				.small()
				.ghost()
				.tooltip(t!("game.remove"))
				.on_click(
					cx.listener(move |this, _, window, cx| this.confirm_remove(&build, window, cx)),
				)
		});
		table_row(("build", ix), height, false, cx)
			.child(name)
			.child(
				div()
					.w(SOURCE_WIDTH)
					.flex_shrink_0()
					.truncate()
					.text_sm()
					.text_color(muted)
					.child(source),
			)
			.child(
				h_flex()
					.w(BUILD_ACTIONS_WIDTH)
					.flex_shrink_0()
					.justify_end()
					.gap_1()
					.child(default)
					.children(remove),
			)
	}

	fn releases(&self, cx: &mut Context<Self>) -> AnyElement {
		let releases = match self.releases.get(&self.provider) {
			None => {
				let muted = cx.theme().muted_foreground;
				return note(t!("proton.loading").into_owned(), muted);
			}
			Some(Err(e)) => {
				let text = t!("proton.list_failed", error = e).into_owned();
				return note(text, cx.theme().danger);
			}
			Some(Ok(releases)) => releases,
		};
		let cells = |tag: AnyElement, date: AnyElement, size: AnyElement, action: AnyElement| {
			[
				div().flex_1().min_w_0().truncate().child(tag),
				div().w(rems(6.)).flex_shrink_0().child(date),
				div().w(rems(5.)).flex_shrink_0().text_right().child(size),
				h_flex()
					.w(rems(12.))
					.flex_shrink_0()
					.justify_end()
					.child(action),
			]
		};
		let head = table_head(cx).children(cells(
			t!("proton.col_version").into_owned().into_any_element(),
			t!("proton.col_date").into_owned().into_any_element(),
			t!("proton.col_size").into_owned().into_any_element(),
			Empty.into_any_element(),
		));
		let row_height = cx.theme().font_size * 2.75;
		let rows: Vec<_> = releases
			.iter()
			.take(RELEASES_SHOWN)
			.enumerate()
			.map(|(ix, release)| {
				let small = |text: String| {
					div()
						.text_sm()
						.text_color(cx.theme().muted_foreground)
						.child(text)
						.into_any_element()
				};
				let size = format!("{:.0} MB", release.size as f64 / 1_000_000.);
				table_row(("release", ix), row_height, false, cx).children(cells(
					div()
						.font_medium()
						.child(release.tag.clone())
						.into_any_element(),
					small(release.date.clone()),
					small(size),
					self.release_action(ix, release, cx),
				))
			})
			.collect();
		let count = rows.len();
		framed_table(head, v_flex().children(rows), count, row_height, cx).into_any_element()
	}

	/// The install button, or how far the install is.
	fn release_action(&self, ix: usize, release: &Release, cx: &mut Context<Self>) -> AnyElement {
		let installed = self.builds.iter().any(|b| {
			b.name == release.dir_name
				|| (release.provider == Provider::GeProton
					&& b.version.as_deref() == Some(&release.tag))
		});
		match self.installing.get(&release.tag).copied() {
			Some(Some(p)) => h_flex()
				.w_full()
				.gap_2()
				.child(Progress::new(("dl", ix)).value(p * 100.).flex_1())
				.child(div().text_sm().child(format!("{:.0}%", p * 100.)))
				.into_any_element(),
			Some(None) => Badge::new(Tone::Neutral, t!("proton.unpacking")).into_any_element(),
			None if installed => {
				Badge::new(Tone::Success, t!("proton.installed_tag")).into_any_element()
			}
			None => {
				let release = release.clone();
				Button::new(("install", ix))
					.label(t!("proton.install"))
					.icon(Icon::new(IconName::ArrowDown))
					.small()
					.outline()
					.on_click(cx.listener(move |this, _, _, cx| {
						this.engine.send(Command::InstallProton(release.clone()));
						this.installing.insert(release.tag.clone(), Some(0.));
						cx.notify();
					}))
					.into_any_element()
			}
		}
	}

	fn provider_switch(&self, cx: &mut Context<Self>) -> Div {
		let hint = match self.provider {
			Provider::GeProton => t!("proton.ge_hint"),
			Provider::CachyOs if onlinefix_launcher_core::proton_releases::cpu_has_v3() => {
				t!("proton.cachy_hint_v3")
			}
			Provider::CachyOs => t!("proton.cachy_hint"),
		};
		let selected = Provider::ALL
			.iter()
			.position(|p| *p == self.provider)
			.unwrap_or(0);
		let view = cx.entity().downgrade();
		toolbar()
			.gap_3()
			.child(segments(
				"provider",
				Provider::ALL.map(|p| p.label()),
				selected,
				move |ix, _, cx| {
					let _ = view.update(cx, |this, cx| this.set_provider(Provider::ALL[ix], cx));
				},
			))
			.child(
				div()
					.text_sm()
					.text_color(cx.theme().muted_foreground)
					.child(hint.into_owned()),
			)
	}
}

fn note(text: String, color: Hsla) -> AnyElement {
	div()
		.px_5()
		.pb_4()
		.text_color(color)
		.child(text)
		.into_any_element()
}

fn section(title: String) -> Div {
	div().px_5().pt_2().pb_2().font_semibold().child(title)
}

impl Render for ProtonsView {
	fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let folder = self.folder.clone();
		let open_folder = Button::new("protons-folder")
			.label(t!("common.open_folder"))
			.icon(Icon::new(IconName::FolderOpen))
			.outline()
			.on_click(move |_, _, _| {
				if let Err(e) = std::fs::create_dir_all(&folder) {
					tracing::warn!("{}: {e}", folder.display());
				}
				open_path(&folder);
			});
		v_flex()
			.size_full()
			.child(
				PageHeader::new(t!("tab.proton"))
					.refresh(
						t!("proton.reload"),
						cx.listener(|this, _, _, cx| this.reload(cx)),
					)
					.refreshing(self.loading.contains(&self.provider))
					.action(open_folder),
			)
			.child(
				div()
					.id("protons-body")
					.flex_1()
					.min_h_0()
					.overflow_y_scroll()
					.child(
						v_flex()
							.pb_2()
							.child(section(t!("proton.installed_title").into_owned()))
							.child(self.default_choice(cx))
							.child(self.installed(cx))
							.child(section(t!("proton.download_title").into_owned()))
							.child(self.provider_switch(cx))
							.child(self.releases(cx)),
					),
			)
	}
}
