use gpui_kit::component::button::Button;
use gpui_kit::component::chart::CandlestickChart;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::separator::Separator;
use gpui_kit::component::status_bar::StatusBar;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::toolbar::Toolbar;
use gpui_kit::component::{IconName, Theme, ThemeMode, TitleBar, v_flex};
use gpui_kit::*;

mod ibm;

struct Chart {
    data: Vec<ibm::Candle>,
    ticker: Entity<InputState>,
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        Theme::change(ThemeMode::Dark, None, cx);

        let window_options = TitleBar::window_options();

        let data = ibm::get_candles();

        cx.activate(true);
        open_window(window_options, cx, |window, cx| {
            let input = cx.new(|cx| InputState::new(window, cx).default_value("IBM"));

            cx.new(|_| Chart {
                data,
                ticker: input,
            })
        })
        .expect("Failed to open window");
    });
}

impl Render for Chart {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        v_flex().size_full().child(self.render_title_bar()).child(
            v_flex()
                .size_full()
                .child(self.render_toolbar())
                .child(self.render_chart())
                .child(self.render_status_bar()),
        )
    }
}

impl Chart {
    fn render_title_bar(&self) -> AnyElement {
        TitleBar::new()
            .child(div().child("Trader Pro"))
            .into_any_element()
    }
    fn render_toolbar(&self) -> AnyElement {
        Toolbar::new("toolbar")
            .child(Input::new(&self.ticker))
            .content(div().flex_1())
            .child(
                Button::new("more")
                    .icon(IconName::Ellipsis)
                    .tooltip("More options"),
            )
            .into_any_element()
    }
    fn render_chart(&self) -> AnyElement {
        let n = 300;
        let data = Vec::from(&self.data[..n]);
        CandlestickChart::new(data)
            .x(|d| d.date.clone())
            .open(|d| d.open)
            .high(|d| d.high)
            .low(|d| d.low)
            .close(|d| d.close)
            .tick_margin(n / 10)
            .into_any_element()
    }
    fn render_status_bar(&self) -> AnyElement {
        StatusBar::new()
            .left(Tag::secondary().child("IBM 5min"))
            .right(Tag::success().child("Connected"))
            .into_any_element()
    }
}
