use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use gtk::glib;
use serde_json::Value;

#[derive(Default)]
struct Motion {
    position: f64,
    velocity: f64,
    target: f64,
    ticking: bool,
    time: i64,
}

fn step(motion: &mut Motion, dt: f64, spring: &Value) -> bool {
    let count = (dt / 0.008).ceil().max(1.0) as usize;
    let step = dt / count as f64;
    for _ in 0..count {
        let force = spring["stiffness"].as_f64().unwrap() * (motion.target - motion.position)
            - spring["damping"].as_f64().unwrap() * motion.velocity;
        motion.velocity += force / spring["mass"].as_f64().unwrap() * step;
        motion.position += motion.velocity * step;
    }
    let resting = (motion.target - motion.position).abs() < 0.001 && motion.velocity.abs() < 0.01;
    if resting {
        motion.position = motion.target;
        motion.velocity = 0.0;
    }
    resting
}

/// `apply` stores the new state and says whether it held; when it did not, the toggle moves back.
pub fn new(
    active: bool,
    theme: &Value,
    apply: impl Fn(bool) -> bool + 'static,
) -> gtk::ToggleButton {
    let tokens = theme["toggle"].clone();
    let spring = theme["animation"]["spring"]["toggle"].clone();
    let width = tokens["width"].as_f64().unwrap();
    let height = tokens["height"].as_f64().unwrap();
    let padding = tokens["padding"].as_f64().unwrap();
    let color = |name: &str| gtk::gdk::RGBA::parse(theme["color"][name].as_str().unwrap()).unwrap();
    let track = color("island_highlight");
    let dim = color("island_text_dim");
    let pace = if theme["animation"]["enabled"] == false {
        0.0
    } else {
        theme["animation"]["pace"].as_f64().unwrap()
    };
    let state = Rc::new(RefCell::new(Motion {
        position: f64::from(active),
        target: f64::from(active),
        ..Motion::default()
    }));
    let drawing = gtk::DrawingArea::builder()
        .content_width(width as i32)
        .content_height(height as i32)
        .build();
    drawing.set_draw_func({
        let (state, tokens) = (state.clone(), tokens.clone());
        move |area, cr, _, _| {
            let ink = area.color();
            let state = state.borrow();
            let capsule = |x: f64, y: f64, w: f64, h: f64, color: &gtk::gdk::RGBA| {
                cr.set_source_rgba(
                    color.red().into(),
                    color.green().into(),
                    color.blue().into(),
                    color.alpha().into(),
                );
                let r = h / 2.0;
                cr.new_sub_path();
                cr.arc(
                    x + w - r,
                    y + r,
                    r,
                    -std::f64::consts::FRAC_PI_2,
                    std::f64::consts::FRAC_PI_2,
                );
                cr.arc(
                    x + r,
                    y + r,
                    r,
                    std::f64::consts::FRAC_PI_2,
                    3.0 * std::f64::consts::FRAC_PI_2,
                );
                cr.close_path();
                let _ = cr.fill();
            };
            if state.target <= 0.0 {
                capsule(0.0, 0.0, width, height, &track);
            }
            let stretch = 1.0
                + (state.velocity.abs() / tokens["velocity"].as_f64().unwrap()).min(1.0)
                    * tokens["stretch"].as_f64().unwrap();
            let diameter = height - padding * 2.0;
            let x = height / 2.0 + (width - height) * state.position;
            let _ = cr.save();
            cr.translate(x, height / 2.0);
            cr.scale(stretch, 1.0 / stretch);
            capsule(
                -diameter / 2.0,
                -diameter / 2.0,
                diameter,
                diameter,
                if state.target > 0.0 { &ink } else { &dim },
            );
            let _ = cr.restore();
        }
    });
    let button = gtk::ToggleButton::builder()
        .active(active)
        .child(&drawing)
        .valign(gtk::Align::Center)
        .css_classes(["fuze-toggle", "pill"])
        .accessible_role(gtk::AccessibleRole::Switch)
        .build();
    button.connect_toggled(move |button| {
        let mut motion = state.borrow_mut();
        motion.target = f64::from(button.is_active());
        if pace <= 0.0 {
            motion.position = motion.target;
            motion.velocity = 0.0;
            drawing.queue_draw();
            return;
        }
        if motion.ticking {
            return;
        }
        motion.ticking = true;
        motion.time = 0;
        drop(motion);
        let (state, drawing, spring) = (state.clone(), drawing.clone(), spring.clone());
        button.add_tick_callback(move |_, clock| {
            let mut motion = state.borrow_mut();
            let time = clock.frame_time();
            let dt = if motion.time == 0 {
                0.0
            } else {
                ((time - motion.time) as f64 / 1_000_000.0).min(0.032) / pace
            };
            motion.time = time;
            let resting = step(&mut motion, dt, &spring);
            drawing.queue_draw();
            if resting {
                motion.ticking = false;
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    });
    // Set while the toggle moves itself back, so that move is not applied again.
    let reverting = Rc::new(Cell::new(false));
    button.connect_toggled(move |button| {
        if !reverting.get() && !apply(button.is_active()) {
            reverting.set(true);
            button.set_active(!button.is_active());
            reverting.set(false);
        }
    });
    button
}

/// A toggle that runs `fuze <args> <true|false>` when flipped.
pub fn command(
    active: bool,
    page: &adw::PreferencesPage,
    context: &Rc<crate::Context>,
    args: &[&str],
) -> gtk::ToggleButton {
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    let (page, context) = (page.clone(), context.clone());
    new(active, &context.value("theme"), move |on| {
        let on = on.to_string();
        crate::run(&page, &context, &[&args[..], &[on]].concat(), None);
        true
    })
}

/// A row whose whole width flips its toggle.
pub fn row(title: &str, toggle: &gtk::ToggleButton) -> adw::ActionRow {
    let row = crate::rows::plain(title, None);
    row.set_activatable_widget(Some(toggle));
    row.add_suffix(toggle);
    row
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reversing_keeps_velocity_and_settles() {
        let spring = serde_json::json!({"stiffness":280,"damping":24,"mass":0.55});
        let mut motion = Motion {
            target: 1.0,
            ..Motion::default()
        };
        for _ in 0..6 {
            step(&mut motion, 0.016, &spring);
        }
        let velocity = motion.velocity;
        motion.target = 0.0;
        assert!(velocity > 0.0);
        for _ in 0..100 {
            step(&mut motion, 0.016, &spring);
        }
        assert_eq!(motion.position, 0.0);
        assert_eq!(motion.velocity, 0.0);
    }

    #[test]
    #[ignore = "requires the VM's graphical session"]
    fn a_change_that_does_not_hold_moves_back() {
        gtk::init().unwrap();
        let theme = serde_json::json!({
            "toggle": {"width": 40, "height": 24, "padding": 2},
            "color": {"island_highlight": "black", "island_text_dim": "black"},
            "animation": {"enabled": false},
        });
        let applied = Rc::new(Cell::new(0));
        let toggle = new(false, &theme, {
            let applied = applied.clone();
            move |_| {
                applied.set(applied.get() + 1);
                false
            }
        });
        toggle.set_active(true);
        assert!(!toggle.is_active());
        assert_eq!(applied.get(), 1);
    }
}
