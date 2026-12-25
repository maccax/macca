//! Les portraits de studio : quatre places pour toutes les ressources, un portrait à la fois, et chaque place revient. Le studio du jeu se bloque pour de bon si on lui en demande trop.

use super::Bench;

const KEYS: [u32; 4] = [0x4d43_5031, 0x4d43_5032, 0x4d43_5033, 0x4d43_5034];

fn bench() -> Bench {
    let mut b = Bench::new();
    b.simple("photos", "", "");
    b.simple("voisine", "", "");
    b.launch_client_alone();
    b.lines();
    asked(&b);
    b
}

/// Les numéros demandés au studio depuis la dernière lecture, et l'expression.
fn asked(b: &Bench) -> Vec<String> {
    let all = std::mem::take(&mut *b.host.screen.lock().unwrap());
    all.iter().filter_map(|l| l.strip_prefix("portrait ")).map(|l| l.split(" de ").next().unwrap_or_default().to_owned() + l.rsplit(' ').next().unwrap_or_default()).collect()
}

fn made(b: &Bench, place: usize, image: u64) {
    b.host.portraits.lock().unwrap().insert(KEYS[place], image);
    b.round();
}

fn order(b: &Bench, resource: &str, name: &str, more: &str) {
    b.client_side::<()>(resource, &format!("CreateThread(function() local p = CreatePedPortrait(PlayerPedId(){more}) print('{name}', p) last = p end)"));
    b.round();
}

#[test]
fn portraits_are_made_one_at_a_time_and_each_place_comes_back() {
    let b = bench();
    for (resource, name) in [("photos", "a"), ("photos", "b"), ("photos", "c"), ("voisine", "d")] {
        order(&b, resource, name, ", 'friendly'");
    }
    b.rounds(3);
    assert_eq!(asked(&b), ["4d435031(1)"], "un seul à la fois");
    let said = b.client_side::<String>("voisine", "local ok, e = pcall(function() return coroutine.wrap(function() CreatePedPortrait(PlayerPedId()) end)() end) return tostring(e)");
    assert!(said.contains("four portraits at once"), "{said}");
    made(&b, 0, 0xb92d_e67c_cbdd_bc12);
    b.rounds(2);
    assert_eq!((b.lines(), asked(&b).len()), (vec!["[photos] a\t1".to_owned()], 0), "le studio souffle avant le suivant");
    b.advance(600);
    assert_eq!(asked(&b), ["4d435032(1)"]);
    for (place, name) in [(1, "photos] b\t2"), (2, "photos] c\t3"), (3, "voisine] d\t4")] {
        made(&b, place, 7 + place as u64);
        b.rounds(2);
        assert_eq!(b.lines(), [format!("[{name}")]);
        b.advance(600);
    }
    // Une place rendue sert de nouveau : la même, et l'image d'avant ne compte pas pour la nouvelle.
    b.client_side::<()>("photos", "DeletePedPortrait(1)");
    asked(&b);
    order(&b, "voisine", "e", "");
    b.rounds(2);
    assert_eq!((asked(&b), b.lines().len()), (vec!["4d435031(0)".to_owned()], 0), "elle attend la nouvelle image");
    made(&b, 0, 0xa596);
    b.rounds(2);
    assert_eq!(b.lines(), ["[voisine] e\t5"]);
    // La ressource s'arrête : ses places se libèrent, celles de l'autre restent.
    b.client.as_ref().unwrap().engine().stop("photos");
    let drawn = |id: i64| b.client_side::<bool>("voisine", &format!("return DrawPedPortrait({id}, 0.5, 0.5, 0.1, 0.2)"));
    assert_eq!([2, 3, 4, 5].map(drawn), [false, false, true, true]);
}

#[test]
fn a_portrait_that_never_comes_gives_zero_and_the_next_one_goes_on() {
    let b = bench();
    order(&b, "photos", "a", "");
    order(&b, "photos", "b", "");
    for _ in 0..22 {
        b.advance(1000);
    }
    let said = b.lines();
    assert!(said.iter().any(|l| l.contains("did not make this portrait")) && said.contains(&"[photos] a\t0".to_owned()), "{said:#?}");
    assert_eq!(asked(&b).len(), 2, "le suivant a son tour");
    made(&b, 1, 5);
    b.rounds(2);
    assert_eq!(b.lines(), ["[photos] b\t2"]);
    let error = b.client_side::<String>("photos", "local ok, e = pcall(CreatePedPortrait, PlayerPedId(), 'happy') return tostring(e)");
    assert!(error.contains("'serious', 'friendly', 'neutral' or 'aggressive'"), "{error}");
}
