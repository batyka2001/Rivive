use super::*;
use anyhow::ensure;
use rivive::Contacts;
use serde_json::{Value, json};

pub fn encoded(c: &Contacts) -> Value {
    Value::Array(
        c.entries()
            .map(|(name, clan)| {
                if clan.is_empty() {
                    json!(name)
                } else {
                    json!([name, clan])
                }
            })
            .collect(),
    )
}
pub fn decoded(v: &Value, ignore_clan: bool) -> Contacts {
    let mut list = Contacts::default();
    list.ignore_clan = ignore_clan;
    for entry in v.as_array().into_iter().flatten().take(4096) {
        if let Some(name) = entry.as_str() {
            let _ = list.add(name, "");
        } else if let Some([name, clan]) = entry.as_array().map(Vec::as_slice)
            && let (Some(name), Some(clan)) = (name.as_str(), clan.as_str())
        {
            let _ = list.add(name, clan);
        }
    }
    list
}

pub(super) fn fields(arg: &str) -> Result<Vec<String>> {
    let mut words = Vec::new();
    let mut chars = arg.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_whitespace() {
            continue;
        }
        let mut word = String::new();
        if c == '"' {
            loop {
                match chars.next().context("missing closing quote")? {
                    '"' => break,
                    '\\' if matches!(chars.peek(), Some('"' | '\\')) => {
                        word.push(chars.next().unwrap())
                    }
                    c => word.push(c),
                }
            }
            ensure!(
                chars.peek().is_none_or(|c| c.is_whitespace()),
                "missing space"
            );
        } else {
            word.push(c);
            while chars.peek().is_some_and(|c| !c.is_whitespace()) {
                word.push(chars.next().unwrap());
            }
        }
        words.push(word);
        ensure!(words.len() <= 2, "use quotes around names with spaces");
    }
    Ok(words)
}

impl App {
    fn publish_foes(&mut self) {
        if let Some(c) = self.client.as_mut() {
            c.set_foes(self.config.foes.clone());
        }
        if let Some(d) = self.dummy.as_mut() {
            d.client.set_foes(self.config.foes.clone());
        }
    }
    pub(super) fn contact_command(&mut self, cmd: &str, arg: &str) -> Result<()> {
        if cmd == "cl_friends_ignore_clan" {
            if !arg.is_empty() {
                ensure!(matches!(arg, "0" | "1"), "cl_friends_ignore_clan 0 / 1");
                self.browser.friends.ignore_clan = arg == "1";
                self.config.foes.ignore_clan = arg == "1";
                self.publish_foes();
                self.browser.search();
            }
            self.console
                .print(format!("{cmd}  {}", u8::from(self.config.foes.ignore_clan)));
            return Ok(());
        }
        if matches!(
            cmd,
            "add_favorite" | "remove_favorite" | "begin_favorite_group" | "end_favorite_group"
        ) {
            self.browser.favorites.command(cmd, &fields(arg)?)?;
            if cmd == "remove_favorite" {
                self.browser.cancel_probes();
            }
            self.browser.search();
            self.console.print(format!("{cmd}  {arg}"));
            return Ok(());
        }
        if matches!(cmd, "add_favorite_skin" | "remove_favorite_skin") {
            let skin = binds::unquote(arg);
            ensure!(
                !skin.is_empty()
                    && skin.len() <= 23
                    && !skin.contains(['/', '\\'])
                    && !skin.chars().any(char::is_control),
                "invalid skin"
            );
            if cmd == "add_favorite_skin" {
                self.favorite_skins.insert(skin.to_owned());
            } else {
                self.favorite_skins.remove(skin);
            }
            self.console.print(format!("{cmd}  {skin}"));
            return Ok(());
        }
        let foe = cmd.contains("foe");
        let list = if foe {
            &mut self.config.foes
        } else {
            &mut self.browser.friends
        };
        let words = fields(arg)?;
        if matches!(cmd, "friends" | "foes") {
            ensure!(words.is_empty(), "{cmd}");
            self.console
                .print(format!("{cmd}   {}", list.entries().count()));
            for (name, clan) in list.entries() {
                self.console.print(format!("{name:?}  {clan:?}"));
            }
            return Ok(());
        }
        let name = words.first().context("name [clan]")?;
        let clan = words.get(1).map_or("", String::as_str);
        ensure!(!foe || !name.trim().is_empty(), "missing player name");
        if cmd.starts_with("add_") {
            list.add(name, clan)?;
        } else {
            ensure!(list.remove(name, clan), "contact not found");
        }
        if foe {
            self.publish_foes();
        } else {
            self.browser.search();
        }
        self.console.print(format!("{cmd}   {name:?}  {clan:?}"));
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contacts_migrate_preserve_quoted_names_and_skip_bad_rows() -> Result<()> {
        let list = decoded(
            &json!(["Name", ["Tee Name", "A B"], ["", "Club"], false, ["oops"]]),
            false,
        );
        assert!(list.contains("Name", "") && !list.contains("Name", "x"));
        assert!(list.contains("Tee Name", "A B"));
        assert!(list.contains("someone", "Club"));
        let saved = encoded(&list);
        let copy = decoded(&saved, true);
        assert_eq!(copy.entries().count(), 3);
        assert!(copy.contains("Name", "x"));
        assert_eq!(fields(r#""A \"tee\"" "B C""#)?, ["A \"tee\"", "B C"]);
        assert!(fields("\"oops").is_err());
        assert!(fields("a b c").is_err());
        Ok(())
    }
}
