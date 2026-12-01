use super::{Result, cache, google_id, text};
use crate::config::Store;
use fuze::i18n::tr;
use fuze::tr as trf;
use std::{
    fs,
    io::{self, Read, Write},
    os::unix::fs::OpenOptionsExt,
    os::unix::net::UnixStream,
    process::{Command, Stdio},
};

pub struct Browser {
    owner: String,
    events: UnixStream,
    buffer: String,
    class: String,
    window: Option<String>,
}
impl Browser {
    pub fn closed(&mut self) -> Result<bool> {
        let mut bytes = [0; 4096];
        loop {
            match self.events.read(&mut bytes) {
                Ok(0) => {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        tr("Could not prepare the authentication window"),
                    )
                    .into());
                }
                Ok(length) => self
                    .buffer
                    .push_str(&String::from_utf8_lossy(&bytes[..length])),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => return Err(error.into()),
            }
        }
        while let Some(end) = self.buffer.find('\n') {
            let line = self.buffer.drain(..=end).collect::<String>();
            if closed_event(line.trim_end(), &self.class, &mut self.window) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
fn closed_event(line: &str, class: &str, window: &mut Option<String>) -> bool {
    if let Some(event) = line.strip_prefix("openwindow>>") {
        let fields = event.splitn(4, ',').collect::<Vec<_>>();
        if window.is_none()
            && fields
                .get(2)
                .is_some_and(|value| value.eq_ignore_ascii_case(class))
        {
            *window = fields.first().map(|value| value.to_string());
        }
    }
    line.strip_prefix("closewindow>>")
        .is_some_and(|address| window.as_deref() == Some(address))
}
impl Drop for Browser {
    fn drop(&mut self) {
        let finish = format!("fuze.pads.finish_authentication(\"{}\")", self.owner);
        crate::run(&["hyprctl", "eval", &finish]);
    }
}
pub fn open(url: &str) -> Result<Browser> {
    let apps = Store::from_env().get("apps")?;
    let id = text(&apps, "browser")?.trim_end_matches(".desktop");
    let app = crate::apps::find(id).ok_or_else(|| tr("The default browser is not installed"))?;
    let source = fs::read_to_string(&app.path)?;
    let command = new_window_command(&source)
        .ok_or_else(|| tr("The default browser does not provide a new-window action"))?;
    let socket = format!(
        "{}/hypr/{}/.socket2.sock",
        std::env::var("XDG_RUNTIME_DIR")?,
        std::env::var("HYPRLAND_INSTANCE_SIGNATURE")?
    );
    let events = UnixStream::connect(socket)?;
    events.set_nonblocking(true)?;
    let launcher = cache::directory()?.join(format!("oauth-{}.desktop", google_id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&launcher)?;
    writeln!(
        file,
        "[Desktop Entry]\nType=Application\nName=Fuze\nExec={command} %u"
    )?;
    let owner = std::process::id().to_string();
    let arm = format!(
        "fuze.pads.authentication({},\"{owner}\")",
        serde_json::to_string(&app.class)?
    );
    if !crate::run(&["hyprctl", "eval", &arm]) {
        fs::remove_file(&launcher)?;
        return Err(tr("Could not prepare the authentication window").into());
    }
    let browser = Browser {
        owner,
        events,
        buffer: String::new(),
        class: app.class,
        window: None,
    };
    let status = Command::new("gio")
        .arg("launch")
        .arg(&launcher)
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    fs::remove_file(&launcher)?;
    if !status?.success() {
        return Err(tr("Could not open the browser").into());
    }
    Ok(browser)
}
fn new_window_command(source: &str) -> Option<String> {
    let mut section = "";
    for line in source.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            section = line;
        } else if section == "[Desktop Action new-window]"
            && let Some(command) = line.strip_prefix("Exec=")
        {
            return Some(command.replace("%u", "").replace("%U", ""));
        }
    }
    None
}
pub fn confirmation(theme: &serde_json::Value, success: bool) -> Result<String> {
    let token = |path: &str| -> Result<String> {
        let value = theme
            .pointer(path)
            .ok_or_else(|| trf!("Missing account field: {key}", key = path))?;
        Ok(value
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| value.to_string()))
    };
    let heading = if success {
        tr("Connected")
    } else {
        tr("Connection failed")
    };
    let message = tr("You can return to Fuze.");
    let logo = include_str!("../../../rootfs/usr/share/fuze/brand/fuze-logo.svg");
    let background = token("/color/surface")?;
    let foreground = token("/color/text")?;
    let secondary = token("/color/text_dim")?;
    let font = token("/font/ui")?;
    let body = token("/font/px/body")?;
    let title = token("/font/px/title2")?;
    let width = token("/island/panel_width")?;
    let gap = token("/island/gap")?;
    let padding = token("/island/padding")?;
    Ok(format!(
        r#"<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>Fuze</title><style>
html,body{{margin:0;min-height:100%;background:{background};color:{foreground};font-family:"{font}",sans-serif;font-size:{body}px}}
body{{min-height:100vh;display:grid;place-items:center}}main{{max-width:{width}px;padding:{padding}px;text-align:center}}
svg{{width:calc({width}px / 2);height:auto;margin-bottom:{gap}px}}h1{{font-size:{title}px;font-weight:600;margin:0 0 {gap}px}}p{{color:{secondary};margin:0}}
</style></head><body><main>{logo}<h1>{heading}</h1><p>{message}</p></main><script>history.replaceState(null,'','/');window.close();</script></body></html>"#
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_browser_uses_its_own_desktop_action_without_a_shell() {
        assert_eq!(
            new_window_command(
                "[Desktop Entry]\nExec=browser %U\n[Desktop Action new-window]\nExec=\"/path with spaces/browser\" --new-window %U\n[Desktop Action other]\nExec=unrelated\n"
            ),
            Some("\"/path with spaces/browser\" --new-window ".into())
        );
        assert!(new_window_command("[Desktop Entry]\nExec=browser %U\n").is_none());
    }
    #[test]
    fn closing_another_browser_window_does_not_cancel_the_connection() {
        let mut window = None;
        assert!(!closed_event(
            "openwindow>>42,1,BRAVE-BROWSER,Google",
            "brave-browser",
            &mut window
        ));
        assert!(!closed_event(
            "closewindow>>99",
            "brave-browser",
            &mut window
        ));
        assert!(closed_event(
            "closewindow>>42",
            "brave-browser",
            &mut window
        ));
    }
    #[test]
    fn confirmation_uses_the_resolved_theme_and_the_project_logo() {
        let scratch = tempfile::tempdir().unwrap();
        let root = scratch.path().join("share");
        fs::create_dir_all(root.join("config")).unwrap();
        fs::create_dir_all(root.join("themes/fuze")).unwrap();
        fs::write(
            root.join("config/appearance.toml"),
            "theme = \"fuze\"\nmode = \"dark\"\n",
        )
        .unwrap();
        fs::copy(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../themes/fuze/theme.toml"),
            root.join("themes/fuze/theme.toml"),
        )
        .unwrap();
        let (configuration, _) = Store::new(root, scratch.path().join("user"))
            .export()
            .unwrap();
        let page = confirmation(&configuration["theme"], true).unwrap();
        assert!(page.contains("<svg") && page.contains("<title>Fuze</title>"));
        assert!(page.contains("font-size:13.0px") || page.contains("font-size:13px"));
        assert!(!page.contains("<link") && !page.contains("<img"));
    }
}
