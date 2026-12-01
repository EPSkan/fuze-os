use super::*;

pub fn run(action: ContactsAction) -> Result<()> {
    if matches!(action, ContactsAction::Install) {
        use std::io::IsTerminal;
        let privilege = if io::stdin().is_terminal() {
            "sudo"
        } else {
            "pkexec"
        };
        let status = std::process::Command::new(privilege)
            .args(["pacman", "-S", "--needed", "--noconfirm", "fuze-contacts"])
            .stdout(std::process::Stdio::null())
            .status()?;
        if !status.success() {
            return Err(tr("Contacts could not be installed").into());
        }
        println!("{}", json!({"installed":true}));
        return Ok(());
    }
    let store = Store::from_env();
    let dir = cache::directory()?;
    if let ContactsAction::List { account: filter } = &action {
        let mut result = Vec::new();
        let mut status = Vec::new();
        for account in accounts(&store)? {
            if !enabled(&account, "contacts")
                || filter.as_ref().is_some_and(|id| account["id"] != *id)
            {
                continue;
            }
            let data = cache::read(&dir, text(&account, "id")?)?;
            status.push(json!({"id":account["id"],"provider":account["provider"],"email":account["email"],"synced_at":data["contacts_synced_at"].as_i64().or_else(||data["synced_at"].as_i64()),"error":data["contacts_error"].as_str().or_else(||data["error"].as_str())}));
            for contact in data["contacts"].as_array().into_iter().flatten() {
                let mut contact = contact.clone();
                contact["account"] = account["id"].clone();
                result.push(contact);
            }
        }
        println!("{}", json!({"contacts":result,"accounts":status}));
        return Ok(());
    }
    let _lock = cache::lock(&dir)?;
    let mut all = accounts(&store)?;
    let (account, id, etag) = match &action {
        ContactsAction::Save { account, id, etag } => (account, id.as_deref(), etag.as_deref()),
        ContactsAction::Delete { account, id, etag } => {
            (account, Some(id.as_str()), Some(etag.as_str()))
        }
        ContactsAction::List { .. } | ContactsAction::Install => unreachable!(),
    };
    let entry = find(&mut all, account)?.clone();
    if !enabled(&entry, "contacts") {
        return Err(tr("Contacts are disabled for this account").into());
    }
    let data = cache::read(&dir, account)?;
    let existing = id
        .map(|id| {
            data["contacts"]
                .as_array()
                .and_then(|a| a.iter().find(|c| c["id"] == id))
                .ok_or_else(|| tr("Contact not found"))
        })
        .transpose()?;
    if existing.is_some_and(|c| c["etag"].as_str() != etag) {
        return Err(tr("This contact changed; reload it before editing").into());
    }
    let client = http::client()?;
    let keyring = keyring::Keyring::open()?;
    let secret = keyring.get(account)?;
    let fields = if matches!(action, ContactsAction::Save { .. }) {
        Some(stdin_json()?)
    } else {
        None
    };
    if let Some(fields) = &fields {
        for key in ["given_name", "family_name", "email", "phone"] {
            text(fields, key)?;
        }
    }
    if entry["provider"] == "google" {
        let token = google::access(
            &client,
            text(&store.get("accounts")?, "google_client_id")?,
            &secret,
        )?;
        match fields {
            Some(fields) => {
                google::save_contact(&client, &token, existing, &fields)?;
            }
            None => google::delete_contact(
                &client,
                &token,
                existing.ok_or_else(|| tr("Contact not found"))?,
            )?,
        }
    } else {
        let dav = icloud(&client, &entry, &secret)?;
        match fields {
            Some(fields) => {
                let books = dav.discover(false)?;
                let book = existing
                    .and_then(|c| c["book"].as_str())
                    .or_else(|| books.first().and_then(|b| b["id"].as_str()))
                    .ok_or_else(|| tr("No iCloud address book is available"))?;
                dav.save_contact(existing, &fields, book)?;
            }
            None => dav.delete_contact(existing.ok_or_else(|| tr("Contact not found"))?)?,
        }
    }
    if let Err(error) = sync_one(&store, &dir, &entry, &client, &keyring) {
        let refreshed = cache::read(&dir, account)?;
        if refreshed["contacts_error"] != "" {
            return Err(trf!(
                "The contact was changed, but synchronization failed: {error}",
                error
            )
            .into());
        }
    }
    println!("{}", json!({"saved":true}));
    Ok(())
}
