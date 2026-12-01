use super::*;

#[test]
#[ignore = "requires the VM's graphical session"]
fn slider_value_stays_put_while_the_track_changes() {
    adw::init().unwrap();
    static ROW: Row = Row {
        key: "theme.blur.size",
        title: "Size",
        subtitle: "",
        control: Control::Slider { step: 1.0 },
    };
    let context = Rc::new(Context {
        fuze: Fuze::with_program("/bin/false"),
        values: RefCell::new(serde_json::json!({ "theme": { "blur": { "size": 6 } } })),
        toasts: adw::ToastOverlay::new(),
    });
    fn descendants(widget: &gtk::Widget) -> Vec<gtk::Widget> {
        let mut result = vec![widget.clone()];
        let mut child = widget.first_child();
        while let Some(current) = child {
            result.extend(descendants(&current));
            child = current.next_sibling();
        }
        result
    }
    let row = build_row(&ROW, &context);
    let children = descendants(&row);
    let scale = children
        .iter()
        .find_map(|w| w.clone().downcast::<gtk::Scale>().ok())
        .unwrap();
    let level = children
        .iter()
        .find_map(|w| {
            w.clone()
                .downcast::<gtk::Label>()
                .ok()
                .filter(|l| l.text() == "6")
        })
        .unwrap();
    let group = adw::PreferencesGroup::new();
    group.add(&row);
    let window = gtk::Window::builder().child(&group).build();
    window.present();
    let main = gtk::glib::MainContext::default();
    let flush = || {
        for _ in 0..12 {
            while main.pending() {
                main.iteration(false);
            }
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
    };
    // Hyprland replaces GTK's initial requested size with the tiled allocation.
    for _ in 0..10 {
        flush();
    }
    let position = level.compute_bounds(&window).unwrap();
    assert!(position.width() > 0.0);
    for i in 0..30 {
        if i % 2 == 0 {
            scale.set_state_flags(gtk::StateFlags::PRELIGHT, false);
        } else {
            scale.unset_state_flags(gtk::StateFlags::PRELIGHT);
        }
        flush();
        assert_eq!(level.compute_bounds(&window).unwrap(), position);
    }
    window.close();
}
