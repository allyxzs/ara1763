use ara1763::grafico::grafico_svg;
use ara1763::nucleo::{analyze, demo_bout, demo_json, parse_input};
use ara1763::web::{handle, PAGE};

#[test]
fn demo_bout_state() {
    let r = analyze(&demo_bout());
    assert_eq!(r.needed_you, 4);
    assert_eq!(r.needed_opponent, 6);
    assert_eq!(r.best_action, "act_attack");
    assert_eq!(r.recommendation, "rec_press");
}

#[test]
fn rates_and_efficiency() {
    let r = analyze(&demo_bout());
    assert!((r.rates[0] - 37.5).abs() < 0.01);
    assert!((r.efficiency - 11.0 / 34.0 * 100.0).abs() < 0.01);
}

#[test]
fn finished_bout_is_decided() {
    let mut b = demo_bout();
    b.score_you = 15;
    let r = analyze(&b);
    assert_eq!(r.needed_you, 0);
    assert_eq!(r.win_chance, 100.0);
    assert_eq!(r.recommendation, "rec_done");
}

#[test]
fn behind_changes_tactic() {
    let mut b = demo_bout();
    b.score_you = 5;
    b.score_opponent = 11;
    assert_eq!(analyze(&b).recommendation, "rec_chase");
}

#[test]
fn parse_example_json() {
    let b = parse_input("{\"target\":15,\"scoreYou\":11,\"scoreOpponent\":9,\"attacks\":16,\"landedAttacks\":6}");
    assert_eq!(b.score_you, 11);
    assert_eq!(b.landed_attacks, 6);
}

#[test]
fn chart_is_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("<svg"));
    assert_eq!(demo_json(), demo_json());
}

#[test]
fn health_and_routes() {
    let (code, _, body) = handle("GET", "/api/health", "");
    assert_eq!(code, 200);
    assert_eq!(body, "{\"ok\":true,\"agente\":\"ara1763\",\"porta\":17630}");
    assert_eq!(handle("GET", "/api/demo", "").0, 200);
    assert_eq!(handle("POST", "/api/analyze", "{\"scoreYou\":3}").0, 200);
    assert_eq!(handle("POST", "/api/analyze", "nope").0, 400);
    assert_eq!(handle("GET", "/nope", "").0, 404);
}

#[test]
fn trilingual_page() {
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "localStorage.getItem(\"ara1763-lang\") || \"en\"",
                   "\"title\"", "\"disclaimerText\""] {
        assert!(PAGE.contains(needle), "missing {}", needle);
    }
    // Each language block carries the same number of keys: count a few anchors.
    for key in ["\"subtitle\":", "\"calculate\":", "\"footer\":"] {
        assert_eq!(PAGE.matches(key).count(), 3, "key {} in 3 languages", key);
    }
}

#[test]
fn readmes_exist_and_link() {
    let en = std::fs::read_to_string("README.md").expect("README.md");
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
    assert!(std::path::Path::new("README.pt-BR.md").exists());
    assert!(std::path::Path::new("README.es.md").exists());
    assert!(en.contains("assets/demo.gif"));
}
