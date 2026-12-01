#[path = "i18n_files.rs"]
mod files;

use clap::{CommandFactory, Subcommand};
use fuze::{
    i18n::{tr, tr_args},
    tr as trf,
};

#[derive(Subcommand)]
pub enum I18nAction {
    /// Translate a source string, with optional name=value parameters.
    Tr { text: String, args: Vec<String> },
    /// The active interface language and its messages, as JSON.
    Catalog,
    /// Generate localized desktop and authorization entries during packaging.
    Files { destination: std::path::PathBuf },
}

pub fn run(action: I18nAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        I18nAction::Tr { text, args } => {
            let pairs: Vec<(&str, String)> = args
                .iter()
                .map(|arg| {
                    arg.split_once('=')
                        .map(|(name, value)| (name, value.to_owned()))
                        .ok_or_else(|| tr("Translation parameters must use name=value"))
                })
                .collect::<Result<_, _>>()?;
            println!("{}", tr_args(&text, &pairs));
        }
        I18nAction::Catalog => {
            let mut catalog = fuze::i18n::export();
            catalog["application_names"] = files::application_names();
            println!("{catalog}");
        }
        I18nAction::Files { destination } => files::write(&destination)?,
    }
    Ok(())
}

pub fn strings() -> Vec<String> {
    fn collect(command: &clap::Command, texts: &mut Vec<String>) {
        for text in [
            command.get_about(),
            command.get_long_about(),
            command.get_before_help(),
            command.get_after_help(),
        ]
        .into_iter()
        .flatten()
        {
            texts.push(text.to_string());
        }
        for arg in command.get_arguments() {
            for text in [arg.get_help(), arg.get_long_help()].into_iter().flatten() {
                texts.push(text.to_string());
            }
        }
        for sub in command.get_subcommands() {
            collect(sub, texts);
        }
    }
    let mut command = crate::Cli::command();
    command.build();
    let mut texts = files::strings();
    collect(&command, &mut texts);
    texts
}

pub fn localized(mut command: clap::Command) -> clap::Command {
    command.build();
    if let Some(text) = command.get_about() {
        command = command.clone().about(tr(&text.to_string()));
    }
    if let Some(text) = command.get_long_about() {
        command = command.clone().long_about(tr(&text.to_string()));
    }
    command = command.mut_args(|arg| {
        let mut translated = arg.clone();
        if let Some(text) = arg.get_help() {
            translated = translated.help(tr(&text.to_string()));
        }
        if let Some(text) = arg.get_long_help() {
            translated = translated.long_help(tr(&text.to_string()));
        }
        translated.help_heading(if arg.get_index().is_some() {
            tr("Arguments")
        } else {
            tr("Options")
        })
    });
    for sub in command.get_subcommands_mut() {
        *sub = localized(sub.clone());
    }
    command
        .subcommand_help_heading(tr("Commands"))
        .help_template(tr("{about-with-newline}\nUsage: {usage}\n\n{all-args}"))
}

pub fn report(error: clap::Error) -> std::process::ExitCode {
    use clap::error::{ContextKind as Context, ErrorKind as Kind};
    let code = std::process::ExitCode::from(error.exit_code() as u8);
    if matches!(
        error.kind(),
        Kind::DisplayHelp | Kind::DisplayVersion | Kind::DisplayHelpOnMissingArgumentOrSubcommand
    ) {
        let _ = error.print();
        return code;
    }
    let field = |kind| error.get(kind).map(ToString::to_string).unwrap_or_default();
    let argument = field(Context::InvalidArg);
    let value = field(Context::InvalidValue);
    let message = match error.kind() {
        Kind::InvalidSubcommand => trf!(
            "Unknown command '{command}'",
            command = field(Context::InvalidSubcommand)
        ),
        Kind::UnknownArgument => trf!("Unknown argument '{argument}'", argument),
        Kind::InvalidValue | Kind::ValueValidation => {
            trf!("Invalid value '{value}' for {argument}", value, argument)
        }
        Kind::MissingRequiredArgument => {
            trf!("Required arguments: {arguments}", arguments = argument)
        }
        Kind::MissingSubcommand => tr("A command is required"),
        Kind::ArgumentConflict => trf!(
            "{argument} cannot be used with {prior}",
            argument = argument,
            prior = field(Context::PriorArg)
        ),
        Kind::TooManyValues | Kind::TooFewValues | Kind::WrongNumberOfValues => {
            trf!("Wrong number of values for {argument}", argument)
        }
        Kind::InvalidUtf8 => tr("Command arguments must be UTF-8"),
        _ => tr("Invalid command arguments"),
    };
    eprintln!("fuze: {message}");
    if let Some(values) = error.get(Context::ValidValue) {
        eprintln!("{}", trf!("Accepted values: {values}", values));
    }
    if let Some(usage) = error.get(Context::Usage) {
        let usage = usage.to_string();
        eprintln!(
            "\n{} {}",
            tr("Usage:"),
            usage.strip_prefix("Usage: ").unwrap_or(&usage)
        );
    }
    eprintln!("{}", tr("Run 'fuze --help' for command help"));
    code
}
