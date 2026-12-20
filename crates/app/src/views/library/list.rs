use jonny_rust_ui::table::{framed_table, table_head, table_row, table_width};

use super::grid::run_label;
use super::*;

const ROW_HEIGHT: Pixels = px(52.);
const THUMB: (f32, f32) = (80., 45.);
const PLAY_W: f32 = 110.;
const DATE_W: f32 = 140.;
const NAME_MIN: f32 = 180.;
const GAP: f32 = 16.;
/// After the name, in the order they show. A narrow list drops them from the end.
const COLUMNS: [(Sort, f32); 3] = [
	(Sort::PlayTime, PLAY_W),
	(Sort::LastPlayed, DATE_W),
	(Sort::Added, DATE_W),
];

impl LibraryView {
	pub(super) fn list(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
		let theme = cx.theme().clone();
		let games: Vec<Game> = self.visible(cx).into_iter().cloned().collect();
		if games.is_empty() && self.unpacking.is_empty() {
			return self.nothing_shown(cx).into_any_element();
		}
		let LibraryPrefs {
			sort: current,
			descending,
			..
		} = self.prefs;
		let beside = match self.draft {
			Some(_) => px(DETAILS_WIDTH),
			None => px(0.),
		};
		let mut room = table_width(window, beside, cx).as_f32() - THUMB.0 - GAP - NAME_MIN;
		let columns: Vec<(Sort, f32)> = COLUMNS
			.into_iter()
			.take_while(|(_, width)| {
				room -= width + GAP;
				room >= 0.
			})
			.collect();
		let column = |sort: Sort, label: String, width: Option<f32>| {
			let arrow = (current == sort).then(|| {
				Icon::new(if descending {
					IconName::ChevronDown
				} else {
					IconName::ChevronUp
				})
				.xsmall()
			});
			h_flex()
				.id(SharedString::from(format!("col-{sort:?}")))
				.gap_1()
				.whitespace_nowrap()
				.when_some(width, |d, w| d.w(px(w)).flex_shrink_0().justify_end())
				.when(width.is_none(), |d| d.flex_1().min_w(px(NAME_MIN)))
				.when(current == sort, |d| d.text_color(theme.foreground))
				.cursor_pointer()
				.hover(|s| s.text_color(theme.foreground))
				.on_click(cx.listener(move |this, _, _, cx| this.set_sort(sort, cx)))
				.child(div().min_w_0().truncate().child(label))
				.children(arrow)
		};
		let header = table_head(cx)
			.child(div().w(px(THUMB.0)).flex_shrink_0())
			.child(column(Sort::Name, t!("lib.col_game").into(), None))
			.children(
				columns
					.iter()
					.map(|(sort, width)| column(*sort, sort.label(), Some(*width))),
			);
		let cell = |text: String, width: f32| {
			div()
				.w(px(width))
				.flex_shrink_0()
				.text_right()
				.text_sm()
				.child(text)
		};
		let pending: Vec<AnyElement> = self
			.unpacking
			.iter()
			.enumerate()
			.map(|(ix, u)| {
				let (label, progress) = match u.stage {
					PendingStage::Unpacking(p) => (t!("lib.unpacking"), Some(p)),
					PendingStage::Installing => (t!("lib.installing"), None),
				};
				table_row(("unpacking-row", ix), ROW_HEIGHT, false, cx)
					.child(
						div()
							.w(px(THUMB.0))
							.h(px(THUMB.1))
							.flex_shrink_0()
							.rounded(theme.radius)
							.border_1()
							.border_dashed()
							.border_color(theme.border),
					)
					.child(
						v_flex()
							.flex_1()
							.min_w(px(NAME_MIN))
							.child(div().truncate().font_medium().child(u.name.clone()))
							.child(
								div()
									.text_sm()
									.text_color(theme.muted_foreground)
									.child(label.into_owned()),
							),
					)
					.children(progress.map(|p| {
						h_flex()
							.gap_2()
							.w(px(PLAY_W + DATE_W))
							.child(Progress::new(("unpack-row-progress", ix)).value(p * 100.))
							.child(div().text_sm().child(format!("{:.0}%", p * 100.)))
					}))
					.into_any_element()
			})
			.collect();
		let rows = games.into_iter().map(|game| {
			let selected = self.selected.as_deref() == Some(&game.id);
			let run = self.runs.get(&game.id).copied();
			let id = game.id.clone();
			let play_id = game.id.clone();
			let art = self.art.get(&game.id).cloned().unwrap_or_default();
			let picture = art.hero.as_ref().or(art.grid.as_ref());
			let row_id = SharedString::from(format!("row-{}", game.id));
			table_row(row_id, ROW_HEIGHT, selected, cx)
				.when(game.hidden, |r| r.opacity(0.5))
				.cursor_pointer()
				.on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
					if event.click_count() >= 2 {
						this.launch(&play_id);
					} else {
						let again = this.selected.as_deref() == Some(id.as_str());
						this.select((!again).then(|| id.clone()), window, cx);
					}
				}))
				.child(cover(&game, picture, art.icon.as_ref(), THUMB, &theme))
				.child(
					v_flex()
						.flex_1()
						.min_w(px(NAME_MIN))
						.child(
							h_flex()
								.gap_1p5()
								.min_w_0()
								.children(game.favorite.then(|| {
									Icon::new(IconName::StarFill)
										.xsmall()
										.text_color(theme.warning)
								}))
								.children(game.hidden.then(|| {
									Icon::new(IconName::EyeOff)
										.xsmall()
										.text_color(theme.muted_foreground)
								}))
								.child(
									div()
										.min_w_0()
										.truncate()
										.font_medium()
										.child(game.name.clone()),
								),
						)
						.children(run.map(|state| {
							div()
								.text_sm()
								.text_color(theme.success)
								.child(run_label(state))
						})),
				)
				.children(
					columns
						.iter()
						.map(|(sort, width)| cell(cell_text(&game, *sort), *width)),
				)
				.context_menu(self.menu(&game, cx))
				.into_any_element()
		});
		let rows: Vec<AnyElement> = rows.collect();
		let count = pending.len() + rows.len();
		let body = v_flex()
			.id("library-list")
			.flex_1()
			.min_h_0()
			.overflow_y_scroll()
			.children(pending)
			.children(rows);
		v_flex()
			.size_full()
			.child(framed_table(header, body, count, ROW_HEIGHT, cx))
			.into_any_element()
	}
}

fn cell_text(game: &Game, sort: Sort) -> String {
	let text = match sort {
		Sort::Name => Some(game.name.clone()),
		Sort::PlayTime => (game.play_seconds > 0).then(|| format_play_time(game.play_seconds)),
		Sort::LastPlayed => game.last_played.map(format_date),
		Sort::Added => (game.added > 0).then(|| format_date(game.added)),
	};
	text.unwrap_or_else(|| "-".into())
}
