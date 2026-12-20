use rust_i18n::t;
use std::rc::Rc;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::notification::Notification;
use gpui_kit::component::{ActiveTheme, Disableable, Sizable, WindowExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;
use jonny_rust_ui::appearance::AppearanceSettings;
use jonny_rust_ui::badge::Tone;
use jonny_rust_ui::settings::{Section, Setting, SettingsPage, setting_group};
use jonny_rust_ui::theme::{Appearance, Mode, Mono};
use onlinefix_launcher_core::settings::{Language, Theme};
use onlinefix_launcher_core::{Command, Engine, Settings};

use crate::icons::AppIcon;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Category {
	Look,
	Games,
	App,
}

impl Category {
	const ALL: [Category; 3] = [Category::Look, Category::Games, Category::App];

	fn section(self) -> Section {
		match self {
			Category::Look => Section::look(),
			Category::Games => Section::new(AppIcon::Library, t!("set.cat_games")),
			Category::App => Section::app(),
		}
	}
}

/// Names stay in their own language.
const LANGUAGES: &[(&str, &str)] = &[("en", "English"), ("ru", "Русский")];

/// Most settings apply and save at once; the games folder and the
/// SteamGridDB key have their own Save buttons.
pub struct SettingsView {
	engine: Rc<Engine>,
	settings: Settings,
	category: Category,
	games_dir: Entity<InputState>,
	sgdb_key: Entity<InputState>,
	/// The answer to "Check", `None` before one.
	key_check: Option<Result<(), String>>,
	checking_key: bool,
	/// Where a portable copy keeps its data; such a copy gets no menu entry.
	portable: Option<std::path::PathBuf>,
	_inputs: Vec<Subscription>,
}

impl SettingsView {
	pub fn new(
		engine: Rc<Engine>,
		settings: Settings,
		portable: Option<std::path::PathBuf>,
		window: &mut Window,
		cx: &mut Context<Self>,
	) -> Self {
		let games_dir = cx.new(|cx| InputState::new(window, cx));
		let sgdb_key =
			cx.new(|cx| InputState::new(window, cx).placeholder(t!("set.sgdb_key_hint")));
		let redraw = |input: &Entity<InputState>, window: &mut Window, cx: &mut Context<Self>| {
			cx.subscribe_in(input, window, |_, _, event: &InputEvent, _, cx| {
				if matches!(event, InputEvent::Change) {
					cx.notify();
				}
			})
		};
		let inputs = vec![
			redraw(&games_dir, window, cx),
			redraw(&sgdb_key, window, cx),
		];
		let mut view = Self {
			_inputs: inputs,
			engine,
			settings,
			category: Category::Look,
			games_dir,
			sgdb_key,
			key_check: None,
			checking_key: false,
			portable,
		};
		view.fill_inputs(window, cx);
		view
	}

	fn fill_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
		let dir = self.settings.games_dir().display().to_string();
		let key = self.settings.steamgriddb_key.clone();
		self.games_dir
			.update(cx, |i, cx| i.set_value(dir, window, cx));
		self.sgdb_key
			.update(cx, |i, cx| i.set_value(key, window, cx));
	}

	pub fn on_saved(&mut self, settings: Settings, cx: &mut Context<Self>) {
		self.settings = settings;
		cx.notify();
	}

	pub fn key_checked(&mut self, result: Result<(), String>, cx: &mut Context<Self>) {
		self.checking_key = false;
		self.key_check = Some(result);
		cx.notify();
	}

	fn pick_games_dir(&self, window: &mut Window, cx: &mut Context<Self>) {
		let picked = cx.prompt_for_paths(PathPromptOptions {
			files: false,
			directories: true,
			multiple: false,
			prompt: None,
		});
		let input = self.games_dir.clone();
		cx.spawn_in(window, async move |_, cx| {
			if let Ok(Ok(Some(paths))) = picked.await
				&& let Some(path) = paths.into_iter().next()
			{
				let _ = cx.update(|window, cx| {
					input.update(cx, |i, cx| {
						i.set_value(path.display().to_string(), window, cx)
					})
				});
			}
		})
		.detach();
	}

	fn save_now(&mut self, change: impl Fn(&mut Settings)) {
		change(&mut self.settings);
		self.engine
			.send(Command::SaveSettings(self.settings.clone()));
	}

	/// `AppearanceSettings` has already applied it.
	fn set_appearance(&mut self, next: &Appearance, cx: &mut Context<Self>) {
		self.save_now(|s| {
			s.theme = match next.mode {
				Mode::System => Theme::System,
				Mode::Dark => Theme::Dark,
				Mode::Light => Theme::Light,
			};
			s.dark_scheme.clone_from(&next.dark_scheme);
			s.light_scheme.clone_from(&next.light_scheme);
		});
		cx.notify();
	}

	fn set_language(
		&mut self,
		code: Option<&'static str>,
		window: &mut Window,
		cx: &mut Context<Self>,
	) {
		let language = match code {
			Some("en") => Language::English,
			Some("ru") => Language::Russian,
			_ => Language::System,
		};
		self.save_now(|s| s.language = language);
		crate::apply_language(language);
		window.refresh();
		cx.notify();
	}

	fn look(&self, cx: &mut Context<Self>) -> AppearanceSettings {
		let language = match self.settings.language {
			Language::System => None,
			Language::English => Some("en"),
			Language::Russian => Some("ru"),
		};
		let view = cx.entity().downgrade();
		let for_language = view.clone();
		AppearanceSettings::new(crate::appearance(&self.settings), move |next, _, cx| {
			let _ = view.update(cx, |this, cx| this.set_appearance(next, cx));
		})
		.languages(language, LANGUAGES, move |code, window, cx| {
			let _ = for_language.update(cx, |this, cx| this.set_language(code, window, cx));
		})
	}

	fn desktop(&self, cx: &mut Context<Self>) -> AnyElement {
		let label = t!("set.desktop");
		if let Some(dir) = &self.portable {
			let text = t!("set.portable", path = dir.display()).into_owned();
			return Setting::new(label, hint(text, cx)).into_any_element();
		}
		let installed = crate::desktop::is_installed();
		let run = |install: bool| {
			move |_: &mut Self, _: &ClickEvent, window: &mut Window, cx: &mut Context<Self>| {
				let result = if install {
					crate::desktop::install()
				} else {
					crate::desktop::uninstall()
				};
				let note = match result {
					Ok(()) if install => {
						Notification::success(t!("set.desktop_added").into_owned())
					}
					Ok(()) => Notification::info(t!("set.desktop_removed").into_owned()),
					Err(e) => Notification::error(e),
				};
				window.push_notification(note, cx);
				cx.notify();
			}
		};
		let buttons = h_flex()
			.gap_2()
			.child(
				Button::new("desktop-install")
					.outline()
					.label(if installed {
						t!("set.desktop_update")
					} else {
						t!("set.desktop_add")
					})
					.on_click(cx.listener(run(true))),
			)
			.when(installed, |row| {
				row.child(
					Button::new("desktop-remove")
						.ghost()
						.label(t!("set.desktop_remove"))
						.on_click(cx.listener(run(false))),
				)
			});
		Setting::new(label, buttons)
			.hint(t!("set.desktop_hint"))
			.into_any_element()
	}

	fn games_dir(&self, cx: &mut Context<Self>) -> Setting {
		let text = self.games_dir.read(cx).value().trim().to_owned();
		let dir = std::path::PathBuf::from(text);
		let can_save = dir.is_absolute() && dir != self.settings.games_dir();
		let control = h_flex()
			.gap_2()
			.child(Input::new(&self.games_dir).flex_1().mono(cx))
			.child(
				Button::new("games-dir-browse")
					.label(t!("common.browse"))
					.outline()
					.on_click(cx.listener(|this, _, window, cx| this.pick_games_dir(window, cx))),
			)
			.child(
				Button::new("games-dir-save")
					.label(t!("game.save"))
					.primary()
					.disabled(!can_save)
					.on_click(cx.listener(move |this, _, _, cx| {
						this.save_now(|s| s.games_dir = Some(dir.clone()));
						cx.notify();
					})),
			);
		Setting::new(t!("set.games_dir"), control).hint(t!("set.games_dir_hint"))
	}

	fn steamgriddb(&self, cx: &mut Context<Self>) -> Setting {
		let key = self.sgdb_key.read(cx).value().trim().to_owned();
		let changed = key != self.settings.steamgriddb_key;
		let status = self.key_check.as_ref().map(|result| {
			let (text, tone) = match result {
				Ok(()) => (t!("set.sgdb_ok").into_owned(), Tone::Success),
				Err(e) => (e.clone(), Tone::Danger),
			};
			div().text_sm().text_color(tone.color(cx)).child(text)
		});
		let check = {
			let key = key.clone();
			Button::new("sgdb-check")
				.label(t!("set.sgdb_check"))
				.outline()
				.loading(self.checking_key)
				.disabled(key.is_empty())
				.on_click(cx.listener(move |this, _, _, cx| {
					this.checking_key = true;
					this.key_check = None;
					this.engine.send(Command::CheckSteamGridDbKey(key.clone()));
					cx.notify();
				}))
		};
		let save = Button::new("sgdb-save")
			.label(t!("game.save"))
			.primary()
			.disabled(!changed)
			.on_click(cx.listener(move |this, _, _, cx| {
				this.save_now(|s| s.steamgriddb_key = key.clone());
				cx.notify();
			}));
		let control = v_flex()
			.gap_1p5()
			.child(
				h_flex()
					.gap_2()
					.child(Input::new(&self.sgdb_key).flex_1())
					.child(check)
					.child(save),
			)
			.children(status)
			.child(hint(t!("set.sgdb_hint").into(), cx))
			.child(
				h_flex().child(
					Button::new("sgdb-get-key")
						.label("steamgriddb.com/profile/preferences/api")
						.link()
						.small()
						.on_click(|_, _, cx| {
							cx.open_url("https://www.steamgriddb.com/profile/preferences/api")
						}),
				),
			);
		Setting::new("SteamGridDB", control)
	}

	/// A checkbox that saves at once.
	fn toggle(
		&self,
		id: &'static str,
		label: impl Into<SharedString>,
		checked: bool,
		apply: fn(&mut Settings, bool),
		cx: &mut Context<Self>,
	) -> Checkbox {
		Checkbox::new(id)
			.label(label.into())
			.checked(checked)
			.on_click(cx.listener(move |this, checked: &bool, _, cx| {
				let checked = *checked;
				this.save_now(|s| apply(s, checked));
				cx.notify();
			}))
	}

	fn games(&self, cx: &mut Context<Self>) -> Div {
		let steam = self.toggle(
			"start-steam",
			t!("set.start_steam"),
			self.settings.start_steam,
			|s, on| s.start_steam = on,
			cx,
		);
		let checkup = h_flex().child(
			Button::new("checkup")
				.label(t!("chk.button"))
				.outline()
				.on_click(
					cx.listener(|this, _, _, _| this.engine.send(Command::Checkup { show: true })),
				),
		);
		setting_group(
			None,
			[
				self.games_dir(cx).into_any_element(),
				self.steamgriddb(cx).into_any_element(),
				Setting::new(t!("set.steam"), steam).into_any_element(),
				Setting::new(t!("chk.title"), checkup)
					.hint(t!("chk.hint"))
					.into_any_element(),
			],
		)
	}

	fn app(&self, cx: &mut Context<Self>) -> Div {
		let updates = self.toggle(
			"check-updates",
			t!("set.check_updates"),
			self.settings.check_app_updates,
			|s, on| s.check_app_updates = on,
			cx,
		);
		let notifications = self.toggle(
			"notifications",
			t!("set.notify"),
			self.settings.notifications,
			|s, on| s.notifications = on,
			cx,
		);
		setting_group(
			None,
			[
				Setting::new(t!("set.updates"), updates).into_any_element(),
				Setting::new(t!("set.notifications"), notifications).into_any_element(),
				self.desktop(cx),
			],
		)
	}
}

impl Render for SettingsView {
	fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let content = match self.category {
			Category::Look => self.look(cx).into_any_element(),
			Category::Games => self.games(cx).into_any_element(),
			Category::App => self.app(cx).into_any_element(),
		};
		let active = Category::ALL
			.iter()
			.position(|c| *c == self.category)
			.unwrap_or(0);
		let view = cx.entity().downgrade();
		SettingsPage::new(
			Category::ALL.map(Category::section),
			active,
			content,
			move |ix, _, cx| {
				let _ = view.update(cx, |this, cx| {
					this.category = Category::ALL[ix];
					cx.notify();
				});
			},
		)
	}
}

fn hint(text: String, cx: &App) -> impl IntoElement {
	div()
		.text_sm()
		.text_color(cx.theme().muted_foreground)
		.child(text)
}
