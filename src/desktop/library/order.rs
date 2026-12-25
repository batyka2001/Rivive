//! Sort numbers follow CMenus::CDemoItem and the br_demo_* settings.
use super::Entry;
use anyhow::{Result, bail, ensure};
use serde_json::{Value, json};
use std::cmp::Ordering;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(in crate::desktop) struct Options {
    pub(super) key: u8,
    pub(super) reverse: bool,
    pub(super) fetch: bool,
}

impl Options {
    pub fn load(&mut self, v: &Value) {
        self.key = v["br_demo_sort"].as_u64().filter(|&n| n <= 3).unwrap_or(0) as u8;
        self.reverse = v["br_demo_sort_order"] == 1;
        self.fetch = v["br_demo_fetch_info"] == 1;
    }
    pub fn save(self, v: &mut Value) {
        v["br_demo_sort"] = json!(self.key);
        v["br_demo_sort_order"] = json!(u8::from(self.reverse));
        v["br_demo_fetch_info"] = json!(u8::from(self.fetch));
    }
    pub fn command(&mut self, name: &str, arg: &str) -> Result<String> {
        let max = match name {
            "br_demo_sort" => 3,
            "br_demo_sort_order" | "br_demo_fetch_info" => 1,
            _ => bail!("unknown demo browser option"),
        };
        let mut v = json!({});
        self.save(&mut v);
        if !arg.is_empty() {
            let n = arg.parse::<u8>()?;
            ensure!(n <= max, "{name} 0..{max}");
            v[name] = json!(n);
            self.load(&v);
        }
        Ok(format!("{name}  {}", v[name]))
    }
    pub(super) fn select(&mut self, key: u8) {
        self.reverse = self.key == key && !self.reverse;
        self.key = key;
    }
    pub(super) fn needs_all(self) -> bool {
        self.fetch || matches!(self.key, 1 | 2)
    }
    pub(super) fn compare(self, a: &Entry, b: &Entry) -> Ordering {
        let result = match self.key {
            1 | 2 => {
                let value = |e: &Entry| {
                    e.info.as_ref().map(|info| {
                        if self.key == 1 {
                            info.markers
                        } else {
                            info.header.seconds
                        }
                    })
                };
                match (value(a), value(b)) {
                    (Some(x), Some(y)) => x.cmp(&y),
                    (Some(_), None) => return Ordering::Less,
                    (None, Some(_)) => return Ordering::Greater,
                    _ => Ordering::Equal,
                }
            }
            3 => a.modified.cmp(&b.modified),
            _ => names(&a.filename, &b.filename),
        };
        if self.reverse {
            result.reverse()
        } else {
            result
        }
    }
}

// str_comp_filenames uses the length of digit runs before their byte order.
// No integer conversion, including for runs longer than 64 bits.
fn names(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.as_bytes(), b.as_bytes());
    while let (Some(&x), Some(&y)) = (a.first(), b.first()) {
        let (i, j, order) = if x.is_ascii_digit() && y.is_ascii_digit() {
            let digits = |v: &[u8]| v.iter().take_while(|c| c.is_ascii_digit()).count();
            let (i, j) = (digits(a), digits(b));
            (i, j, i.cmp(&j).then_with(|| a[..i].cmp(&b[..j])))
        } else {
            (1, 1, x.to_ascii_lowercase().cmp(&y.to_ascii_lowercase()))
        };
        if !order.is_eq() {
            return order;
        }
        (a, b) = (&a[i..], &b[j..]);
    }
    a.len().cmp(&b.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn natural_filenames() {
        let mut a = [
            "race10.demo",
            "RACE2.demo",
            "race1.demo",
            "race002.demo",
            "race02.demo",
        ];
        a.sort_by(|a, b| names(a, b));
        assert_eq!(
            a,
            [
                "race1.demo",
                "RACE2.demo",
                "race02.demo",
                "race10.demo",
                "race002.demo"
            ]
        );
        assert_eq!(names("D2X.demo", "d2x.demo"), Ordering::Equal);
        assert_eq!(names("D2X.demo", "d2a.demo"), Ordering::Greater);
        assert_eq!(
            names("race9999999999999999999999999999", "race2"),
            Ordering::Greater
        );
    }
    #[test]
    fn headers_and_config_roundtrip() -> Result<()> {
        let mut opt = Options::default();
        opt.select(2);
        assert!(!opt.reverse && opt.needs_all());
        opt.select(2);
        assert!(opt.reverse);
        opt.select(3);
        assert!(!opt.reverse && !opt.needs_all());
        for (key, arg) in [
            ("br_demo_fetch_info", "1"),
            ("br_demo_sort_order", "1"),
            ("br_demo_sort", "3"),
        ] {
            opt.command(key, arg)?;
            assert_eq!(opt.command(key, "")?, format!("{key}  {arg}"));
        }
        let mut saved = json!({});
        opt.save(&mut saved);
        let mut copy = Options::default();
        copy.load(&saved);
        assert_eq!(opt, copy);
        for (name, value) in [
            ("br_demo_sort", "4"),
            ("br_demo_sort", "-1"),
            ("br_demo_fetch_info", "2"),
            ("br_demo_sort_order", "9"),
        ] {
            assert!(opt.command(name, value).is_err());
            assert_eq!(opt, copy);
        }
        Ok(())
    }
}
