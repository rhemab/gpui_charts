use gpui_kit::component::button::Button;
use gpui_kit::component::chart::CandlestickChart;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::status_bar::StatusBar;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::toolbar::Toolbar;
use gpui_kit::component::{IconName, Theme, ThemeMode, TitleBar, v_flex};
use gpui_kit::*;

mod ibm;

struct Chart {
    data: Vec<ibm::Candle>,
    ticker: Entity<InputState>,
    visible_candles: [usize; 2],
    dragging: Option<Point<Pixels>>,
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        Theme::change(ThemeMode::Dark, None, cx);

        let window_options = WindowOptions {
            window_decorations: Some(WindowDecorations::Client),
            ..TitleBar::window_options()
        };

        let data = ibm::get_candles();

        cx.activate(true);
        open_window(window_options, cx, |window, cx| {
            let input = cx.new(|cx| InputState::new(window, cx).default_value("IBM"));
            let len = data.len();

            cx.new(|_| Chart {
                data,
                ticker: input,
                visible_candles: [len - 300, len],
                dragging: None,
            })
        })
        .expect("Failed to open window");
    });
}

impl Render for Chart {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex().size_full().child(self.render_title_bar()).child(
            v_flex()
                .id("window-body")
                .size_full()
                .child(self.render_toolbar())
                .child(self.render_chart(cx))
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
            .child(Input::new(&self.ticker).w(px(100.0)))
            .content(div().flex_1())
            .child(
                Button::new("more")
                    .icon(IconName::Ellipsis)
                    .tooltip("More options"),
            )
            .into_any_element()
    }
    fn render_chart(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let start = self.visible_candles[0];
        let end = self.visible_candles[1];
        let data = Vec::from(&self.data[start..end]);
        let data_len = data.len();
        div()
            .size_full()
            .on_scroll(cx.listener(|this, ev: &ScrollEvent, _w, cx| {
                match ev.delta {
                    ScrollDelta::Lines(Point { x: _, y }) => {
                        let step = (y.abs() as usize) * 3;
                        if y < 0.0 {
                            this.visible_candles[0] = this.visible_candles[0].saturating_sub(step);
                        } else if y > 0.0 {
                            this.visible_candles[0] += step;
                        }

                        this.visible_candles[0] =
                            this.visible_candles[0].clamp(0, this.visible_candles[1] - 10);
                    }
                    _ => {}
                }
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, ev: &MouseDownEvent, _w, _cx| {
                    this.dragging = Some(ev.position);
                }),
            )
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _w, _cx| {
                if ev.dragging()
                    && let Some(start) = this.dragging
                {
                    let delta = start - ev.position;
                    let x = delta.x.to_i32();
                    if x.abs() < 10 {
                        return;
                    }
                    let candles_len = this.visible_candles[1] - this.visible_candles[0];
                    let step = if candles_len >= 150 {
                        candles_len / 150
                    } else {
                        1
                    };
                    if x > 0 {
                        if this.visible_candles[1] < this.data.len() {
                            this.visible_candles[0] += step;
                            this.visible_candles[1] += step;
                        }
                    } else if x < 0 {
                        if this.visible_candles[0] > 0 {
                            this.visible_candles[0] = this.visible_candles[0].saturating_sub(step);
                            this.visible_candles[1] = this.visible_candles[1].saturating_sub(step);
                        }
                    }
                    this.visible_candles[0] =
                        this.visible_candles[0].clamp(0, this.visible_candles[1] - 10);
                    this.visible_candles[1] = this.visible_candles[1].clamp(10, this.data.len());
                    this.dragging = Some(ev.position);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _ev: &MouseUpEvent, _w, _cx| {
                    this.dragging = None;
                }),
            )
            .child(
                CandlestickChart::new(data)
                    .x(|d| d.date.clone())
                    .open(|d| d.open)
                    .high(|d| d.high)
                    .low(|d| d.low)
                    .close(|d| d.close)
                    .tick_margin(data_len / 10),
            )
            .into_any_element()
    }
    fn render_status_bar(&self) -> AnyElement {
        StatusBar::new()
            .left(Tag::secondary().child("IBM 5min"))
            .right(Tag::success().child("Connected"))
            .into_any_element()
    }
}
