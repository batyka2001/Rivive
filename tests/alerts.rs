mod support;
use anyhow::{Context, Result, ensure};
use rivive::{Client, Config, Input, State};
use std::{
    fs,
    thread::sleep,
    time::{Duration, Instant},
};

fn wait(
    main: &mut Client,
    mut dummy: Option<&mut Client>,
    done: impl Fn(&Client, Option<&Client>) -> bool,
) -> Result<()> {
    let start = Instant::now();
    while !done(main, dummy.as_deref()) {
        ensure!(
            start.elapsed() < Duration::from_secs(8),
            "waiting for alert or snapshot"
        );
        main.update(&Input::default())?;
        if let Some(d) = dummy.as_deref_mut() {
            d.update_dummy(&Input::default(), main)?;
        }
        sleep(Duration::from_millis(3));
    }
    Ok(())
}

#[test]
#[ignore = "requires DDNET_SERVER"]
fn directed_alerts_server_broadcast_and_demo() -> Result<()> {
    let (server, addr) = support::start()?;
    let fifo = server.1.join("test.fifo");
    let mut main = Client::connect(
        addr,
        Config {
            cache: None,
            ..Default::default()
        },
    )?;
    wait(&mut main, None, |c, _| c.state() == State::Online)?;
    let mut dummy = main.connect_dummy()?;
    wait(&mut main, Some(&mut dummy), |_, d| {
        d.unwrap().state() == State::Online
    })?;
    let dummy_id = dummy
        .snapshot()
        .and_then(|s| s.local_id())
        .context("dummy id")?;
    let demo = server.1.join("alerts.demo");
    main.start_recording(&demo)?;
    fs::write(&fifo, "server_alert Checkpoint\n")?;
    wait(&mut main, Some(&mut dummy), |m, d| {
        m.alert.is_some() && d.unwrap().alert.is_some()
    })?;
    assert!(
        main.alert
            .as_ref()
            .is_some_and(|a| !a.moderator && a.message == "Checkpoint")
    );
    fs::write(&fifo, format!("mod_alert {dummy_id} Private\n"))?;
    wait(&mut main, Some(&mut dummy), |_, d| {
        d.unwrap().alert.as_ref().is_some_and(|a| a.moderator)
    })?;
    assert_eq!(dummy.alert.as_ref().unwrap().message, "Private");
    assert_eq!(main.alert.as_ref().unwrap().message, "Checkpoint");
    let tick = main.snapshot().unwrap().tick;
    wait(&mut main, Some(&mut dummy), |m, _| {
        m.snapshot().unwrap().tick >= tick + 10
    })?;
    main.stop_recording()?;
    let mut replay = Client::open_demo(&demo, Config::default())?;
    while replay.step_demo()? {}
    assert!(
        replay
            .alert
            .as_ref()
            .is_some_and(|a| !a.moderator && a.message == "Checkpoint")
    );
    Ok(())
}
