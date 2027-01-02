use rune::{App, AppSpec, Color, Cx, El, Pixels, TextStyle, el, row, text};

#[cfg(target_os = "android")]
mod android;
mod edit;

const TOOLS: [&str; 4] = ["HDMI 1", "HDMI 2", "Apps", "Settings"];

struct Pin {
    pkg: String,
    removable: bool,
    label: String,
    banner: Option<Pixels>,
}

#[derive(Default)]
struct Home {
    selected: usize,
    pressed: Option<std::time::Instant>,
    edit: Option<edit::Edit>,
    wallpaper: Option<Pixels>,
    pins: Vec<Pin>,
    date: String,
    time: String,
}

impl Home {
    fn tile_key(&self, index: usize) -> String {
        if index < TOOLS.len() {
            format!("tile{index}")
        } else {
            self.pins[index - TOOLS.len()].pkg.clone()
        }
    }
}

fn button(home: &Home, index: usize, label: &str) -> El {
    row()
        .key(home.tile_key(index))
        .role("button")
        .label(label)
        .focusable(true)
        .no_focus_ring()
        .center()
        .shadow(3., 12., Color::BLACK.alpha(0.13))
        .on_focus_change(move |home: &mut Home, focused, tx| {
            if focused && home.edit.is_none() && index < TOOLS.len() + home.pins.len() {
                home.pressed = None;
                home.selected = index;
                if index >= TOOLS.len() {
                    tx.scroll_into_view(home.tile_key(index));
                }
            }
        })
        .on_press(move |home: &mut Home| {
            if home.edit.is_some() {
                return;
            }
            #[cfg(target_os = "android")]
            android::launch(index);
        })
}

fn icon(index: usize, ink: Color, surface: Color) -> El {
    let mut icon = el().size(24., 24.);
    match index {
        0 | 1 => icon
            .child(
                el().absolute(1., 2.)
                    .size(22., 16.)
                    .border(2., ink)
                    .radius(3.)
                    .center()
                    .child(
                        text((index + 1).to_string())
                            .font(TextStyle::new(10., 800.))
                            .color(ink),
                    ),
            )
            .child(el().absolute(11., 18.).size(2., 3.).fill(ink))
            .child(el().absolute(7., 20.).size(10., 2.).radius(1.).fill(ink)),
        2 => {
            for x in [2., 13.] {
                for y in [2., 13.] {
                    icon = icon.child(
                        el().absolute(x, y)
                            .size(9., 9.)
                            .border(1.8, ink)
                            .radius(2.5),
                    );
                }
            }
            icon
        }
        _ => {
            for i in 0..4 {
                icon = icon.child(
                    el().absolute(10.5, 0.)
                        .size(3., 24.)
                        .radius(1.5)
                        .fill(ink)
                        .rotate(i as f32 * std::f32::consts::FRAC_PI_4),
                );
            }
            icon.child(
                el().absolute(3., 3.)
                    .size(18., 18.)
                    .radius(9.)
                    .fill(ink)
                    .center()
                    .child(el().size(8., 8.).radius(4.).fill(surface)),
            )
        }
    }
}

fn view(home: &Home, cx: &mut Cx<Home>) -> El {
    cx.press_on_return();
    let (w, h) = cx.window_size();
    let mut screen = el()
        .size(1280., 720.)
        .directional_focus()
        .on_key_preview(Home::key)
        .on_key_up(Home::release)
        .fill(Color::srgb(0x09090b));
    if let Some(wall) = &home.wallpaper {
        screen = screen.pixels(wall);
    }
    let clock = |value: &str, size, color| {
        text(value.to_owned())
            .font(TextStyle::new(size, 600.).tracking(-0.6))
            .color(Color::srgb(color))
            .text_shadow(0., 2., 7., Color::BLACK.alpha(0.47))
    };
    screen = screen.child(
        row()
            .absolute(72., 49.)
            .size(1136., 34.)
            .center_y()
            .justify_end()
            .gap(22.)
            .child(clock(&home.date, 19., 0xececf0))
            .child(clock(&home.time, 25., 0xfafafa)),
    );
    let (tile_w, tile_h, gap) = if home.pins.len() >= 5 {
        (208., 124., 24.)
    } else {
        (243., 145., 23.)
    };
    let mut apps = row().center_y().gap(gap);
    let mut tools = row().absolute(0., 578.5).size(1280., 52.).center().gap(14.);
    let labels = TOOLS
        .into_iter()
        .chain(home.pins.iter().map(|pin| pin.label.as_str()));
    for (i, label) in labels.enumerate() {
        let selected = i == home.selected;
        let ink = Color::srgb(if selected { 0x09090b } else { 0xeeeef1 });
        let surface = Color::srgb(if selected { 0xfafafa } else { 0x1c1924 });
        let mut tile = button(home, i, label).fill(surface);
        if home.edit.is_some() && !selected {
            tile = tile.opacity(0.54);
        }
        if selected {
            tile = tile.autofocus();
        }
        if !selected {
            tile = tile.border(1., Color::srgb(0x323236));
        }
        if i >= TOOLS.len() {
            tile = tile.size(tile_w, tile_h).min_w(tile_w).radius(21.);
            if selected {
                tile = tile.scale(1.065).paint_order(1);
            }
            tile = match &home.pins[i - TOOLS.len()].banner {
                Some(banner) => {
                    let inset = if selected { 5. } else { 1. };
                    tile.child(
                        el().size(tile_w - 2. * inset, tile_h - 2. * inset)
                            .radius(21. - inset)
                            .pixels(banner),
                    )
                }
                None => tile.child(
                    text(label.to_owned())
                        .font(TextStyle::new(32., 700.))
                        .color(ink),
                ),
            };
            apps = apps.child(tile);
        } else {
            tools = tools.child(
                tile.size([142., 146., 129., 160.][i], 52.)
                    .radius(26.)
                    .gap(11.)
                    .child(icon(i, ink, surface))
                    .child(
                        text(label.to_owned())
                            .font(TextStyle::new(20., 600.).tracking(-0.5))
                            .color(ink),
                    ),
            );
        }
    }
    let viewport = row().absolute(56., 372.).size(1168., 190.).center_y();
    let apps = if home.pins.len() > 5 {
        viewport.scroll_x().scroll_margin(16.).child(apps.px(16.))
    } else {
        viewport.center().child(apps)
    };
    let scale = (w / 1280.).min(h / 720.);
    let mut root = el().w_full().h_full().fill(Color::BLACK).child(
        screen
            .absolute((w - 1280.) / 2., (h - 720.) / 2.)
            .scale(scale)
            .child(apps)
            .child(tools),
    );
    if let Some(menu) = home.menu() {
        root = root.child(menu);
    }
    root
}

pub fn start() {
    let mut spec = AppSpec::new("nako launcher", (1280., 720.), Home::default, view);
    spec.poll = Some(Home::poll_hold);
    let app = App::new(spec);
    #[cfg(target_os = "android")]
    android::connect(app.handle());
    app.run();
}

rune::android_main!(start);
