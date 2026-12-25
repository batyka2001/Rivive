//! Compare the real browser pipeline against the supplied C++ implementation.
//! Regenerate expected rows with tests/browser_reference.py.
use super::*;

fn server(port: usize, info: Value) -> Value {
    json!({
        "addresses":[format!("tw-0.6+udp://127.0.0.1:{port}")], "info":info,
    })
}

fn entries(servers: &[Value]) -> Result<Vec<Entry>> {
    parse(&serde_json::to_vec(&json!({"servers":servers}))?)
}

#[test]
fn original_browser_reference() -> Result<()> {
    let mut browser = Browser::default();
    browser.friends.add("Pal", "")?;
    let roster = entries(&[server(
        8303,
        json!({"name":"Roster","max_clients":64,"clients":[
            {"name":"Runner","is_player":true},
            {"name":"(connecting)","is_player":true},
            {"name":"(connecting)","is_player":false},
            {"name":"(connecting)","clan":"Other","is_player":false},
            {"name":"Watcher","is_player":false}
        ]}),
    )])?
    .remove(0);
    let mut servers = Vec::new();
    let mut measurements = Vec::new();
    let mut counts = [0; 4];
    for line in include_str!("../../../tests/fixtures/ddnet_browser_81a2cb137.txt").lines() {
        let fields = line.split_whitespace().collect::<Vec<_>>();
        match fields.as_slice() {
            ["D", name, map, mode, players, ping, friends, favorite] => {
                let friends = friends.parse::<usize>()?;
                let clients: Vec<_> = (0..players.parse::<usize>()?)
                    .map(|i| json!({"name":if i < friends {"Pal"} else {"Guest"}}))
                    .collect();
                servers.push(server(
                    8303 + servers.len(),
                    json!({
                        "name":name,"map":{"name":map},"game_type":mode,"max_clients":64,"clients":clients
                    }),
                ));
                measurements.push((ping.parse::<u128>()?, *favorite == "1"));
                counts[0] += 1;
            }
            ["S", key, order, expected @ ..] => {
                if browser.entries.is_empty() {
                    browser.entries = entries(&servers)?;
                    for (i, (entry, &(ms, favorite))) in
                        browser.entries.iter_mut().zip(&measurements).enumerate()
                    {
                        assert_eq!(entry.address.port() as usize, 8303 + i);
                        entry.ping = Ping::Measured(ms);
                        if favorite {
                            browser.favorites.toggle(&entry.addresses, entry.sixup);
                        }
                    }
                }
                browser.sort = Sort::ALL[key.parse::<usize>()?];
                browser.order = order.parse()?;
                browser.search();
                let expected: Vec<_> = expected
                    .iter()
                    .map(|v| v.parse::<usize>().unwrap())
                    .collect();
                assert_eq!(browser.filtered, expected, "{line}");
                counts[1] += 1;
            }
            ["E", a, b, ms] => {
                let ping = Location::parse(a).estimate(Location::parse(b));
                assert_eq!(ping.millis().unwrap_or(999), ms.parse::<u128>()?, "{line}");
                counts[2] += 1;
            }
            ["F", spectators, connecting, expected] => {
                browser.filters.br_filter_spectators = *spectators == "1";
                browser.filters.br_filter_connecting_players = *connecting == "1";
                assert_eq!(
                    browser.filters.count(&roster),
                    expected.parse::<usize>()?,
                    "{line}"
                );
                counts[3] += 1;
            }
            _ => bail!("invalid DDNet browser reference row {line}"),
        }
    }
    assert_eq!(counts, [9, 21, 121, 4]);
    Ok(())
}
