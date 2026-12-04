use super::{Result, error_text, flow, login_taken, text, widgets::Ui};
use fuze::i18n::tr;
use serde_json::{Value as Json, json};

pub fn run(ui: &Ui, settings: &mut Json, simulation: bool) -> Result<bool> {
    let Some(login) =
        ui.validated_input(&tr("Username"), text(settings, "login"), false, |login| {
            if let Some(code) = flow::login_error(login) {
                return Ok(Some(if login.is_empty() {
                    tr("Enter a username.")
                } else {
                    error_text(code)
                }));
            }
            if !simulation && login_taken(login)? {
                return Ok(Some(tr("This username is already in use.")));
            }
            Ok(None)
        })?
    else {
        return Ok(false);
    };
    settings["login"] = json!(login);
    let Some(password) = ui.validated_input(&tr("Password (optional)"), "", true, |value| {
        Ok(flow::password_error(value, false).map(error_text))
    })?
    else {
        return Ok(false);
    };
    let confirmation = if password.is_empty() {
        String::new()
    } else {
        let Some(value) = ui.validated_input(&tr("Confirm password"), "", true, |value| {
            Ok((value != password).then(|| error_text("password_mismatch")))
        })?
        else {
            return Ok(false);
        };
        value
    };
    let encrypted = if password.is_empty() {
        false
    } else {
        let Some(value) = ui.confirm(
            &tr("Disk encryption"),
            &tr("Protect your files with this password at startup?"),
            true,
            [&tr("Continue"), &tr("Protect")],
        )?
        else {
            return Ok(false);
        };
        value
    };
    settings["password"] = json!(password);
    settings["password_confirmation"] = json!(confirmation);
    settings["encrypted"] = json!(encrypted);
    Ok(true)
}
