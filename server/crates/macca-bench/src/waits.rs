//! Le banc `timer` : ce que dure vraiment une attente sur ce système, celle qui cadence le fil des scripts du serveur
//! et les robots ; avec `--timer-1ms`, `--high-qos` ou les deux, à côté de la minuterie à haute résolution.

use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use crate::stats::summarize;
use crate::system::ns;

fn record(what: &str, request: Duration, n: usize, mut wait: impl FnMut(Duration)) {
    let mut durations = Vec::with_capacity(n);
    for _ in 0..n {
        let t = Instant::now();
        wait(request);
        durations.push(ns(t.elapsed()));
    }
    // En microsecondes ; la clé dit ce qui a été demandé.
    println!("attente_{what}_{}ms {}", request.as_millis(), summarize(&mut durations).us());
}

pub fn launch(n: usize) -> Result<(), String> {
    let (_send, queue) = channel::<()>();
    for ms in [1, 2, 5] {
        record("sleep", Duration::from_millis(ms), n, std::thread::sleep);
    }
    for ms in [2, 5, 20] {
        record("recv_timeout", Duration::from_millis(ms), n, |d| {
            let _ = queue.recv_timeout(d);
        });
    }
    #[cfg(windows)]
    {
        let m = crate::system::Timer::new().ok_or("minuterie à haute résolution refusée")?;
        for ms in [1, 2, 5] {
            record("minuterie_haute_resolution", Duration::from_millis(ms), n, |d| m.wait(d));
        }
    }
    Ok(())
}
