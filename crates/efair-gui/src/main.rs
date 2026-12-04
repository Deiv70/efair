#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use gpui::{
    App, Application, Bounds, Context, Div, IntoElement, Render, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, rgb, size,
};

const BG: u32 = 0x171d28;
const PANEL: u32 = 0x1b2230;
const BORDER: u32 = 0x313949;
const TEXT: u32 = 0xdce5f2;
const MUTED: u32 = 0x9facbf;
const ACCENT: u32 = 0xe0bafa;

struct Request {
    method: &'static str,
    name: &'static str,
    path: &'static str,
}
const REQUESTS: [Request; 10] = [
    Request {
        method: "OPTIONS",
        name: "Allowed methods",
        path: "/users",
    },
    Request {
        method: "HEAD",
        name: "Check users",
        path: "/users",
    },
    Request {
        method: "GET",
        name: "List users",
        path: "/users?page={{page}}",
    },
    Request {
        method: "POST",
        name: "Create user",
        path: "/users",
    },
    Request {
        method: "PATCH",
        name: "Edit user",
        path: "/users/{{id}}",
    },
    Request {
        method: "PUT",
        name: "Replace user",
        path: "/users/{{id}}",
    },
    Request {
        method: "DELETE",
        name: "Delete user",
        path: "/users/{{id}}",
    },
    Request {
        method: "CONNECT",
        name: "Open tunnel",
        path: "{{host}}:443",
    },
    Request {
        method: "TRACE",
        name: "Trace request",
        path: "/users",
    },
    Request {
        method: "GET",
        name: "List products",
        path: "/products",
    },
];

fn method_color(method: &str) -> u32 {
    match method {
        "OPTIONS" => 0xa99989,
        "HEAD" => 0x82a18a,
        "GET" => 0x37f49a,
        "POST" => 0xd9a9fc,
        "PATCH" => 0xfbe571,
        "PUT" => 0xfdb66a,
        "DELETE" => 0xfd777f,
        "CONNECT" => 0x8e9db2,
        "TRACE" => 0x86a2a9,
        _ => TEXT,
    }
}

fn label(text: &'static str) -> Div {
    div()
        .text_size(px(11.0))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(rgb(MUTED))
        .child(text)
}

fn code(text: impl Into<gpui::SharedString>) -> Div {
    div()
        .font_family("Consolas")
        .text_size(px(12.0))
        .line_height(px(22.0))
        .text_color(rgb(0xb6c3d5))
        .child(text.into())
}

struct EfairWindow {
    selected: usize,
    run_view: bool,
    request_tab: usize,
    response_tab: usize,
    notice: bool,
}

impl EfairWindow {
    fn new() -> Self {
        Self {
            selected: 2,
            run_view: false,
            request_tab: 0,
            response_tab: 0,
            notice: false,
        }
    }

    fn rail(&self) -> impl IntoElement {
        div()
            .w(px(54.0))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(23.0))
            .pt(px(18.0))
            .bg(rgb(0x111722))
            .border_r_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .text_size(px(20.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(ACCENT))
                    .child(efair_core::NAME.chars().next().unwrap_or('E').to_string()),
            )
            .child("▤")
            .child("◫")
            .child("⚙")
    }

    fn request_row(&self, index: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let request = &REQUESTS[index];
        let selected = self.selected == index;
        div()
            .id(("request", index))
            .h(px(36.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .px(px(11.0))
            .rounded(px(7.0))
            .when(selected, |row| row.bg(rgb(0x3a3858)))
            .hover(|row| row.bg(rgb(if selected { 0x3a3858 } else { 0x293345 })))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.selected = index;
                this.notice = false;
                cx.notify();
            }))
            .child(
                div()
                    .w(px(58.0))
                    .flex_shrink_0()
                    .font_family("Consolas")
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_size(px(10.0))
                    .text_color(rgb(method_color(request.method)))
                    .child(request.method),
            )
            .child(div().text_size(px(12.0)).child(request.name))
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut tree = div()
            .id("sidebar-scroll")
            .w(px(238.0))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .px(px(11.0))
            .pt(px(21.0))
            .bg(rgb(PANEL))
            .border_r_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .pl(px(11.0))
                    .pb(px(17.0))
                    .child(label("WORKSPACE / TIENDA")),
            )
            .child(
                div()
                    .px(px(11.0))
                    .py(px(8.0))
                    .text_size(px(12.0))
                    .child("⌕   Buscar solicitud"),
            )
            .child(
                div()
                    .px(px(11.0))
                    .pt(px(18.0))
                    .pb(px(7.0))
                    .text_size(px(12.0))
                    .text_color(rgb(MUTED))
                    .child("⌄  users"),
            );
        for index in 0..9 {
            tree = tree.child(self.request_row(index, cx));
        }
        tree.child(
            div()
                .px(px(11.0))
                .pt(px(18.0))
                .pb(px(7.0))
                .text_size(px(12.0))
                .text_color(rgb(MUTED))
                .child("⌄  products"),
        )
        .child(self.request_row(9, cx))
    }

    fn request_tab(
        &self,
        index: usize,
        title: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.request_tab == index;
        div()
            .id(("request-tab", index))
            .h(px(37.0))
            .flex()
            .items_center()
            .border_b_2()
            .border_color(rgb(if selected { ACCENT } else { PANEL }))
            .text_size(px(12.0))
            .text_color(rgb(if selected { ACCENT } else { MUTED }))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.request_tab = index;
                cx.notify();
            }))
            .child(title)
    }

    fn response_tab(
        &self,
        index: usize,
        title: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.response_tab == index;
        div()
            .id(("response-tab", index))
            .h(px(37.0))
            .flex()
            .items_center()
            .border_b_2()
            .border_color(rgb(if selected { ACCENT } else { PANEL }))
            .text_size(px(12.0))
            .text_color(rgb(if selected { ACCENT } else { MUTED }))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.response_tab = index;
                cx.notify();
            }))
            .child(title)
    }

    fn level(name: &'static str, value: &'static str, highlighted: bool) -> impl IntoElement {
        div()
            .h(px(30.0))
            .flex()
            .items_center()
            .justify_between()
            .border_b_1()
            .border_color(rgb(0x293345))
            .font_family("Consolas")
            .text_size(px(11.0))
            .child(name)
            .child(
                div()
                    .text_color(rgb(if highlighted { ACCENT } else { MUTED }))
                    .child(value),
            )
    }

    fn request_content(&self) -> impl IntoElement {
        let content = div().pt(px(19.0));
        match self.request_tab {
            0 => content
                .child(code("01   page      = {{page}}"))
                .child(code("02   page_size = {{page_size}}"))
                .child(code("03   token     = ••••••••"))
                .child(
                    div()
                        .pt(px(30.0))
                        .pb(px(7.0))
                        .child(label("PRIORIDAD / PAGE_SIZE")),
                )
                .child(Self::level("0 parameter", "—", false))
                .child(Self::level("1 fields", "—", false))
                .child(Self::level("2 secrets", "—", false))
                .child(Self::level("3 variables", "50 ←", true))
                .child(Self::level("4 placeholders", "20", false)),
            1 => content
                .child(code("Authorization: Bearer ••••••••"))
                .child(code("Accept: application/json")),
            2 => content.child(code("Sin cuerpo para esta solicitud")),
            _ => content.child(code("Sin scripts configurados")),
        }
    }

    fn response_content(&self) -> impl IntoElement {
        let content = div().pt(px(19.0));
        if self.selected != 2 {
            return content.child(code("Aún no hay respuesta para esta solicitud."));
        }
        match self.response_tab {
            0 => content
                .child(code("{"))
                .child(code("  \"users\": ["))
                .child(code("    { \"id\": 1, \"name\": \"Ada\" },"))
                .child(code("    { \"id\": 2, \"name\": \"Grace\" }"))
                .child(code("  ],"))
                .child(code("  \"total\": 42"))
                .child(code("}")),
            1 => content
                .child(code("Content-Type: application/json"))
                .child(code("Cache-Control: no-cache")),
            _ => content
                .child(code("{\"users\":[{\"id\":1,\"name\":\"Ada\"},"))
                .child(code("{\"id\":2,\"name\":\"Grace\"}],\"total\":42}")),
        }
    }

    fn status_preview(code: &'static str, foreground: u32, background: u32) -> impl IntoElement {
        div()
            .px(px(9.0))
            .py(px(6.0))
            .rounded(px(6.0))
            .bg(rgb(background))
            .font_family("Consolas")
            .font_weight(gpui::FontWeight::BOLD)
            .text_size(px(11.0))
            .text_color(rgb(foreground))
            .child(code)
    }

    fn status_previews(&self) -> impl IntoElement {
        div()
            .pt(px(25.0))
            .child(label("ESTADOS HTTP · PREVIEW"))
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .pt(px(11.0))
                    .child(Self::status_preview("2XX", 0x70e1a3, 0x254a3a))
                    .child(Self::status_preview("4XX", 0xf6cc73, 0x524126))
                    .child(Self::status_preview("5XX", 0xff959c, 0x542e3b))
                    .child(Self::status_preview("Otros", 0x9fc8f5, 0x2b405b)),
            )
    }

    fn panes(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .border_t_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .id("request-scroll")
                    .flex_1()
                    .min_w_0()
                    .overflow_y_scroll()
                    .px(px(23.0))
                    .pt(px(19.0))
                    .child(label("SOLICITUD"))
                    .child(
                        div()
                            .flex()
                            .gap(px(23.0))
                            .pt(px(13.0))
                            .border_b_1()
                            .border_color(rgb(BORDER))
                            .child(self.request_tab(0, "Variables", cx))
                            .child(self.request_tab(1, "Headers", cx))
                            .child(self.request_tab(2, "Body", cx))
                            .child(self.request_tab(3, "Scripts", cx)),
                    )
                    .child(self.request_content()),
            )
            .child(
                div()
                    .id("response-scroll")
                    .flex_1()
                    .min_w_0()
                    .overflow_y_scroll()
                    .px(px(23.0))
                    .pt(px(19.0))
                    .bg(rgb(PANEL))
                    .border_l_1()
                    .border_color(rgb(BORDER))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(label("RESPUESTA"))
                            .child(
                                div()
                                    .px(px(9.0))
                                    .py(px(5.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(if self.selected == 2 {
                                        0x254a3a
                                    } else {
                                        0x2b405b
                                    }))
                                    .font_family("Consolas")
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_size(px(11.0))
                                    .text_color(rgb(if self.selected == 2 {
                                        0x70e1a3
                                    } else {
                                        0x9fc8f5
                                    }))
                                    .child(if self.selected == 2 {
                                        "200 OK · ejemplo"
                                    } else {
                                        "Sin respuesta"
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(23.0))
                            .pt(px(13.0))
                            .border_b_1()
                            .border_color(rgb(BORDER))
                            .child(self.response_tab(0, "JSON", cx))
                            .child(self.response_tab(1, "Headers", cx))
                            .child(self.response_tab(2, "Raw", cx)),
                    )
                    .child(self.response_content())
                    .child(self.status_previews()),
            )
    }

    fn view_button(
        &self,
        run: bool,
        title: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.run_view == run;
        div()
            .id(("bottom-view", run as usize))
            .px(px(13.0))
            .py(px(6.0))
            .rounded(px(5.0))
            .when(selected, |button| button.bg(rgb(0x514164)))
            .text_size(px(12.0))
            .text_color(rgb(if selected { 0xedd4ff } else { MUTED }))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.run_view = run;
                cx.notify();
            }))
            .child(title)
    }

    fn run_step(
        number: &'static str,
        title: &'static str,
        detail: &'static str,
        color: u32,
    ) -> impl IntoElement {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(7.0))
            .child(
                div()
                    .w(px(28.0))
                    .h(px(28.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(color))
                    .text_color(rgb(color))
                    .font_family("Consolas")
                    .text_size(px(11.0))
                    .child(number),
            )
            .child(div().text_size(px(12.0)).child(title))
            .child(
                div()
                    .font_family("Consolas")
                    .text_size(px(10.0))
                    .text_color(rgb(MUTED))
                    .child(detail),
            )
    }

    fn bottom_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let content = if self.run_view {
            div()
                .flex()
                .gap(px(16.0))
                .px(px(25.0))
                .py(px(23.0))
                .child(Self::run_step(
                    "✓",
                    "Prepare environment",
                    "int · resolved",
                    0x80e7a5,
                ))
                .child(Self::run_step(
                    "✓",
                    "List users",
                    "GET · 200 OK · 184 ms",
                    ACCENT,
                ))
                .child(Self::run_step(
                    "3",
                    "Create user",
                    "POST · pending",
                    0x8f9cb4,
                ))
                .child(Self::run_step(
                    "4",
                    "List products",
                    "GET · pending",
                    0x8f9cb4,
                ))
        } else {
            div()
                .flex()
                .flex_col()
                .px(px(25.0))
                .py(px(15.0))
                .child(code("✓  14:32:08  Resolved 3 values from environment int"))
                .child(code("✓  14:32:08  GET /users?page=1   200 OK   184 ms"))
                .child(code(if self.notice {
                    "La ejecución HTTP aún no está conectada al motor."
                } else {
                    "✓  14:32:08  Iteration 1/5 complete"
                }))
        };
        div()
            .h(px(178.0))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .bg(rgb(0x141b25))
            .border_t_1()
            .border_color(rgb(0x354254))
            .child(
                div()
                    .h(px(47.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(25.0))
                    .border_b_1()
                    .border_color(rgb(0x2d3948))
                    .child(label(if self.run_view {
                        "RUN · SMOKE-TEST / ITERATION 1 OF 5"
                    } else {
                        "CONSOLE"
                    }))
                    .child(
                        div()
                            .flex()
                            .p(px(3.0))
                            .rounded(px(8.0))
                            .border_1()
                            .border_color(rgb(0x47516b))
                            .bg(rgb(0x1e2534))
                            .child(self.view_button(false, "Console", cx))
                            .child(self.view_button(true, "Run", cx)),
                    ),
            )
            .child(content)
    }
}

impl Render for EfairWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let request = &REQUESTS[self.selected];
        div()
            .size_full()
            .flex()
            .bg(rgb(BG))
            .font_family("Segoe UI")
            .text_color(rgb(TEXT))
            .child(self.rail())
            .child(self.sidebar(cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .h(px(58.0))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px(23.0))
                            .border_b_1()
                            .border_color(rgb(BORDER))
                            .child(
                                div()
                                    .font_family("Consolas")
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_size(px(13.0))
                                    .child(format!(
                                        "{} / {}",
                                        if self.selected == 9 {
                                            "products"
                                        } else {
                                            "users"
                                        },
                                        request.name.to_lowercase().replace(' ', "-")
                                    )),
                            )
                            .child(
                                div()
                                    .px(px(8.0))
                                    .py(px(5.0))
                                    .rounded(px(7.0))
                                    .bg(rgb(0x39344e))
                                    .text_color(rgb(ACCENT))
                                    .font_family("Consolas")
                                    .text_size(px(11.0))
                                    .child("● int  /  dataset: example.csv"),
                            ),
                    )
                    .child(
                        div()
                            .h(px(88.0))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .px(px(26.0))
                            .child(
                                div()
                                    .h(px(48.0))
                                    .w_full()
                                    .flex()
                                    .items_center()
                                    .rounded(px(8.0))
                                    .border_1()
                                    .border_color(rgb(0x455368))
                                    .font_family("Consolas")
                                    .text_size(px(12.0))
                                    .child(
                                        div()
                                            .px(px(14.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(rgb(method_color(request.method)))
                                            .child(request.method),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .child(format!("{{{{base_url}}}}{}", request.path)),
                                    )
                                    .child(
                                        div()
                                            .id("send-request")
                                            .h_full()
                                            .flex()
                                            .items_center()
                                            .px(px(22.0))
                                            .bg(rgb(0xdfbdf7))
                                            .font_family("Segoe UI")
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(rgb(0x29233b))
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.run_view = false;
                                                this.notice = true;
                                                cx.notify();
                                            }))
                                            .child("Enviar ▶"),
                                    ),
                            ),
                    )
                    .child(self.panes(cx))
                    .child(self.bottom_panel(cx)),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1360.0), px(760.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| EfairWindow::new()),
        )
        .expect("failed to open EFAIR window");
        cx.activate(true);
    });
}
