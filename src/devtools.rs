//! Desktop-only developer tools: screenshots, the autoplay bot, and WAV / icon / sprite-sheet export.
use crate::art::assets;
#[allow(unused_imports)]
use crate::art::chars as art_chars;
use crate::content::music;
use crate::engine::gfx::*;
use crate::engine::audio;
use crate::game::*;
#[allow(unused_imports)]
use crate::game::{battle, menus, party};
use macroquad::prelude::*;
use crate::app::*;

fn save_png(rt: &RenderTarget, path: &str) {
    set_default_camera(); // flush pending draw calls into the render target
    let img = rt.texture.get_texture_data();
    // render-target data comes out bottom-up; flip rows
    let (w, h) = (img.width as usize, img.height as usize);
    let mut flipped = img.bytes.clone();
    for y in 0..h {
        let src = &img.bytes[(h - 1 - y) * w * 4..(h - y) * w * 4];
        flipped[y * w * 4..(y + 1) * w * 4].copy_from_slice(src);
    }
    for px in flipped.chunks_mut(4) {
        px[3] = 255;
    }
    let out = Image { bytes: flipped, width: img.width, height: img.height };
    out.export_png(path);
}

/// Debug: `--shot out.png <map> <tx> <ty> [wide] [battle=<formation>] [members=a,b]`
async fn screenshot_mode(args: Vec<String>) {
    let out = args.get(2).cloned().unwrap_or("shot.png".into());
    let map = args.get(3).cloned().unwrap_or("saltmere".into());
    let tx: i32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(10);
    let ty: i32 = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(10);
    let wide = args.iter().any(|a| a == "wide");
    set_wide(wide);
    let rt = make_rt();
    let assets = assets::Assets::new();
    let mut audio = audio::Audio::empty();
    audio.enabled = false;
    let mut g = Game::new(assets, audio, Settings { wide, music: 0.0, sfx: 0.0, fullscreen: false, pad_labels: 0, lang: String::new() });
    if map == "title" {
        g.mode = Mode::Title(menus::TitleState::new());
    } else {
        g.mode = Mode::Field;
        for a in &args {
            if let Some(m) = a.strip_prefix("members=") {
                for id in m.split(',') {
                    g.party.join(id);
                }
            }
            if let Some(l) = a.strip_prefix("level=") {
                let l: u32 = l.parse().unwrap_or(1);
                for m in &mut g.party.members {
                    *m = party::Member::new(&m.id.clone(), l);
                }
            }
            if let Some(f) = a.strip_prefix("flags=") {
                for fl in f.split(',') {
                    g.party.flags.insert(fl.to_string());
                }
            }
        }
        g.party.flags.insert("intro_done".into());
        let ids: Vec<String> = g.party.members.iter().skip(1).map(|m| m.id.clone()).collect();
        g.followers = ids.iter().map(|id| Actor::new(id, id, 0, 0, 0)).collect();
        g.load_map(&map, tx, ty, 0, false);
        // walk a little so followers spread out
        for k in 0..40 {
            g.trail.push_back((g.player.x, g.player.y + k as f32 * 1.0, 0));
        }
    }
    let battle = args.iter().find_map(|a| a.strip_prefix("battle=").map(|s| s.to_string()));
    let frames = args.iter().find_map(|a| a.strip_prefix("frames=").and_then(|s| s.parse::<usize>().ok())).unwrap_or(30);
    let bmenu = args.iter().find_map(|a| a.strip_prefix("bmenu=")).map(|s| s.to_string());
    if let Some(b) = &battle {
        let pos: Vec<(f32, f32)> = std::iter::once((g.player.x, g.player.y)).chain(g.followers.iter().map(|f| (f.x, f.y))).collect();
        let _ = &pos;
        let boss = args.iter().any(|a| a == "boss");
        g.begin_battle(b, (g.player.x + 60.0, g.player.y - 30.0), boss, false);
        if let Some(bt) = &mut g.battle {
            bt.help = args.iter().any(|a| a == "bhelp");
        }
    }
    // `lang=de` etc.: show the game in that language
    if let Some(l) = args.iter().find_map(|a| a.strip_prefix("lang=")) {
        g.settings.lang = crate::i18n::set(l).to_string();
    }
    // `device=pad|ps|nin|touch|kb`: which control scheme the prompts name
    if let Some(d) = args.iter().find_map(|a| a.strip_prefix("device=")) {
        use crate::engine::{input::Device, pad::PadKind};
        g.inp.device = match d {
            "pad" => Device::Pad(PadKind::Xbox),
            "ps" => Device::Pad(PadKind::PlayStation),
            "nin" => Device::Pad(PadKind::Nintendo),
            "touch" => Device::Touch,
            _ => Device::Keyboard,
        };
    }
    if let Some(d) = args.iter().find_map(|a| a.strip_prefix("dialog=")) {
        let d = d.to_string();
        g.open_dialog("Izzy", Box::leak(d.into_boxed_str()), None);
    }
    // `touch`: phone-shaped window with the on-screen controls; also writes <out>.window.png
    let touch = args.iter().any(|a| a == "touch");
    if touch {
        g.touch.enabled = true;
        // `win=WxH` picks the window size (default 1200x540)
        let (ww, wh) = args.iter().find_map(|a| a.strip_prefix("win=")).and_then(|v| v.split_once('x')).and_then(|(w, h)| Some((w.parse::<f32>().ok()?, h.parse::<f32>().ok()?))).unwrap_or((1200.0, 540.0));
        request_new_screen_size(ww, wh);
    }
    for _ in 0..frames {
        g.update(1.0 / 60.0);
        draw_frame(&g, &rt);
        blit_to_window(&rt);
        g.touch.draw();
        next_frame().await;
    }
    if let (Some(which), Some(b)) = (&bmenu, g.battle.as_mut()) {
        if which == "triple" {
            g.party.flags.insert(crate::content::data::TRIPLE_FLAG.to_string());
        }
        b.debug_menu(if which == "triple" { "techs" } else { which }, &g.party);
        b.auto = false;
    }
    if bmenu.is_some() && g.battle.as_ref().is_some_and(|b| b.help) {
        g.update(1.0 / 60.0); // refresh the help line for the menu just opened
    }
    if args.iter().any(|a| a == "menu") {
        g.can_save_here = true;
        g.mode = Mode::Menu(menus::MenuState::new());
    }
    // `save` / `load`: the save slots
    if let Some(a) = args.iter().find(|a| matches!(a.as_str(), "save" | "load")) {
        g.mode = Mode::SaveLoad(menus::SaveState::new(a == "save"));
    }
    // `hint=talk|run|menu`: show a field button prompt
    if let Some(h) = args.iter().find_map(|a| a.strip_prefix("hint=")) {
        use crate::game::hints::Prompt;
        g.hints.shown = Some((match h { "run" => Prompt::Run, "menu" => Prompt::Menu, _ => Prompt::Act("Talk") }, 1.0));
    }
    // `unlock`: the full-game screen (run with TOE_LOCKED=1, or TOE_LOCKED=nostore)
    if args.iter().any(|a| a == "unlock") {
        g.mode = Mode::Unlock(crate::game::unlock::UnlockState::new(std::rc::Rc::new(vec![]), std::rc::Rc::new(vec![])));
        for _ in 0..60 {
            g.update(1.0 / 60.0);
        }
    }
    if args.iter().any(|a| a == "options") {
        let mut st = menus::MenuState::new();
        st.sub = menus::Sub::Options(4);
        g.mode = Mode::Menu(st);
    }
    if args.iter().any(|a| a == "controls") {
        let mut st = menus::MenuState::new();
        st.sub = menus::Sub::Options(104);
        g.mode = Mode::Menu(st);
    }
    if args.iter().any(|a| a == "journal") {
        let mut st = menus::MenuState::new();
        st.cur = 3;
        st.sub = menus::Sub::Journal(0);
        g.mode = Mode::Menu(st);
    }
    draw_frame(&g, &rt);
    save_png(&rt, &out);
    if let Some(n) = args.iter().find_map(|a| a.strip_prefix("upscale=")).and_then(|v| v.parse::<usize>().ok()) {
        // store screenshots: crisp nearest-neighbour upscale (e.g. 320x180 x6 = 1920x1080)
        draw_frame(&g, &rt);
        let (b, w, h) = read_rt(&rt);
        Image { bytes: upscale(&b, w, h, n), width: (w * n) as u16, height: (h * n) as u16 }.export_png(&out.replace(".png", &format!("@{}x.png", n)));
    }
    blit_with(&rt, g.fxa.opaque.as_ref());
    g.touch.draw();
    let win = get_screen_data();
    if touch {
        // window readback is already top-down
        let mut b = win.bytes.clone();
        for px in b.chunks_mut(4) {
            px[3] = 255;
        }
        Image { bytes: b, width: win.width, height: win.height }.export_png(&format!("{}.window.png", out.trim_end_matches(".png")));
    }
    let lum: f64 = win.bytes.chunks(4).map(|p| (p[0] as f64 + p[1] as f64 + p[2] as f64) / 3.0).sum::<f64>() / (win.bytes.len() / 4) as f64;
    let rti = rt.texture.get_texture_data();
    let lum_rt: f64 = rti.bytes.chunks(4).map(|p| (p[0] as f64 + p[1] as f64 + p[2] as f64) / 3.0).sum::<f64>() / (rti.bytes.len() / 4) as f64;
    println!("window luminance {:.1} (incl. borders) / frame luminance {:.1}", lum, lum_rt);
    next_frame().await;
}

/// Autoplay helper: set the party to a realistic level and gear for a stage (wren, izzy, sela order).
fn gear(g: &mut Game, level: u32, weapons: [&str; 3], armors: [&str; 3]) {
    for m in &mut g.party.members {
        let id = m.id.clone();
        let acc = m.acc.clone();
        *m = party::Member::new(&id, level);
        let k = match id.as_str() {
            "wren" => 0,
            "izzy" => 1,
            _ => 2,
        };
        m.weapon = weapons[k].into();
        m.armor = armors[k].into();
        m.acc = acc;
    }
}

/// Debug: `--autoplay <outdir> [wide]` drives Chapters 1-4 end-to-end with auto-confirm and saves screenshots.
async fn autoplay_mode(args: Vec<String>) {
    let dir = args.get(2).cloned().unwrap_or("autoplay".into());
    let _ = std::fs::create_dir_all(&dir);
    let wide = args.iter().any(|a| a == "wide");
    set_wide(wide);
    let rt = make_rt();
    let assets = assets::Assets::new();
    let mut audio = audio::Audio::empty();
    audio.enabled = false;
    let mut g = Game::new(assets, audio, Settings { wide, music: 0.0, sfx: 0.0, fullscreen: false, pad_labels: 0, lang: String::new() });
    g.auto = true;
    g.start_new_game();
    // (stage name, setup, done-condition)
    type Setup = fn(&mut Game);
    type Done = fn(&Game) -> bool;
    let stages: Vec<(&str, Setup, Done)> = vec![
        ("intro", |_g| {}, |g| g.party.flag("intro_done") && !g.busy()),
        ("izzy", |g| { g.load_map("saltmere", 38, 13, 3, true); g.queue_script("izzy_town"); }, |g| g.party.flag("talked_izzy") && !g.busy()),
        ("raising", |g| g.queue_script("mayor"), |g| g.map_id == "tide_shrine" && g.party.flag("met_sela") && !g.busy()),
        ("oldmere", |g| g.load_map("old_mere", 17, 1, 0, true), |g| g.party.flag("heard_of_caves") && !g.busy()),
        ("elder", |g| { g.load_map("oldmere_house", 7, 5, 1, true); g.queue_script("elder"); }, |g| g.party.flag("elder_talked") && !g.busy()),
        ("kelpwood", |g| { g.load_map("kelpwood", 18, 9, 1, true); g.queue_script("wrench"); }, |g| g.party.flag("found_wrench") && !g.busy()),
        ("caves", |g| {
            g.load_map("reef_caves_1", 1, 14, 3, true);
            // realistic: ~L8 with Old Mere shop gear
            for m in &mut g.party.members { let id = m.id.clone(); *m = party::Member::new(&id, 8); }
            g.party.members[0].weapon = "coralpike".into();
            g.party.members[0].armor = "sharkmail".into();
            g.party.members[1].weapon = "coralrod".into();
            g.party.members[1].armor = "coat".into();
            g.party.add_item("tonic", 6);
            g.party.add_item("hitonic", 2);
        }, |g| g.party.flag("kelpwood_done") && !g.busy()),
        ("hask", |g| { g.load_map("reef_caves_2", 12, 11, 1, true); g.queue_script("hask_scene"); }, |g| g.party.flag("hask_defeated") && g.party.has("izzy") && !g.busy() && g.battle.is_none()),
        ("sanctum", |g| { g.load_map("bell_sanctum", 14, 23, 1, true); g.queue_script("orin"); }, |g| g.party.flag("orin_talked") && !g.busy()),
        ("gorrak", |g| {
            // realistic: ~L10 after Hask + sanctum fights
            for m in &mut g.party.members { let id = m.id.clone(); let (w, a) = (m.weapon.clone(), m.armor.clone()); *m = party::Member::new(&id, 10); m.weapon = w; m.armor = a; }
            g.party.add_item("hitonic", 3);
            g.queue_script("gorrak_scene");
        }, |g| g.party.flag("chapter1_clear")),
        // ---------------------------------------------------------------- chapter 2
        ("ch2_arrive", |_g| {}, |g| g.map_id == "ember_shore" && g.party.flag("ch2_started") && !g.busy()),
        // era travel from a save lantern: Cinderfall (88) -> Old Mere (606) -> back
        ("travel_606", |g| { g.load_map("emberhold_isle", 14, 15, 0, true); g.mode = Mode::Travel(0); }, |g| g.map_id == "old_mere" && !g.busy()),
        ("travel_88", |g| { g.mode = Mode::Travel(1); }, |g| g.map_id == "cinderfall" && !g.busy()),
        ("kael", |g| { g.load_map("cinderfall_hall", 9, 8, 1, true); g.queue_script("kael"); }, |g| g.party.flag("kael_quest") && !g.busy()),
        ("cinderjaw", |g| {
            gear(g, 14, ["obsidianhook", "emberrepeater", "emberrod"], ["slagplate", "slagplate", "emberrobe"]);
            g.party.add_item("hitonic", 4);
            g.load_map("ashen_wastes", 28, 12, 3, true);
            g.queue_script("cinderjaw_scene");
        }, |g| g.party.flag("cinderjaw_defeated") && !g.busy() && g.battle.is_none()),
        // side quest: the Glass Grotto
        ("hilde", |g| { g.load_map("cinderfall", 8, 22, 1, true); g.queue_script("hilde"); }, |g| g.party.flag("grotto_quest") && !g.busy()),
        ("matriarch", |g| {
            gear(g, 16, ["obsidianhook", "emberrepeater", "emberrod"], ["slagplate", "slagplate", "emberrobe"]);
            g.party.add_item("hitonic", 4);
            g.load_map("glass_grotto", 32, 13, 3, true);
            g.queue_script("matriarch_scene");
        }, |g| g.party.flag("sigrun_saved") && !g.busy() && g.battle.is_none()),
        ("hilde_thanks", |g| { g.load_map("cinderfall", 8, 22, 1, true); g.queue_script("hilde"); }, |g| g.party.flag("sigrun_thanked") && !g.busy()),
        ("pyraxis", |g| {
            gear(g, 17, ["obsidianhook", "emberrepeater", "emberrod"], ["slagplate", "slagplate", "emberrobe"]);
            g.party.add_item("hitonic", 4);
            g.party.add_item("tidewater", 2);
            g.load_map("ember_crucible", 15, 15, 1, true);
            g.queue_script("pyraxis_scene");
        }, |g| g.map_id == "frozen_bay" && g.party.flag("ch3_started") && !g.busy()),
        // ---------------------------------------------------------------- chapter 3
        ("ilse", |g| { g.load_map("rimehaven_lab", 8, 7, 1, true); g.queue_script("ilse"); }, |g| g.party.flag("ilse_quest") && !g.busy()),
        // side quest: the frozen lighthouse
        ("gerta", |g| { g.load_map("rimehaven", 6, 25, 1, true); g.queue_script("rime_c"); }, |g| g.party.flag("lamp_quest") && !g.busy()),
        ("specter", |g| {
            gear(g, 22, ["frostbrand", "arcrifle", "aurorastaff"], ["furmail", "furmail", "rimecoat"]);
            g.party.add_item("megatonic", 3);
            g.load_map("frozen_lighthouse", 9, 9, 1, true);
            g.queue_script("specter_scene");
        }, |g| g.party.flag("specter_defeated") && !g.busy() && g.battle.is_none()),
        ("frostwarden", |g| {
            gear(g, 20, ["frostbrand", "arcrifle", "aurorastaff"], ["furmail", "furmail", "rimecoat"]);
            g.party.add_item("megatonic", 3);
            g.load_map("glacier_pass", 42, 8, 3, true);
            g.queue_script("frostwarden_scene");
        }, |g| g.party.flag("frostwarden_defeated") && !g.busy() && g.battle.is_none()),
        ("bellheart", |g| {
            g.load_map("clockwork_vault", 40, 7, 1, true);
            g.queue_script("vesper_journal");
            g.queue_script("bellheart_scene");
        }, |g| g.party.flag("ilse_ready") && !g.busy()),
        ("colossus", |g| {
            gear(g, 23, ["frostbrand", "arcrifle", "aurorastaff"], ["furmail", "furmail", "rimecoat"]);
            g.party.add_item("megatonic", 4);
            g.party.add_item("tidewater", 3);
            g.load_map("frost_belfry", 14, 13, 1, true);
            g.queue_script("colossus_scene");
        }, |g| g.map_id == "hollow_shore" && g.party.flag("ch4_started") && !g.busy()),
        // ---------------------------------------------------------------- chapter 4
        ("odile_echo", |g| { g.load_map("hollow_shore", 16, 7, 1, true); g.queue_script("odile_echo"); }, |g| g.party.flag("odile_echo_talked") && !g.busy()),
        ("hall_of_bells", |g| { g.load_map("echo_halls", 26, 15, 1, true); g.queue_script("hall_of_bells"); }, |g| g.party.flag("triple_tech") && !g.busy()),
        // optional superboss + lost moments
        ("echo_gorrak", |g| {
            gear(g, 34, ["dawnlance", "tidecannon", "dawnrod"], ["echoplate", "dawnweave", "dawnweave"]);
            g.party.add_item("megatonic", 6);
            g.party.add_item("lifeember", 3);
            g.party.add_item("tidewater", 4);
            g.load_map("memory_garden", 24, 15, 3, true);
            g.queue_script("echo_gorrak_scene");
        }, |g| g.party.flag("echo_gorrak_defeated") && !g.busy() && g.battle.is_none()),
        ("moments", |g| {
            for it in ["moment_name", "moment_boat", "moment_song"] {
                g.party.add_item(it, 1);
            }
            g.load_map("hollow_shore", 22, 15, 1, true);
            g.queue_script("echo_a");
            g.queue_script("echo_b");
            g.queue_script("echo_c");
        }, |g| g.party.flag("echo_c_home") && g.party.flag("echo_a_home") && !g.busy()),
        ("finale", |g| {
            gear(g, 30, ["dawnlance", "tidecannon", "dawnrod"], ["echoplate", "dawnweave", "dawnweave"]);
            g.party.add_item("megatonic", 6);
            g.party.add_item("tidewater", 4);
            g.party.add_item("lifeember", 3);
            g.load_map("dawn_bell", 14, 15, 1, true);
            g.queue_script("final_scene");
        }, |g| matches!(g.mode, Mode::Credits(_))),
    ];
    let mut frame: u64 = 0;
    for (name, setup, done) in stages {
        setup(&mut g);
        let mut t = 0.0f32;
        let mut shots = 0;
        let ok = loop {
            g.update(1.0 / 60.0);
            frame += 1;
            t += 1.0 / 60.0;
            if matches!(g.mode, Mode::GameOver(_)) {
                break false;
            }
            if done(&g) {
                break true;
            }
            if t > 600.0 {
                break false;
            }
            if frame % 600 == 0 && std::env::var_os("TOE_BATTLE_LOG").is_some() {
                if let Some(b) = &g.battle {
                    let line: Vec<String> = b.units.iter().map(|u| format!("{}:{}/{}{}", u.id, u.hp, u.max_hp, if u.alive { "" } else { "x" })).collect();
                    println!("    t={:.0} {}", t, line.join(" "));
                }
            }
            if frame % 360 == 0 && shots < 12 {
                draw_frame(&g, &rt);
                save_png(&rt, &format!("{}/{}_{:02}.png", dir, name, shots));
                shots += 1;
            }
            if frame % 30 == 0 {
                draw_frame(&g, &rt);
                blit_to_window(&rt);
                next_frame().await;
            }
        };
        draw_frame(&g, &rt);
        save_png(&rt, &format!("{}/{}_end.png", dir, name));
        println!("STAGE {:10} {}  t={:.1}s map={} busy={} battle={} levels={:?}", name, if ok { "OK" } else { "FAILED" }, t, g.map_id, g.busy(), g.battle.is_some(), g.party.members.iter().map(|m| m.level).collect::<Vec<_>>());
        if !ok {
            println!("  debug: {}", g.debug_state());
            break;
        }
    }
}

fn wav_mode(dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    let t0 = std::time::Instant::now();
    for s in music::songs() {
        let t = std::time::Instant::now();
        let samples = audio::render_song(&s);
        let peak = samples.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        let rms = (samples.iter().map(|x| x * x).sum::<f32>() / samples.len() as f32).sqrt();
        let clip = samples.iter().filter(|x| x.abs() > 0.89).count();
        std::fs::write(format!("{}/{}.wav", dir, s.name), audio::to_wav(&samples)).unwrap();
        println!("{:11} {:6.1}s  peak {:.2} rms {:.3} clipped {:6}  render {:?}", s.name, samples.len() as f32 / audio::SR, peak, rms, clip, t.elapsed());
    }
    for (n, sm) in audio::make_sfx() {
        std::fs::write(format!("{}/sfx_{}.wav", dir, n), audio::to_wav(&sm)).unwrap();
    }
    println!("total {:?}", t0.elapsed());
}

/// Render the 1024x1024 app icon (pixel art at 64x64, scaled 16x).
fn icon_mode(path: &str) {
    let mut c = Canvas::new(64, 64);
    let (cx, cy) = (32.0f32, 29.0f32);
    let horizon = 39;
    let tile = |x: i32, y: i32| -> bool {
        let (dx, dy) = ((x as f32 - 31.5).abs() - 24.0, (y as f32 - 31.5).abs() - 24.0);
        dx.max(0.0).hypot(dy.max(0.0)) <= 7.5
    };
    // sky: banded dusk gradient (indigo -> magenta -> amber at the horizon), ordered-dither between bands
    let sky = [hex("#150f3c"), hex("#2a1a64"), hex("#47227a"), hex("#7a2f86"), hex("#b0408a"), hex("#dc5c86"), hex("#f48a78"), hex("#ffb878")];
    let bayer = [[0.0, 0.5], [0.75, 0.25]];
    for y in 0..64 {
        for x in 0..64 {
            if !tile(x, y) {
                continue;
            }
            if y < horizon {
                let k = (y as f32 / horizon as f32).powf(1.15) * (sky.len() - 1) as f32;
                let i = k.floor() as usize;
                let f = k - i as f32;
                let pick = if f > bayer[(y & 1) as usize][(x & 1) as usize] * 0.9 + 0.05 { i + 1 } else { i };
                c.set(x, y, sky[pick.min(sky.len() - 1)]);
            } else {
                let k = (y - horizon) as f32 / (64 - horizon) as f32;
                c.set(x, y, mix(hex("#1f6a9a"), hex("#0a1240"), k.powf(0.8)));
            }
        }
    }
    // stars
    for &(sx, sy, br) in &[(14, 11, 1.0), (22, 9, 0.6), (45, 10, 0.8), (51, 16, 1.0), (11, 19, 0.6), (54, 24, 0.5), (18, 14, 0.5), (40, 8, 0.6)] {
        c.set(sx, sy, Color::new(1.0, 0.97, 0.85, br));
    }
    // radiant halo behind the bell: stepped glow rings + rays
    for y in 0..horizon {
        for x in 0..64 {
            if !tile(x, y) {
                continue;
            }
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let d = dx.hypot(dy);
            let ang = dy.atan2(dx);
            let ring = if d < 17.0 { 0.38 } else if d < 21.0 { 0.24 } else if d < 27.0 { 0.12 } else { 0.0 };
            let ray = if d >= 15.0 && ((ang * 6.0 / std::f32::consts::PI * 1.0).floor() as i32).rem_euclid(2) == 0 && d < 30.0 { 0.08 } else { 0.0 };
            if ring + ray > 0.0 {
                c.set(x, y, Color::new(1.0, 0.86, 0.5, ring + ray));
            }
        }
    }
    // sun-glint on the water
    for i in 0..9 {
        let y = horizon + 1 + i * 2;
        let w = 14 - i;
        let a = 0.5 - i as f32 * 0.045;
        c.rect(32 - w + (i * 5) % 4 - 1, y, w * 2 - (i * 3) % 5, 1, Color::new(1.0, 0.85, 0.55, a.max(0.1)));
    }
    c.rect(4, horizon, 56, 1, Color::new(1.0, 0.82, 0.55, 0.85));
    // lighthouse silhouette (left horizon) with its own tiny beam
    for y in 26..horizon + 1 {
        let w = 1 + (y - 26) / 7;
        for x in 9 - w..=9 + w {
            c.set(x, y, if (y / 3) % 2 == 0 { hex("#2a1840") } else { hex("#3a2050") });
        }
    }
    c.rect(7, 23, 5, 3, hex("#ffe070"));
    c.rect(6, 21, 7, 2, hex("#2a1840"));
    c.rect(6, 26, 7, 1, hex("#1a0e2c"));
    c.ellipse(9.0, 41.0, 8.0, 3.0, hex("#120a24"));
    for i in 0..10 {
        for k in -(i / 4)..=(i / 4) {
            c.set(12 + i, 24 + k, Color::new(1.0, 0.95, 0.6, 0.22));
        }
    }
    // the Bell: golden, rising out of the sea
    let widths = [6, 8, 9, 10, 10, 11, 11, 11, 11, 11, 11, 11, 11, 12, 12, 13, 14, 15, 16, 17, 17, 17];
    let top = 13;
    for (r, &hw) in widths.iter().enumerate() {
        let y = top + r as i32;
        if y >= horizon + 9 {
            break;
        }
        for x in 32 - hw..32 + hw {
            let t = (x as f32 + 0.5 - 32.0) / hw as f32;
            let col = if t < -0.62 { hex("#fff4b0") } else if t < -0.25 { hex("#ffd24a") } else if t < 0.35 { hex("#e8a02a") } else if t < 0.7 { hex("#b8661c") } else { hex("#7a3a18") };
            c.set(x, y, col);
        }
    }
    // engraved wave band + rim
    for x in 32 - 11..32 + 11 {
        let y = top + 9 + ((x / 2) % 2);
        c.set(x, y, hex("#7a3a18"));
    }
    c.rect(32 - 18, top + 20, 36, 2, hex("#ffe070"));
    c.rect(32 - 18, top + 22, 36, 2, hex("#c07a20"));
    c.rect(32 - 18, top + 24, 36, 1, hex("#7a3a18"));
    // crown loop
    c.rect(29, top - 4, 7, 1, hex("#ffe070"));
    c.rect(28, top - 3, 1, 4, hex("#e8a02a"));
    c.rect(36, top - 3, 1, 4, hex("#b8661c"));
    c.rect(29, top - 3, 7, 1, hex("#ffd24a"));
    c.rect(30, top - 2, 5, 2, hex("#150f3c"));
    // sparkle on the bell
    c.set(26, top + 5, Color::new(1.0, 1.0, 1.0, 1.0));
    c.set(25, top + 5, Color::new(1.0, 1.0, 0.9, 0.6));
    c.set(27, top + 5, Color::new(1.0, 1.0, 0.9, 0.6));
    c.set(26, top + 4, Color::new(1.0, 1.0, 0.9, 0.6));
    c.set(26, top + 6, Color::new(1.0, 1.0, 0.9, 0.6));
    // water over the bell's foot: ripples
    let wl = horizon;
    for (i, &(rx, ry, a)) in [(21.0f32, 3.5f32, 0.6f32), (17.0, 2.5, 0.45)].iter().enumerate() {
        for y in 0..64 {
            for x in 0..64 {
                let (dx, dy) = ((x as f32 + 0.5 - 32.0) / rx, (y as f32 + 0.5 - (wl as f32 + 1.0 + i as f32 * 3.0)) / ry);
                let d = dx * dx + dy * dy;
                if d < 1.0 && d > 0.62 && tile(x, y) {
                    c.set(x, y, Color::new(0.9, 0.97, 1.0, a));
                }
            }
        }
    }
    // reflection of the bell (dim, wavy)
    for r in 0..8 {
        let y = wl + 7 + r;
        let hw = 12 - r;
        let off = if r % 2 == 0 { 1 } else { -1 };
        c.rect(32 - hw + off, y, hw * 2, 1, Color::new(0.95, 0.65, 0.2, 0.28 - r as f32 * 0.025));
    }
    // foam sparkles
    for &(fx, fy) in &[(12, 46), (50, 44), (20, 52), (44, 50), (28, 55), (38, 56)] {
        c.rect(fx, fy, 3, 1, Color::new(0.85, 0.95, 1.0, 0.35));
    }
    c.outline(hex("#0a0820"));
    // upscale 16x
    let mut big = vec![0u8; 1024 * 1024 * 4];
    for y in 0..1024 {
        for x in 0..1024 {
            let p = c.get((x / 16) as i32, (y / 16) as i32);
            let i = (y * 1024 + x) * 4;
            big[i..i + 4].copy_from_slice(&p);
        }
    }
    // macroquad's export flips rows; pre-flip
    let mut flipped = big.clone();
    for y in 0..1024 {
        flipped[y * 4096..(y + 1) * 4096].copy_from_slice(&big[(1023 - y) * 4096..(1024 - y) * 4096]);
    }
    Image { bytes: flipped, width: 1024, height: 1024 }.export_png(path);
}

/// Dev tool: `--sheets out.png look1 look2 ...` exports character sheets (3x) stacked vertically.
fn sheets_mode(args: &[String]) {
    let out = args.first().map(|s| s.as_str()).unwrap_or("sheets.png");
    let cs: Vec<Canvas> = args.iter().skip(1).map(|id| art_chars::sheet_canvas(&art_chars::look_for(id))).collect();
    let (w, h) = (cs.iter().map(|c| c.w).max().unwrap_or(1), cs.iter().map(|c| c.h).sum::<usize>().max(1));
    let k = 3;
    let mut bytes = vec![0u8; w * k * h * k * 4];
    let mut oy = 0;
    for c in &cs {
        for y in 0..c.h * k {
            for x in 0..c.w * k {
                let mut px = c.get((x / k) as i32, (y / k) as i32);
                if px[3] == 0 {
                    px = if ((x / 12) + (y / 12)) % 2 == 0 { [70, 80, 90, 255] } else { [90, 100, 110, 255] };
                }
                let i = (((h * k - 1) - (oy * k + y)) * w * k + x) * 4;
                bytes[i..i + 4].copy_from_slice(&px);
            }
        }
        oy += c.h;
    }
    Image { bytes, width: (w * k) as u16, height: (h * k) as u16 }.export_png(out);
}

/// Nearest-neighbour upscale of RGBA bytes (top-down rows).
fn upscale(bytes: &[u8], w: usize, h: usize, n: usize) -> Vec<u8> {
    let mut out = vec![0u8; w * n * h * n * 4];
    for y in 0..h * n {
        for x in 0..w * n {
            let s = ((y / n) * w + x / n) * 4;
            let d = (y * w * n + x) * 4;
            out[d..d + 4].copy_from_slice(&bytes[s..s + 4]);
        }
    }
    out
}

/// Read the render target as top-down opaque RGBA.
fn read_rt(rt: &RenderTarget) -> (Vec<u8>, usize, usize) {
    set_default_camera();
    let img = rt.texture.get_texture_data();
    let (w, h) = (img.width as usize, img.height as usize);
    let mut b = img.bytes.clone();
    for y in 0..h {
        b[y * w * 4..(y + 1) * w * 4].copy_from_slice(&img.bytes[(h - 1 - y) * w * 4..(h - y) * w * 4]);
    }
    for px in b.chunks_mut(4) {
        px[3] = 255;
    }
    (b, w, h)
}

/// `--store-art <dir>`: Google Play feature graphic (1024x500) built from the title scene + the heroes.
async fn store_art(dir: &str) {
    let _ = std::fs::create_dir_all(dir);
    let assets = assets::Assets::new();
    let mut audio = audio::Audio::empty();
    audio.enabled = false;
    let g = Game::new(assets, audio, Settings { wide: true, music: 0.0, sfx: 0.0, fullscreen: false, pad_labels: 0, lang: String::new() });
    // 1024x500 at 3x pixels -> a 342x167 virtual canvas
    set_virtual_override(Some((342, 167)));
    let rt = render_target(342, 167);
    rt.texture.set_filter(FilterMode::Nearest);
    for _ in 0..2 {
        set_camera(&screen_cam(&rt));
        clear_background(BLACK);
        menus::title_scene(&g, 2.3);
        // the three heroes on the headland, looking out to sea
        let hor = (vh() * 0.55).round();
        for (k, id) in ["sela", "wren", "izzy"].iter().enumerate() {
            let x = vw() * 0.27 + k as f32 * 15.0;
            let y = hor + 3.0 + if k == 1 { 2.0 } else { 0.0 };
            draw_ellipse(x, y, 6.0, 2.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
            g.assets.sheet(id).draw(x, y + 1.0, 0, crate::art::chars::F_STAND, WHITE);
        }
        next_frame().await;
    }
    let (b, w, h) = read_rt(&rt);
    let big = upscale(&b, w, h, 3);
    let (bw, bh) = (w * 3, h * 3);
    let mut out = vec![0u8; 1024 * 500 * 4];
    for y in 0..500 {
        let sy = y.min(bh - 1);
        out[y * 1024 * 4..(y + 1) * 1024 * 4].copy_from_slice(&big[(sy * bw) * 4..(sy * bw + 1024) * 4]);
    }
    Image { bytes: out, width: 1024, height: 500 }.export_png(&format!("{}/feature-graphic.png", dir));
    set_virtual_override(None);
    println!("wrote {}/feature-graphic.png", dir);
}

/// `--unlock-test` (run with TOE_LOCKED=1): Chapter 1 ends on a locked build -> the unlock screen
/// appears -> a (simulated) purchase -> Chapter 2 starts.
async fn unlock_test() {
    let assets = assets::Assets::new();
    let mut audio = audio::Audio::empty();
    audio.enabled = false;
    let mut g = Game::new(assets, audio, Settings { wide: false, music: 0.0, sfx: 0.0, fullscreen: false, pad_labels: 0, lang: String::new() });
    g.mode = Mode::Field;
    for f in ["intro_done", "chapter1_clear"] {
        g.party.flags.insert(f.into());
    }
    g.load_map("ruin_docks", 10, 12, 1, true);
    let rt = make_rt();
    let mut saw_unlock = false;
    let mut bought = false;
    for frame in 0..60 * 40 {
        g.update(1.0 / 60.0);
        if frame % 4 == 0 {
            draw_frame(&g, &rt);
            next_frame().await; // ~real time, so the simulated store's 1 s purchase completes
        }
        if matches!(g.mode, Mode::Unlock(_)) {
            if !saw_unlock {
                println!("frame {frame}: unlock screen shown (map {})", g.map_id);
            }
            saw_unlock = true;
            if !bought && frame % 60 == 0 {
                crate::store::buy();
                bought = true;
                println!("frame {frame}: bought");
            }
        }
        if g.map_id == "ember_shore" {
            println!("frame {frame}: reached ember_shore (Chapter 2). unlocked={}", crate::store::unlocked());
            break;
        }
    }
    println!("RESULT gate: saw_unlock={saw_unlock} map={} unlocked={}", g.map_id, crate::store::unlocked());
}

/// `--pads`: print what the gamepad backend sees for ~6 seconds (press buttons meanwhile).
async fn pads_mode() {
    let mut p = crate::engine::pad::Pads::new();
    p.log = true;
    println!("{}", p.describe());
    println!("press buttons and move the sticks for 15 seconds...");
    for f in 0..900 {
        p.update();
        let s = p.state;
        if s.active || f % 60 == 0 {
            println!("frame {f}: connected={} kind={:?} dir={:?} ok={} back={} menu={} run={}", s.connected, s.kind, s.dir, s.confirm, s.cancel, s.menu, s.run);
        }
        if f % 120 == 0 {
            println!("{}", p.describe());
        }
        next_frame().await;
    }
}

/// Handle `--icon`, `--sheets`, `--wav`, `--autoplay`, `--shot`. Returns true if a tool ran.
pub async fn dispatch(args: &[String]) -> bool {
    let args: Vec<String> = args.to_vec();
    match args.get(1).map(|s| s.as_str()) {
        Some("--icon") => icon_mode(args.get(2).map(|s| s.as_str()).unwrap_or("icon.png")),
        Some("--sheets") => sheets_mode(&args[2..]),
        Some("--wav") => wav_mode(args.get(2).map(|s| s.as_str()).unwrap_or("wav")),
        Some("--autoplay") => autoplay_mode(args).await,
        Some("--shot") => screenshot_mode(args).await,
        Some("--playtest") => crate::game::playtest::run(args).await,
        Some("--pads") => pads_mode().await,
        Some("--unlock-test") => unlock_test().await,
        Some("--store-art") => store_art(args.get(2).map(|s| s.as_str()).unwrap_or("store")).await,
        _ => return false,
    }
    true
}
