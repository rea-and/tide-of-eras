//! Window configuration, frame rendering (virtual SNES-size frame → integer-scaled window) and the main loop.
use crate::art::assets;
#[allow(unused_imports)]
use crate::art::chars as art_chars;
use crate::content::music;
use crate::engine::gfx::*;
use crate::engine::audio;
use crate::game::*;
#[allow(unused_imports)]
use crate::game::{battle, menus, party, save};
use macroquad::prelude::*;

pub fn window_conf() -> Conf {
    Conf {
        window_title: "Tide of Eras".to_owned(),
        window_width: 1024,
        window_height: 896,
        high_dpi: true,
        window_resizable: true,
        // Android: EGL_SAMPLES must be 0 or many devices report no matching config
        sample_count: if crate::platform::MOBILE { 0 } else { 1 },
        fullscreen: crate::platform::MOBILE,
        ..Default::default()
    }
}

pub fn make_rt() -> RenderTarget {
    let rt = render_target(vw() as u32, vh() as u32);
    rt.texture.set_filter(FilterMode::Nearest);
    rt
}

pub fn world_cam(rt: &RenderTarget, cam: Vec2, shake: f32, t: f32) -> Camera2D {
    let sx = if shake > 0.0 { ((t * 90.0).sin() * 2.0).round() } else { 0.0 };
    let sy = if shake > 0.0 { ((t * 73.0).cos() * 1.5).round() } else { 0.0 };
    Camera2D {
        target: vec2((cam.x + sx).round() + vw() / 2.0, (cam.y + sy).round() + vh() / 2.0),
        zoom: vec2(2.0 / vw(), 2.0 / vh()),
        render_target: Some(rt.clone()),
        ..Default::default()
    }
}

pub fn screen_cam(rt: &RenderTarget) -> Camera2D {
    Camera2D { target: vec2(vw() / 2.0, vh() / 2.0), zoom: vec2(2.0 / vw(), 2.0 / vh()), render_target: Some(rt.clone()), ..Default::default() }
}

pub fn draw_frame(g: &Game, rt: &RenderTarget) {
    set_camera(&screen_cam(rt));
    clear_background(BLACK);
    match &g.mode {
        Mode::Title(s) => {
            menus::title_draw(g, s);
            return;
        }
        Mode::Credits(t) => {
            menus::credits_draw(g, *t);
            return;
        }
        Mode::Unlock(s) => {
            crate::game::unlock::unlock_draw(g, s);
            return;
        }
        _ => {}
    }
    if g.world.is_some() {
        set_camera(&world_cam(rt, g.cam, g.shake, g.t));
        g.draw_world();
        set_camera(&screen_cam(rt));
        g.draw_overlay();
    } else {
        fill(0.0, 0.0, vw(), vh(), hex("#0a0c20"));
    }
    match &g.mode {
        Mode::Menu(s) => menus::menu_draw(g, s),
        Mode::Shop(s) => menus::shop_draw(g, s),
        Mode::SaveLoad(s) => menus::saveload_draw(g, s),
        Mode::Travel(c) => menus::travel_draw(g, *c),
        Mode::GameOver(t) => menus::gameover_draw(g, *t),
        _ => {}
    }
}

pub fn blit_to_window(rt: &RenderTarget) {
    blit_with(rt, None);
}

pub fn blit_with(rt: &RenderTarget, mat: Option<&Material>) {
    set_default_camera();
    clear_background(BLACK);
    let (sw, sh) = (screen_width(), screen_height());
    let fit = (sw / vw()).min(sh / vh());
    let scale = if fit >= 1.0 { fit.floor().max(1.0) } else { fit };
    // allow non-integer scaling when integer leaves big borders
    let scale = if fit - scale > 0.5 { fit } else { scale };
    let (w, h) = (vw() * scale, vh() * scale);
    if let Some(m) = mat {
        gl_use_material(m);
    }
    draw_texture_ex(
        &rt.texture,
        ((sw - w) / 2.0).round(),
        ((sh - h) / 2.0).round(),
        WHITE,
        DrawTextureParams { dest_size: Some(vec2(w, h)), flip_y: false, ..Default::default() },
    );
    if mat.is_some() {
        gl_use_default_material();
    }
}

pub async fn load_audio(rt: &RenderTarget, assets: &assets::Assets, enabled: bool) -> audio::Audio {
    let mut a = audio::Audio::empty();
    a.enabled = enabled;
    if !enabled {
        return a;
    }
    let songs = music::songs();
    let sfx = audio::make_sfx();
    // the title theme is rendered now; everything else when it is first needed
    if let Some(s) = songs.first() {
        set_camera(&screen_cam(rt));
        clear_background(hex("#05060f"));
        let f = &assets.font;
        f.draw_center("TIDE OF ERAS", vw() / 2.0, vh() / 2.0 - 20.0, hex("#ffe8a0"));
        f.draw_center("Tuning the bells...", vw() / 2.0, vh() / 2.0 - 4.0, WHITE);
        blit_to_window(rt);
        next_frame().await;
        let wav = audio::to_wav(&audio::render_song(s));
        a.add_song(s.name, &wav).await;
    }
    for (name, samples) in sfx {
        a.add_sfx(name, &samples).await;
    }
    a.start_renderer(songs);
    a
}

/// Notices the app going to the background (Android may end it there without another word).
#[derive(Default)]
struct Lifecycle {
    leaving: bool,
}

impl miniquad::EventHandler for Lifecycle {
    fn update(&mut self) {}
    fn draw(&mut self) {}
    fn window_minimized_event(&mut self) {
        self.leaving = true;
    }
}

pub async fn run(args: &[String]) {
    let settings = save::load_settings();
    set_wide(settings.wide);
    if settings.fullscreen && !crate::platform::MOBILE {
        set_fullscreen(true);
    }
    let mut rt = make_rt();
    let assets = assets::Assets::new();
    let sound = !args.iter().any(|a| a == "--mute");
    let mut audio = load_audio(&rt, &assets, sound).await;
    audio.music_vol = settings.music;
    audio.sfx_vol = settings.sfx;
    let mut g = Game::new(assets, audio, settings);
    g.autosave = true;
    let mut lifecycle = Lifecycle::default();
    let events = macroquad::input::utils::register_input_subscriber();
    if args.iter().any(|a| a == "--touch") || std::env::var_os("TOE_TOUCH").is_some() {
        // desktop testing of the mobile controls: the mouse acts as a finger
        g.touch.enabled = true;
        g.touch.mouse_sim = true;
    }
    loop {
        let dt = get_frame_time().min(1.0 / 20.0);
        g.update(dt);
        macroquad::input::utils::repeat_all_miniquad_input(&mut lifecycle, events);
        if std::mem::take(&mut lifecycle.leaving) {
            g.autosave_now();
        }
        if g.quit {
            if crate::platform::MOBILE {
                crate::platform::exit();
            }
            break;
        }
        if g.rebuild_rt {
            rt = make_rt();
            g.rebuild_rt = false;
            g.snap_camera();
        }
        draw_frame(&g, &rt);
        blit_with(&rt, g.fxa.opaque.as_ref());
        g.touch.draw();
        g.audio.poll_pending().await;
        if crate::platform::MOBILE && g.frame % 600 == 0 {
            macroquad::miniquad::info!("TideOfEras fps {}", get_fps());
        }
        next_frame().await;
    }
}
