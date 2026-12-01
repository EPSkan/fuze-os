use super::{Result, catalog, execute, flow, inventory, partitions, read_disks, uefi_boot};
use fuze::i18n::tr;
use serde_json::{Value as Json, json};
use std::io::IsTerminal;
use std::path::Path;
use std::process::Command;

#[path = "installer_widgets.rs"]
mod widgets;
use widgets::{Choice, Ui};
#[path = "installer_account.rs"]
mod account;

const DEFAULT_HOSTNAME: &str = "fuze";

pub fn run(
    simulation: bool,
    scenario: &str,
    source: Option<&Path>,
    repo: Option<&str>,
    update_repo: Option<&str>,
) -> Result {
    loop {
        session(simulation, scenario, source, repo, update_repo)?;
        if !simulation {
            return Ok(());
        }
    }
}

fn session(
    simulation: bool,
    scenario: &str,
    source: Option<&Path>,
    repo: Option<&str>,
    update_repo: Option<&str>,
) -> Result {
    if !std::io::stdin().is_terminal() {
        return Err(tr("the installer requires a terminal").into());
    }
    let data = if simulation {
        flow::simulate(&json!({"operation":"inspect","scenario":scenario}))?
    } else {
        if std::env::consts::ARCH != "x86_64" || !uefi_boot()? {
            return blocked("unsupported_uefi");
        }
        match Command::new("fuze-hw-secure-boot").status()?.code() {
            Some(1) => {}
            Some(0) => return blocked("unsupported_secure_boot"),
            _ => return blocked("secure_boot_unknown"),
        }
        if Command::new("id").arg("-u").output()?.stdout != b"0\n" {
            return blocked("root_required");
        }
        let disks = inventory(&read_disks()?)?;
        json!({"disks":disks,"targets":partitions::targets(&disks),"catalog":catalog::get()?})
    };
    if let Some(reason) = data["blocked"].as_str() {
        return blocked(reason);
    }
    let disks = data["disks"]
        .as_array()
        .ok_or_else(|| tr("missing disks"))?;
    let targets = data["targets"]
        .as_array()
        .ok_or_else(|| tr("missing partitions"))?;
    let whole = disks.iter().any(|d| d["available"] == true);
    let existing = targets.iter().any(|p| p["root_available"] == true)
        && targets.iter().any(|p| p["efi_available"] == true);
    if !whole && !existing {
        return blocked("no_targets");
    }
    let ui = Ui::new()?;
    if !simulation {
        println!("{}", tr("Verifying the installation media"));
        if let Err(error) = execute::verify_repository(
            source.ok_or_else(|| tr("missing installation source"))?,
            repo.ok_or_else(|| tr("missing signed repository"))?,
            &ui.work,
        ) {
            eprintln!("{error}");
            return blocked("package_verification_failed");
        }
        let update_repo = update_repo.ok_or_else(|| tr("missing update repository"))?;
        if !update_repo.starts_with("https://") || update_repo.contains(['\n', '\r']) {
            return Err(tr("updates require a signed HTTPS repository").into());
        }
    }
    let mut settings = json!({"locale":"fr_FR.UTF-8","keyboard":"fr","variant":"","console_keymap":"fr","timezone":"Europe/Paris","mode":"whole_disk","disk":"","root":"","efi":"","login":"","hostname":DEFAULT_HOSTNAME,"password":"","password_confirmation":"","encrypted":false});
    fuze::i18n::speak(text(&settings, "locale"));
    ui.notice(&tr("Hi everyone"), "", &tr("Continue"))?;
    let mut catalog = catalog::get()?;
    let mut step = 0;
    let mut plan = Json::Null;
    loop {
        ui.set_step(step);
        let complete = match step {
            0 => {
                let chosen = choose(
                    &ui,
                    &mut settings,
                    "locale",
                    &tr("System language"),
                    &catalog["locales"],
                )?;
                fuze::i18n::speak(text(&settings, "locale"));
                catalog = catalog::reload()?;
                chosen
            }
            1 => keyboard(&ui, &mut settings, catalog, simulation)?,
            2 => {
                let zones = catalog["timezones"]
                    .as_array()
                    .ok_or_else(|| tr("missing timezones"))?
                    .iter()
                    .map(|z| json!({"code":z,"name":z.as_str().unwrap_or_default().replace('_'," ")}))
                    .collect::<Vec<_>>();
                choose(
                    &ui,
                    &mut settings,
                    "timezone",
                    &tr("Time zone"),
                    &json!(zones),
                )?
            }
            3 => target(&ui, &mut settings, disks, targets, whole, existing)?,
            4 => account::run(&ui, &mut settings, simulation)?,
            5 => {
                let errors = flow::validate(&settings);
                if let Some(code) = errors.values().find_map(Json::as_str) {
                    ui.message(&error_text(code))?;
                    step = 4;
                    continue;
                }
                plan = partitions::selected(disks, &settings, "x86_64", true)?;
                let erased = if plan["mode"] == "whole_disk" {
                    format!(
                        "{}   {}   {}",
                        text(&plan["disk"], "model"),
                        size(&plan["disk"]),
                        text(&plan["disk"], "path")
                    )
                } else {
                    format!("{}   {}", text(&settings, "root"), size(&plan["root"]))
                };
                let summary = format!(
                    "{}: {}\n{}: {}\n{}: {}\n{}: {}\n{}: {}\n{}: {}\n{}: {}\n\n{}",
                    tr("Installation target"),
                    erased,
                    tr("Username"),
                    text(&settings, "login"),
                    tr("System language"),
                    catalog["locales"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|v| v["code"] == settings["locale"])
                        .map(|v| text(v, "name"))
                        .unwrap_or_default(),
                    tr("Keyboard"),
                    catalog::keyboard_name(catalog, &settings),
                    tr("Time zone"),
                    text(&settings, "timezone").replace('_', " "),
                    tr("Password"),
                    if text(&settings, "password").is_empty() {
                        tr("None")
                    } else {
                        tr("Set")
                    },
                    tr("Disk encryption"),
                    if settings["encrypted"] == true {
                        tr("Enabled")
                    } else {
                        tr("None")
                    },
                    if plan["mode"] == "whole_disk" {
                        format!(
                            "{}\n{}",
                            tr("All files and partitions on this disk will be deleted."),
                            tr("This cannot be undone.")
                        )
                    } else {
                        format!(
                            "{}\n{}",
                            tr("All files on this partition will be deleted."),
                            tr("Other partitions will be preserved.")
                        )
                    }
                );
                let summary = if plan["mode"] == "existing_partitions" {
                    format!(
                        "{}: {}\n{summary}",
                        tr("EFI partition to preserve"),
                        text(&settings, "efi")
                    )
                } else {
                    summary
                };
                ui.confirm(
                    &tr("Confirm installation"),
                    &summary,
                    false,
                    [&tr("Back"), &tr("Install")],
                )?
                .unwrap_or(false)
            }
            _ => break,
        };
        if complete {
            step += 1;
        } else {
            step = step.saturating_sub(1);
        }
    }
    let result = if simulation {
        let reviewed = flow::simulate(
            &json!({"operation":"run","scenario":scenario,"settings":settings,"confirmed":true}),
        )?;
        if let Some(code) = reviewed["errors"]
            .as_object()
            .into_iter()
            .flat_map(|m| m.values())
            .find_map(Json::as_str)
        {
            ui.message(&error_text(code))?;
            return Ok(());
        }
        let phases = reviewed["phases"]
            .as_array()
            .ok_or_else(|| tr("missing phases"))?
            .iter()
            .filter_map(Json::as_str)
            .map(phase_text)
            .collect::<Vec<_>>();
        ui.set_step(6);
        ui.notice(
            "",
            &format!(
                "{}\n\n{}\n\n{}",
                phases.join("\n"),
                tr("Simulation completed"),
                tr("Enjoy the show.")
            ),
            &tr("Restart"),
        )?;
        Ok(())
    } else {
        ui.install(
            source.expect("checked source"),
            repo.expect("checked repository"),
            update_repo.expect("checked update repository"),
            &json!({"settings":settings,"plan":plan,"confirmed":true}),
        )?;
        if ui.confirm(
            &tr("Installation completed"),
            &format!(
                "{}\n\n{}",
                tr("Enjoy the show."),
                tr("Remove the USB and restart?")
            ),
            false,
            [&tr("Finish"), &tr("Restart")],
        )? == Some(true)
        {
            let status = Command::new("systemctl").arg("reboot").status()?;
            if !status.success() {
                return Err(tr("reboot failed").into());
            }
        }
        Ok(())
    };
    settings["password"] = json!("");
    settings["password_confirmation"] = json!("");
    result
}

fn text<'a>(data: &'a Json, key: &str) -> &'a str {
    data[key].as_str().unwrap_or_default()
}

fn choose(ui: &Ui, settings: &mut Json, key: &str, title: &str, items: &Json) -> Result<bool> {
    let mut choices = items
        .as_array()
        .ok_or_else(|| tr("missing choices"))?
        .iter()
        .map(|v| Choice {
            value: text(v, "code").to_owned(),
            label: text(v, "name").to_owned(),
            keywords: text(v, "search").to_owned(),
        })
        .collect::<Vec<_>>();
    if let Some(index) = choices
        .iter()
        .position(|choice| choice.value == text(settings, key))
    {
        choices.swap(0, index);
    }
    if let Some(code) = ui.pick(title, &choices)? {
        settings[key] = json!(code);
        Ok(true)
    } else {
        Ok(false)
    }
}

fn keyboard(ui: &Ui, settings: &mut Json, data: &Json, simulation: bool) -> Result<bool> {
    let entries = catalog::keyboard_choices(data)?;
    let preferred = format!(
        "{}:{}",
        text(settings, "keyboard"),
        text(settings, "variant")
    );
    let mut selection = json!({"choice":preferred});
    if !choose(
        ui,
        &mut selection,
        "choice",
        &tr("Keyboard"),
        &json!(entries),
    )? {
        return Ok(false);
    }
    let variant = entries
        .iter()
        .find(|entry| entry["code"] == selection["choice"])
        .ok_or_else(|| tr("missing keyboard choice"))?;
    settings["keyboard"] = variant["layout"].clone();
    settings["variant"] = variant["variant"].clone();
    settings["console_keymap"] = variant["console"].clone();
    if !simulation {
        catalog::apply_keyboard(settings)?;
    }
    Ok(ui.input(&tr("Test your keyboard"), "", false)?.is_some())
}

fn target(
    ui: &Ui,
    settings: &mut Json,
    disks: &[Json],
    targets: &[Json],
    whole: bool,
    existing: bool,
) -> Result<bool> {
    let mut modes = Vec::new();
    if whole {
        modes.push(Choice {
            value: "whole_disk".into(),
            label: tr("Use the entire disk"),
            keywords: String::new(),
        });
    }
    if existing {
        modes.push(Choice {
            value: "existing_partitions".into(),
            label: tr("Choose a partition"),
            keywords: String::new(),
        });
    }
    let Some(mode) = ui.pick(&tr("Where should Fuze be installed?"), &modes)? else {
        return Ok(false);
    };
    settings["mode"] = json!(mode);
    if mode == "whole_disk" {
        let choices = disks
            .iter()
            .filter(|d| d["available"] == true)
            .map(|d| Choice {
                value: text(d, "path").to_owned(),
                label: format!("{}   {}   {}", text(d, "model"), size(d), text(d, "path")),
                keywords: String::new(),
            })
            .collect::<Vec<_>>();
        let Some(disk) = ui.pick(&tr("Installation disk"), &choices)? else {
            return Ok(false);
        };
        settings["disk"] = json!(disk);
    } else {
        for (key, role, label) in [
            ("root", "root_available", tr("Partition to erase")),
            ("efi", "efi_available", tr("EFI partition to preserve")),
        ] {
            let choices = targets
                .iter()
                .filter(|p| p[role] == true)
                .map(|p| Choice {
                    value: text(p, "path").to_owned(),
                    label: format!("{}   {}   {}", text(p, "path"), text(p, "fstype"), size(p)),
                    keywords: String::new(),
                })
                .collect::<Vec<_>>();
            let Some(part) = ui.pick(&label, &choices)? else {
                return Ok(false);
            };
            settings[key] = json!(part);
        }
    }
    Ok(true)
}

fn size(device: &Json) -> String {
    format!(
        "{} {}",
        device["size"].as_u64().unwrap_or_default() / (1024 * 1024 * 1024),
        tr("GiB")
    )
}

pub fn phase_text(phase: &str) -> String {
    match phase {
        "verify" => tr("Checking installation files"),
        "partition" => tr("Preparing the disk"),
        "encrypt" => tr("Encrypting the disk"),
        "filesystem" => tr("Preparing storage"),
        "packages" => tr("Installing Fuze OS (yes, it exists!)"),
        "account" => tr("Creating your account"),
        "configure" => tr("Applying settings"),
        "boot" => tr("Preparing startup"),
        _ => tr("Checking the installation (to see if it works)"),
    }
}

pub fn error_text(code: &str) -> String {
    match code {
        "unsupported_uefi" => tr("This installer requires an x86_64 PC started in UEFI mode."),
        "unsupported_secure_boot" => tr("Disable Secure Boot before starting this installer."),
        "secure_boot_unknown" => tr("Secure Boot could not be checked. Installation cannot start."),
        "root_required" => tr("Start the installer with administrator privileges."),
        "no_targets" => tr(
            "No installation target is available. Connect a disk or free an unmounted partition.",
        ),
        "package_verification_failed" => {
            tr("The installation media could not be verified. Installation cannot start.")
        }
        "invalid_login" => tr(
            "Choose an available username using lowercase letters, digits, hyphens or underscores.",
        ),
        "password_mismatch" => tr("The passwords do not match."),
        "invalid_password" => {
            tr("An encrypted disk requires a password. Control characters are not accepted.")
        }
        "disk_changed" => tr("The selected disk was disconnected. Choose the disk again."),
        "unavailable_disk" => tr("The selected target is unavailable. Choose another target."),
        "invalid_keyboard" => tr("Choose a keyboard from the system list."),
        "invalid_locale" => tr("Choose a system language from the list."),
        "invalid_timezone" => tr("Choose a time zone from the list."),
        _ => tr("Installation cannot start. Check the installation media."),
    }
}

fn blocked(code: &str) -> Result {
    Err(error_text(code).into())
}
