//! Port of Vencord's CustomCommands: your own commands, listed with
//! Discord's built-in ones when the message starts with "/". Picking one
//! puts its text in the message box, ready to send or add to.

use crate::{Plugin, PluginMeta, SettingDef};

pub const ID: &str = "CustomCommands";

pub struct CustomCommands;

impl Plugin for CustomCommands {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "CustomCommands",
            description: "Allows you to create custom slash commands / tags.",
            authors: &["RustCord"],
            vencord_equivalent: Some("CustomCommands"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::text(
            "commands",
            "Commands",
            "One per line: `name => text`. `\\n` in the text starts a new line. Names are lowercase, without spaces, up to 32 characters. Blank lines and `//` comments are ignored.",
            "hello => Hello there!",
            true,
        )]
    }
}

/// A command as the list shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub name: String,
    pub text: String,
}

/// The commands in the `commands` setting, the first of each name kept.
pub fn parse(setting: &str) -> Vec<Command> {
    let mut out: Vec<Command> = Vec::new();
    for line in setting.lines().map(str::trim) {
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        let Some((name, text)) = line.split_once("=>") else { continue };
        let name = name.trim().trim_start_matches('/').to_lowercase();
        let text = text.trim().replace("\\n", "\n");
        let valid = (1..=32).contains(&name.chars().count()) && !name.contains(char::is_whitespace);
        if valid && !text.is_empty() && !out.iter().any(|c| c.name == name) {
            out.push(Command { name, text });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert!(!CustomCommands.meta().default_enabled);
    }

    #[test]
    fn reads_the_commands() {
        let list = parse("// mine\nhello => Hello there!\n\n/Rules => Be nice.\\nNo spam.\nbad name => x\nempty =>\nhello => again\nnot a command");
        assert_eq!(
            list,
            vec![
                Command { name: "hello".into(), text: "Hello there!".into() },
                Command { name: "rules".into(), text: "Be nice.\nNo spam.".into() },
            ]
        );
    }
}
