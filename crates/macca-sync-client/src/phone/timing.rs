//! Le changement de mode commande une courte recherche de l'objet, pas une lecture continue.

use super::*;

#[test]
fn checking_the_hand_speeds_up_only_during_a_transition() {
    let mut t = Teller::default();
    assert!(!t.check_items(0, 99));
    assert!(t.check_items(0, 100));
    t.observe(Some(Some(9)), 110);
    assert!(!t.check_items(100, 129));
    assert!(t.check_items(100, 130));
    t.saw_item(false);
    assert!(t.check_items(133, 166));
    t.saw_item(true);
    t.observe(Some(Some(1)), 170);
    t.refresh();
    t.observe(Some(Some(1)), 180);
    assert!(!t.check_items(166, 200));
    t.observe(Some(Some(5)), 220);
    assert!(t.check_items(166, 220));
    t.saw_item(false);
    t.observe(None, 245);
    assert!(!t.check_items(220, 254));
}

#[test]
fn a_missing_item_is_bounded_even_with_retries_and_reminders() {
    let mut t = Teller::default();
    let out = Some(Some(9));
    t.observe(out, 100);
    t.retry();
    t.observe(out, 1200);
    assert!(t.check_items(1550, 1599));
    assert!(!t.check_items(1550, 1600));
    t.observe(out, 6200);
    assert!(!t.check_items(6200, 6240));
    t.observe(None, 6300);
    assert!(t.check_items(6300, 6333));
}

#[derive(Default)]
struct Sample {
    ms: u64,
    mode: Option<Option<u8>>,
    held: Option<bool>,
}

fn frames(root: &std::path::Path, n: &str) -> Vec<Sample> {
    let poses = std::fs::read_to_string(root.join(format!("mirror-{n}.tsv"))).unwrap();
    let mut frames: Vec<_> = poses.lines().filter_map(|line| {
        let (ms, rest) = line.split_once('\t')?;
        rest.starts_with("moi\t").then(|| Sample { ms: ms.parse().unwrap(), ..Default::default() })
    }).collect();
    assert!(frames.windows(2).all(|f| f[0].ms < f[1].ms));
    let events = std::fs::read_to_string(root.join(format!("essais/journaux/phone-{n}.log.err"))).unwrap();
    let mut max = 0;
    for line in events.lines() {
        let phone = line.split_once("marionnettes : mon téléphone ").map(|(_, s)| s);
        let held = line.split_once("miroir : je tiens ").map(|(_, s)| s);
        if phone.is_none() && held.is_none() { continue; }
        // Même temps UTC que le TSV. Les trois essais durent quelques minutes.
        let value = |i, n| line.get(i..i+n).unwrap().parse::<u64>().unwrap();
        let time = ((value(11, 2) * 60 + value(14, 2)) * 60 + value(17, 2)) * 1000 + value(20, 3);
        let day = 86_400_000;
        let diff = |f: &Sample| {
            let d = (f.ms % day).abs_diff(time);
            d.min(day - d)
        };
        let f = frames.iter_mut().min_by_key(|f| diff(f)).unwrap();
        max = max.max(diff(f));
        if let Some(s) = phone {
            let mode = s.split_once(',').unwrap().0;
            f.mode = Some(if mode == "None" { None } else { Some(mode.strip_prefix("Some(").unwrap().strip_suffix(')').unwrap().parse().unwrap()) });
        }
        if let Some(s) = held {
            f.held = Some(s.contains("0x27ff07a669b198f4"));
        }
    }
    println!("phone-{n}, {} lectures, écart maximal du journal {max} ms", frames.len());
    assert!(max <= 20);
    frames
}

fn replay(frames: &[Sample], phase: u64, fast: bool) -> (usize, Vec<(bool, u64)>) {
    let mut t = Teller::default();
    let mut last = frames[0].ms - phase;
    let (mut mode, mut held, mut seen, mut edge) = (None, false, false, 0);
    let mut scans = 0;
    let mut delays = Vec::new();
    for sample in frames {
        if let Some(next) = sample.mode { mode = next; }
        if let Some(next) = sample.held && next != held {
            held = next;
            edge = sample.ms;
        }
        t.observe(mode.map(Some), sample.ms);
        if if fast { t.check_items(last, sample.ms) } else { sample.ms - last >= 100 } {
            last = sample.ms;
            scans += 1;
            t.saw_item(held);
            if seen != held {
                seen = held;
                delays.push((seen, last - edge));
            }
        }
    }
    (scans, delays)
}

#[test]
#[ignore = "traces locales des trois miroirs, MACCA_PHONE_TRACES"]
fn item_sampling_on_recorded_frames() {
    let root = std::path::PathBuf::from(std::env::var_os("MACCA_PHONE_TRACES").unwrap());
    let traces = ["01", "02", "03"].map(|n| frames(&root, n));
    for fast in [false, true] {
        let mut total = 0;
        let mut times = [Vec::new(), Vec::new()];
        for trace in &traces {
            for phase in 0..100 {
                let (scans, changes) = replay(trace, phase, fast);
                total += scans;
                for (is_out, ms) in changes { times[usize::from(is_out)].push(ms); }
            }
        }
        println!("Lecture rapprochée {fast}, {total} lectures sur 100 décalages initiaux");
        for (i, values) in times.iter_mut().enumerate() {
            values.sort_unstable();
            let n = values.len();
            println!("{} changements {n}, moyenne {:.2} ms, médiane {}, p95 {}, max {}",
                ["rangement", "sortie"][i], values.iter().sum::<u64>() as f64 / n as f64,
                values[n / 2], values[(n - 1) * 95 / 100], values[n - 1]);
            assert_eq!(n, [1500, 1700][i]);
        }
    }
}
