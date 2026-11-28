use leptos::prelude::*;

use crate::i18n::use_translations;

/// Canvas-based cyberpunk runner mini-game shown on every 5th 404 visit.
#[component]
pub fn DinoGame() -> impl IntoView {
    let t = use_translations();

    let start_label = move || t.get().dino_start_label;
    let gameover_label = move || t.get().dino_gameover_label;
    let restart_label = move || t.get().dino_restart_label;
    let score_label = move || t.get().dino_score_label;
    let best_label = move || t.get().dino_best_label;

    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();

    #[cfg(feature = "hydrate")]
    {
        use std::cell::RefCell;
        use std::rc::Rc;
        use wasm_bindgen::prelude::*;
        use wasm_bindgen::JsCast;

        #[derive(Clone, Copy, PartialEq)]
        enum GameState {
            Idle,
            Running,
            GameOver,
        }

        struct Obstacle {
            x: f64,
            width: f64,
            height: f64,
        }

        struct GameData {
            state: GameState,
            score: f64,
            high_score: f64,
            // Player: y is offset from ground (0 = standing)
            player_y: f64,
            player_vy: f64,
            obstacles: Vec<Obstacle>,
            speed: f64,
            frame_count: u64,
            last_time: f64,
        }

        const CANVAS_W_PX: u32 = 700;
        const CANVAS_H_PX: u32 = 200;
        const CANVAS_W: f64 = CANVAS_W_PX as f64;
        const CANVAS_H: f64 = CANVAS_H_PX as f64;
        const GROUND_Y: f64 = 160.0; // y of the ground line
        const PLAYER_X: f64 = 60.0;
        const PLAYER_W: f64 = 28.0;
        const PLAYER_H: f64 = 44.0;
        const GRAVITY: f64 = 0.6;
        const JUMP_VY: f64 = -13.0;
        const BASE_SPEED: f64 = 2.0; // slow start
        const SPEED_INC: f64 = 0.002; // gradual acceleration per frame (x2 original)

        fn load_high_score() -> f64 {
            let Some(window) = web_sys::window() else {
                return 0.0;
            };
            if let Ok(Some(storage)) = window.local_storage() {
                if let Ok(Some(val)) = storage.get_item("not_found_high_score") {
                    return val.parse::<f64>().unwrap_or(0.0);
                }
            }
            0.0
        }

        fn save_high_score(score: f64) {
            let Some(window) = web_sys::window() else {
                return;
            };
            if let Ok(Some(storage)) = window.local_storage() {
                // An easter-egg score: failing to save it only resets the best score.
                if let Err(err) = storage.set_item("not_found_high_score", &score.to_string()) {
                    leptos::logging::warn!("could not save the high score: {err:?}");
                }
            }
        }

        /// `fill_text` only errs on a broken canvas; a missing label is not worth a log line per
        /// frame, so debug builds report it and release builds draw on.
        fn text(ctx: &web_sys::CanvasRenderingContext2d, label: &str, x: f64, y: f64) {
            if let Err(err) = ctx.fill_text(label, x, y) {
                leptos::logging::debug_warn!("dino: fill_text failed: {err:?}");
            }
        }

        fn new_game_data(high_score: f64) -> GameData {
            GameData {
                state: GameState::Idle,
                score: 0.0,
                high_score,
                player_y: 0.0,
                player_vy: 0.0,
                obstacles: vec![],
                speed: BASE_SPEED,
                frame_count: 0,
                last_time: 0.0,
            }
        }

        // Draw the full frame onto the canvas context
        fn draw(
            ctx: &web_sys::CanvasRenderingContext2d,
            data: &GameData,
            t: &crate::i18n::Translations,
        ) {
            // Background
            ctx.set_fill_style_str("#0a0a0f");
            ctx.fill_rect(0.0, 0.0, CANVAS_W, CANVAS_H);

            // Scanlines
            ctx.set_stroke_style_str("rgba(0,255,220,0.04)");
            ctx.set_line_width(1.0);
            let mut sy = 0.0_f64;
            while sy < CANVAS_H {
                ctx.begin_path();
                ctx.move_to(0.0, sy);
                ctx.line_to(CANVAS_W, sy);
                ctx.stroke();
                sy += 4.0;
            }

            // Ground line
            ctx.set_stroke_style_str("#00ffdc");
            ctx.set_line_width(2.0);
            ctx.begin_path();
            ctx.move_to(0.0, GROUND_Y);
            ctx.line_to(CANVAS_W, GROUND_Y);
            ctx.stroke();

            // Obstacles (neon red)
            ctx.set_fill_style_str("#ff2244");
            ctx.set_shadow_color("#ff2244");
            ctx.set_shadow_blur(8.0);
            for obs in &data.obstacles {
                let top = GROUND_Y - obs.height;
                ctx.fill_rect(obs.x, top, obs.width, obs.height);
            }
            ctx.set_shadow_blur(0.0);

            // Player robot (neon cyan)
            let px = PLAYER_X;
            let py = GROUND_Y - PLAYER_H - data.player_y;

            ctx.set_fill_style_str("#00ffdc");
            ctx.set_shadow_color("#00ffdc");
            ctx.set_shadow_blur(10.0);

            // Body
            ctx.fill_rect(px, py + 16.0, PLAYER_W, 20.0);
            // Head
            ctx.fill_rect(px + 3.0, py + 4.0, 22.0, 14.0);
            // Antenna
            ctx.fill_rect(px + 12.0, py, 4.0, 6.0);
            ctx.fill_rect(px + 10.0, py - 3.0, 8.0, 4.0);
            // Eyes (dark cutout)
            ctx.set_fill_style_str("#0a0a0f");
            ctx.fill_rect(px + 6.0, py + 7.0, 5.0, 5.0);
            ctx.fill_rect(px + 15.0, py + 7.0, 5.0, 5.0);
            ctx.set_fill_style_str("#00ffdc");

            // Legs (animate based on frame count)
            let leg_anim = if data.player_y > 0.0 {
                // In the air — legs together
                (0.0_f64, 0.0_f64)
            } else {
                let phase = (data.frame_count / 12) % 2;
                if phase == 0 {
                    (8.0, 0.0)
                } else {
                    (0.0, 8.0)
                }
            };
            ctx.fill_rect(px + 4.0, py + 36.0, 8.0, leg_anim.0 + 2.0);
            ctx.fill_rect(px + 16.0, py + 36.0, 8.0, leg_anim.1 + 2.0);

            ctx.set_shadow_blur(0.0);

            // Score text
            ctx.set_fill_style_str("#00ffdc");
            ctx.set_font("bold 14px monospace");
            let best_word = t.dino_best_label;
            let score_str = format!("Score: {:05.0}", data.score.floor());
            let best_str = format!("{best_word}: {:05.0}", data.high_score.floor());
            text(ctx, &score_str, CANVAS_W - 160.0, 20.0);
            text(ctx, &best_str, CANVAS_W - 160.0, 38.0);

            // Overlays
            match data.state {
                GameState::Idle => {
                    // Semi-transparent overlay
                    ctx.set_fill_style_str("rgba(0,0,0,0.55)");
                    ctx.fill_rect(0.0, 0.0, CANVAS_W, CANVAS_H);
                    ctx.set_fill_style_str("#00ffdc");
                    ctx.set_font("bold 18px monospace");
                    text(
                        ctx,
                        "[ CYBER RUNNER ]",
                        CANVAS_W / 2.0 - 100.0,
                        CANVAS_H / 2.0 - 14.0,
                    );
                    ctx.set_font("13px monospace");
                    ctx.set_fill_style_str("#aaaaaa");
                    text(
                        ctx,
                        t.dino_canvas_start,
                        CANVAS_W / 2.0 - 115.0,
                        CANVAS_H / 2.0 + 12.0,
                    );
                }
                GameState::GameOver => {
                    ctx.set_fill_style_str("rgba(0,0,0,0.55)");
                    ctx.fill_rect(0.0, 0.0, CANVAS_W, CANVAS_H);
                    ctx.set_fill_style_str("#ff2244");
                    ctx.set_font("bold 22px monospace");
                    text(
                        ctx,
                        "GAME OVER",
                        CANVAS_W / 2.0 - 70.0,
                        CANVAS_H / 2.0 - 16.0,
                    );
                    ctx.set_fill_style_str("#00ffdc");
                    ctx.set_font("14px monospace");
                    let final_score = format!(
                        "Score: {:.0}  |  {best_word}: {:.0}",
                        data.score.floor(),
                        data.high_score.floor()
                    );
                    text(
                        ctx,
                        &final_score,
                        CANVAS_W / 2.0 - 110.0,
                        CANVAS_H / 2.0 + 8.0,
                    );
                    ctx.set_fill_style_str("#aaaaaa");
                    ctx.set_font("13px monospace");
                    text(
                        ctx,
                        t.dino_restart_label,
                        CANVAS_W / 2.0 - 96.0,
                        CANVAS_H / 2.0 + 30.0,
                    );
                }
                GameState::Running => {}
            }
        }

        Effect::new(move |_| {
            let canvas_el = match canvas_ref.get() {
                Some(c) => c,
                None => return,
            };

            canvas_el.set_width(CANVAS_W_PX);
            canvas_el.set_height(CANVAS_H_PX);

            // No 2D context (very old browser, canvas disabled): the easter egg just stays blank.
            let Some(ctx) = canvas_el
                .get_context("2d")
                .ok()
                .flatten()
                .and_then(|c| c.dyn_into::<web_sys::CanvasRenderingContext2d>().ok())
            else {
                leptos::logging::warn!("dino: no 2d canvas context");
                return;
            };

            let high_score = load_high_score();
            let data = Rc::new(RefCell::new(new_game_data(high_score)));

            // Draw initial idle frame
            draw(&ctx, &data.borrow(), t.get_untracked());

            // ---- rAF loop ----
            // RwSignal is Copy + Send + Sync, so it can be captured by on_cleanup.
            let raf_handle: RwSignal<Option<i32>> = RwSignal::new(None);

            let data_raf = data.clone();
            let ctx_raf = ctx.clone();

            let Some(window) = web_sys::window() else {
                return;
            };

            // We use a Rc<RefCell<Option<Closure>>> trick so the closure can schedule itself
            #[expect(
                clippy::type_complexity,
                reason = "the usual self-referencing rAF closure"
            )]
            let raf_closure: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> =
                Rc::new(RefCell::new(None));
            let raf_closure_clone = raf_closure.clone();

            *raf_closure.borrow_mut() = Some(Closure::wrap(Box::new(move |timestamp: f64| {
                let mut d = data_raf.borrow_mut();

                if d.state == GameState::Running {
                    let dt = if d.last_time == 0.0 {
                        16.0
                    } else {
                        (timestamp - d.last_time).min(50.0)
                    };
                    d.last_time = timestamp;

                    // Speed ramp
                    d.speed += SPEED_INC * dt / 16.0;
                    d.score += d.speed * dt / 16.0 / 6.0;
                    d.frame_count = d.frame_count.wrapping_add(1);

                    // Player physics
                    d.player_vy += GRAVITY;
                    d.player_y -= d.player_vy;
                    if d.player_y <= 0.0 {
                        d.player_y = 0.0;
                        d.player_vy = 0.0;
                    }

                    // Move obstacles
                    let spd = d.speed;
                    for obs in d.obstacles.iter_mut() {
                        obs.x -= spd;
                    }
                    d.obstacles.retain(|o| o.x + o.width > -10.0);

                    // Spawn obstacle: every ~70-120 frames, scaled by speed
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "clamped to 50.0..=120.0 (speed starts at 2 and only grows), whole frames wanted"
                    )]
                    let spawn_interval = ((120.0 - d.speed * 4.0).max(50.0)) as u64;
                    if d.frame_count.is_multiple_of(spawn_interval) {
                        use js_sys::Math;
                        let h = 24.0 + Math::random() * 32.0;
                        let w = 14.0 + Math::random() * 18.0;
                        d.obstacles.push(Obstacle {
                            x: CANVAS_W + 10.0,
                            width: w,
                            height: h,
                        });
                    }

                    // Collision AABB
                    let px = PLAYER_X;
                    let py = GROUND_Y - PLAYER_H - d.player_y;
                    let margin = 4.0; // slight forgiveness
                    for obs in &d.obstacles {
                        let ox = obs.x;
                        let oy = GROUND_Y - obs.height;
                        if px + PLAYER_W - margin > ox
                            && px + margin < ox + obs.width
                            && py + PLAYER_H - margin > oy
                            && py + margin < oy + obs.height
                        {
                            d.state = GameState::GameOver;
                            if d.score > d.high_score {
                                d.high_score = d.score;
                                save_high_score(d.high_score);
                            }
                            break;
                        }
                    }
                }

                draw(&ctx_raf, &d, t.get_untracked());
                let running = d.state == GameState::Running;
                drop(d);

                // Idle and game-over screens are static: stop the loop until the next input.
                if !running {
                    raf_handle.set(None);
                    return;
                }

                // Schedule next frame
                // No next frame: the loop rests, the next input restarts it.
                raf_handle.set(None);
                if let (Some(win), Some(cb)) =
                    (web_sys::window(), raf_closure_clone.borrow().as_ref())
                {
                    match win.request_animation_frame(cb.as_ref().unchecked_ref()) {
                        Ok(id) => raf_handle.set(Some(id)),
                        Err(err) => {
                            leptos::logging::warn!("dino: requestAnimationFrame failed: {err:?}")
                        }
                    }
                }
            }) as Box<dyn FnMut(f64)>));

            // Kick off the loop
            if let Some(cb) = raf_closure.borrow().as_ref() {
                match window.request_animation_frame(cb.as_ref().unchecked_ref()) {
                    Ok(id) => raf_handle.set(Some(id)),
                    Err(err) => {
                        leptos::logging::warn!("dino: requestAnimationFrame failed: {err:?}")
                    }
                }
            }

            // ---- Input handlers ----
            let jump_or_start = {
                let data_input = data.clone();
                let raf_restart = raf_closure.clone();
                move || {
                    {
                        let mut d = data_input.borrow_mut();
                        match d.state {
                            GameState::Idle => {
                                d.state = GameState::Running;
                                d.last_time = 0.0;
                            }
                            GameState::Running => {
                                if d.player_y <= 0.0 {
                                    d.player_vy = JUMP_VY;
                                }
                            }
                            GameState::GameOver => {
                                let hs = d.high_score;
                                *d = new_game_data(hs);
                                d.state = GameState::Running;
                            }
                        }
                    }
                    // Restart the rAF loop if it went to rest.
                    if raf_handle.get_untracked().is_none() {
                        if let (Some(win), Some(cb)) =
                            (web_sys::window(), raf_restart.borrow().as_ref())
                        {
                            if let Ok(id) = win.request_animation_frame(cb.as_ref().unchecked_ref())
                            {
                                raf_handle.set(Some(id));
                            }
                        }
                    }
                }
            };

            // Keydown
            {
                let jump_fn = jump_or_start.clone();
                // Bound to the focusable canvas, not `window`: Space/ArrowUp/W must not be
                // hijacked from the rest of the page (WCAG 2.1.1 / 2.1.4).
                let keydown_cb = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::wrap(Box::new(
                    move |e: web_sys::KeyboardEvent| {
                        let key = e.key();
                        if key == " " || key == "ArrowUp" || key == "w" || key == "W" {
                            e.prevent_default();
                            jump_fn();
                        }
                    },
                ));
                match canvas_el.add_event_listener_with_callback(
                    "keydown",
                    keydown_cb.as_ref().unchecked_ref(),
                ) {
                    // The listener lives as long as the canvas: hand the closure to JS.
                    Ok(()) => keydown_cb.forget(),
                    Err(err) => leptos::logging::warn!("dino: keydown listener: {err:?}"),
                }
            }

            // Click
            {
                let jump_fn = jump_or_start.clone();
                let click_cb = Closure::<dyn FnMut(web_sys::MouseEvent)>::wrap(Box::new(
                    move |_e: web_sys::MouseEvent| {
                        jump_fn();
                    },
                ));
                match canvas_el
                    .add_event_listener_with_callback("click", click_cb.as_ref().unchecked_ref())
                {
                    Ok(()) => click_cb.forget(),
                    Err(err) => leptos::logging::warn!("dino: click listener: {err:?}"),
                }
            }

            // Touchstart
            {
                let jump_fn = jump_or_start.clone();
                let touch_cb = Closure::<dyn FnMut(web_sys::TouchEvent)>::wrap(Box::new(
                    move |e: web_sys::TouchEvent| {
                        e.prevent_default();
                        jump_fn();
                    },
                ));
                match canvas_el.add_event_listener_with_callback(
                    "touchstart",
                    touch_cb.as_ref().unchecked_ref(),
                ) {
                    Ok(()) => touch_cb.forget(),
                    Err(err) => leptos::logging::warn!("dino: touchstart listener: {err:?}"),
                }
            }

            // Cleanup: cancel rAF when component unmounts (via on_cleanup).
            // raf_handle is RwSignal (Copy + Send + Sync) so on_cleanup accepts it.
            on_cleanup(move || {
                if let Some(id) = raf_handle.get_untracked() {
                    if let Some(Err(err)) = web_sys::window().map(|w| w.cancel_animation_frame(id))
                    {
                        leptos::logging::warn!("dino: cancelAnimationFrame failed: {err:?}");
                    }
                }
            });
        });
    }

    view! {
        <div class="relative w-full max-w-[700px] mx-auto">
            <canvas
                node_ref=canvas_ref
                class="w-full rounded border border-border bg-background touch-none select-none cursor-pointer"
                aria-label=move || t.get().dino_canvas_label
                role="application"
                tabindex="0"
            />
            // Fallback labels kept in DOM for screen-readers / SSR
            <p class="sr-only">{start_label}</p>
            <p class="sr-only">{gameover_label}</p>
            <p class="sr-only">{restart_label}</p>
            <p class="sr-only">{score_label}</p>
            <p class="sr-only">{best_label}</p>
        </div>
    }
}
