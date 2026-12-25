//! Compare server list freshness before latency, as in CChooseMaster.
//! A previously chosen master gets the first request on ordinary refreshes.
use super::*;

const UNKNOWN: i64 = 31_415_927;
const LIMIT: u64 = 16 * 1024 * 1024;

fn age(date: Option<&str>, modified: Option<&str>) -> i64 {
    let parse = |v: &str| chrono::DateTime::parse_from_rfc2822(v).ok();
    date.and_then(parse)
        .zip(modified.and_then(parse))
        .map(|(d, m)| d.signed_duration_since(m).num_seconds())
        .filter(|s| (0..UNKNOWN).contains(s))
        .unwrap_or(UNKNOWN)
}

fn bucket(seconds: i64) -> i64 {
    i64::from(seconds >= 15) + i64::from(seconds >= 60) + i64::from(seconds >= 300) + seconds / 3600
}

struct List {
    entries: Vec<Entry>,
    age: i64,
    elapsed: Duration,
}

fn request(agent: &ureq::Agent, url: &str) -> Result<List> {
    let start = Instant::now();
    let response = agent.get(url).call()?;
    ensure!(response.status() == 200, "unexpected server list status");
    let age = age(response.header("Date"), response.header("Last-Modified"));
    let mut data = Vec::new();
    response
        .into_reader()
        .take(LIMIT + 1)
        .read_to_end(&mut data)?;
    ensure!(data.len() as u64 <= LIMIT, "server list too large");
    let elapsed = start.elapsed();
    Ok(List {
        entries: parse(&data)?,
        age,
        elapsed,
    })
}

fn choose(preferred: u8, fetch: impl Fn(u8) -> Result<List> + Sync) -> Result<(Vec<Entry>, u8)> {
    let mut best = None;
    if (1..=4).contains(&preferred)
        && let Ok(list) = fetch(preferred)
    {
        if list.age <= 300 {
            return Ok((list.entries, preferred));
        }
        best = Some((list, preferred));
    }
    let mut error = String::new();
    // Fetch at most once per mirror. Keep the stale list as a fallback.
    std::thread::scope(|scope| {
        let (tx, rx) = mpsc::channel();
        let fetch = &fetch;
        for index in (1..=4).filter(|&i| i != preferred) {
            let tx = tx.clone();
            scope.spawn(move || {
                let _ = tx.send((index, fetch(index)));
            });
        }
        drop(tx);
        for (index, result) in rx {
            let list = match result {
                Ok(list) => list,
                Err(e) => {
                    error = e.to_string();
                    continue;
                }
            };
            if best.as_ref().is_none_or(|(prev, _)| {
                (bucket(list.age), list.elapsed) < (bucket(prev.age), prev.elapsed)
            }) {
                best = Some((list, index));
            }
        }
    });
    let (list, index) = best.with_context(|| format!("Server list unavailable: {error}"))?;
    Ok((list.entries, index))
}

pub(super) fn fetch_from(preferred: u8) -> Result<(Vec<Entry>, u8)> {
    let agent = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(8))
        .timeout_connect(Duration::from_secs(3))
        .build();
    choose(preferred, |i| request(&agent, &master_url(i)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
    };

    #[test]
    fn freshness_boundaries_and_unknown_dates() {
        let date = Some("Thu, 24 Dec 2026 04:12:50 GMT");
        assert_eq!(age(date, Some("Thu, 24 Dec 2026 04:12:35 GMT")), 15);
        assert_eq!(age(date, Some("Thu, 24 Dec 2026 04:12:51 GMT")), UNKNOWN);
        assert_eq!(age(date, None), UNKNOWN);
        assert_eq!(age(Some("invalid"), date), UNKNOWN);
        assert_eq!(
            [0, 14, 15, 59, 60, 299, 300, 3599, 3600, 7200].map(bucket),
            [0, 0, 1, 1, 2, 2, 3, 3, 4, 5]
        );
    }

    fn list(age: i64, ms: u64) -> List {
        List {
            age,
            elapsed: Duration::from_millis(ms),
            entries: vec![],
        }
    }

    #[test]
    fn prefer_fresh_then_fast_and_keep_stale_fallback() -> Result<()> {
        let select = |i| match i {
            1 => Ok(list(302, 1)),
            2 => Ok(list(15, 2)),
            3 => Ok(list(13, 40)),
            _ => Ok(list(1, 80)),
        };
        assert_eq!(choose(0, select)?.1, 3);
        assert_eq!(choose(1, select)?.1, 3);
        assert_eq!(
            choose(2, |i| {
                assert_eq!(i, 2);
                Ok(list(300, 70))
            })?
            .1,
            2
        );
        assert_eq!(
            choose(1, |i| {
                ensure!(i == 1, "offline");
                Ok(list(301, 9))
            })?
            .1,
            1
        );
        assert_eq!(
            choose(2, |i| {
                ensure!(i == 4, "unavailable");
                Ok(list(UNKNOWN, 6))
            })?
            .1,
            4
        );
        assert!(choose(0, |_| bail!("offline")).is_err());
        Ok(())
    }

    #[test]
    fn loopback_mirrors_reject_bad_lists_and_measure_actual_headers() -> Result<()> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let addr = listener.local_addr()?;
        let server = std::thread::spawn(move || -> Result<()> {
            for _ in 0..4 {
                let (mut socket, _) = listener.accept()?;
                socket.set_read_timeout(Some(Duration::from_secs(2)))?;
                let mut lines = BufReader::new(&socket).lines();
                let line = lines.next().unwrap()?;
                for header in lines {
                    if header?.is_empty() {
                        break;
                    }
                }
                let (modified, body) = match line.split_whitespace().nth(1).unwrap() {
                    "/1" => (
                        "04:00:00",
                        r#"{"servers":[{"addresses":["tw-0.6+udp://127.0.0.1:8303"],"info":{"name":"Stale"}}]}"#,
                    ),
                    "/2" => ("04:12:50", "bad json"),
                    "/3" => (
                        "04:12:45",
                        r#"{"servers":[{"addresses":["tw-0.7+udp://127.0.0.1:8304"],"info":{"name":"New"}}]}"#,
                    ),
                    _ => ("04:12:49", r#"{"servers":[]}"#),
                };
                write!(
                    socket,
                    "HTTP/1.1 200 OK\r\nDate: Thu, 24 Dec 2026 04:12:50 GMT\r\nLast-Modified: Thu, 24 Dec 2026 {modified} GMT\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )?;
            }
            Ok(())
        });
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(3))
            .build();
        let (entries, selected) = choose(1, |i| request(&agent, &format!("http://{addr}/{i}")))?;
        server.join().unwrap()?;
        assert_eq!(selected, 3);
        assert_eq!(entries[0].name, "New");
        assert!(entries[0].sixup);
        Ok(())
    }
}
