use jonny_rust_ui::shell::{app_icon, nav_group, nav_item, sidebar, switcher};

use super::*;

impl Shell {
	fn nav_item(&self, tab: Tab, cx: &mut Context<Self>) -> AnyElement {
		nav_item(tab.id(), tab.icon(), tab.label(), self.tab == tab, cx)
			.on_click(cx.listener(move |this, _, _, cx| this.set_tab(tab, cx)))
			.into_any_element()
	}

	pub(super) fn sidebar(&self, cx: &mut Context<Self>) -> Div {
		let main = [Tab::Library, Tab::Proton].map(|tab| self.nav_item(tab, cx));
		let icon = app_icon(crate::icons::APP_ICON, None, cx);
		sidebar(
			switcher(icon, crate::APP_NAME, t!("app.tagline"), false, cx),
			[nav_group(t!("nav.main"), main, cx)],
			self.nav_item(Tab::Settings, cx),
			cx,
		)
	}
}
