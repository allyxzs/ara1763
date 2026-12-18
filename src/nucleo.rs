//! Fencing bout core: score state, blade-action efficiency, a simple
//! win-chance heuristic and the next tactic. No external crates.

#[derive(Clone, Debug)]
pub struct Bout {
    pub target: i64,
    pub score_you: i64,
    pub score_opponent: i64,
    pub attacks: i64,
    pub landed_attacks: i64,
    pub parries: i64,
    pub landed_parries: i64,
    pub ripostes: i64,
    pub landed_ripostes: i64,
}

#[derive(Clone, Debug)]
pub struct Report {
    pub needed_you: i64,
    pub needed_opponent: i64,
    pub win_chance: f64,
    pub efficiency: f64,
    pub tempo: &'static str,
    pub best_action: &'static str,
    pub distance_cue: &'static str,
    pub recommendation: &'static str,
    pub rates: [f64; 3],
}

pub fn demo_bout() -> Bout {
    Bout { target: 15, score_you: 11, score_opponent: 9,
           attacks: 16, landed_attacks: 6, parries: 10, landed_parries: 3,
           ripostes: 8, landed_ripostes: 2 }
}

fn rate(landed: i64, tried: i64) -> f64 {
    if tried <= 0 { 0.0 } else { landed as f64 / tried as f64 * 100.0 }
}

pub fn analyze(b: &Bout) -> Report {
    let target = b.target.clamp(1, 45);
    let needed_you = (target - b.score_you).max(0);
    let needed_opponent = (target - b.score_opponent).max(0);
    let rates = [rate(b.landed_attacks, b.attacks),
                 rate(b.landed_parries, b.parries),
                 rate(b.landed_ripostes, b.ripostes)];
    let tried = b.attacks + b.parries + b.ripostes;
    let landed = b.landed_attacks + b.landed_parries + b.landed_ripostes;
    let efficiency = rate(landed, tried);
    // Heuristic: score gap scaled by how close the bout is to the target.
    let gap = (b.score_you - b.score_opponent) as f64;
    let progress = ((b.score_you + b.score_opponent) as f64 / (2.0 * target as f64)).clamp(0.0, 1.0);
    let mut win = 50.0 + gap * (6.0 + 10.0 * progress) + (efficiency - 30.0) * 0.25;
    if needed_you == 0 { win = 100.0; }
    if needed_opponent == 0 && needed_you > 0 { win = 0.0; }
    let win_chance = win.clamp(1.0, 99.0).max(if needed_you == 0 { 100.0 } else { 0.0 });
    let tempo = if b.attacks >= b.parries + b.ripostes { "attacking" }
        else if b.parries >= b.attacks { "defensive" } else { "balanced" };
    let landed_counts = [b.landed_attacks, b.landed_parries, b.landed_ripostes];
    let best_action = if landed == 0 { "act_none" }
        else if landed_counts[0] >= landed_counts[1] && landed_counts[0] >= landed_counts[2] { "act_attack" }
        else if landed_counts[1] >= landed_counts[2] { "act_parry" } else { "act_riposte" };
    let distance_cue = if best_action == "act_attack" { "dist_long" }
        else if best_action == "act_parry" { "dist_close" } else { "dist_reset" };
    let recommendation = if needed_you == 0 || needed_opponent == 0 { "rec_done" }
        else if gap > 0.0 { "rec_press" } else if gap < 0.0 { "rec_chase" } else { "rec_level" };
    Report { needed_you, needed_opponent, win_chance, efficiency, tempo,
             best_action, distance_cue, recommendation, rates }
}

fn num_after(text: &str, key: &str) -> Option<i64> {
    let pat = format!("\"{}\"", key);
    let i = text.find(&pat)? + pat.len();
    let rest = &text[i..];
    let colon = rest.find(':')?;
    let s = rest[colon + 1..].trim_start();
    let end = s.find(|c: char| !(c.is_ascii_digit() || c == '-')).unwrap_or(s.len());
    s[..end].parse::<i64>().ok()
}

/// Parse the flat JSON object used by the example file and the web form.
pub fn parse_input(text: &str) -> Bout {
    let d = demo_bout();
    Bout {
        target: num_after(text, "target").unwrap_or(d.target),
        score_you: num_after(text, "scoreYou").unwrap_or(d.score_you),
        score_opponent: num_after(text, "scoreOpponent").unwrap_or(d.score_opponent),
        attacks: num_after(text, "attacks").unwrap_or(d.attacks),
        landed_attacks: num_after(text, "landedAttacks").unwrap_or(d.landed_attacks),
        parries: num_after(text, "parries").unwrap_or(d.parries),
        landed_parries: num_after(text, "landedParries").unwrap_or(d.landed_parries),
        ripostes: num_after(text, "ripostes").unwrap_or(d.ripostes),
        landed_ripostes: num_after(text, "landedRipostes").unwrap_or(d.landed_ripostes),
    }
}

pub fn report_json(b: &Bout, r: &Report) -> String {
    format!(
        "{{\"metrics\":[{{\"k\":\"left\",\"v\":\"{}\"}},{{\"k\":\"win\",\"v\":\"{:.0}%\"}},{{\"k\":\"eff\",\"v\":\"{:.0}%\"}},{{\"k\":\"tempo\",\"v\":\"{}\"}}],\
\"rows\":[{{\"k\":\"neededOpp\",\"v\":\"{}\"}},{{\"k\":\"best\",\"v\":\"@{}\"}},{{\"k\":\"distance\",\"v\":\"@{}\"}},{{\"k\":\"recommendation\",\"v\":\"@{}\"}}],\
\"table\":{{\"headers\":[\"action\",\"tried\",\"landed\",\"rate\"],\"rows\":[[\"@act_attack\",\"{}\",\"{}\",\"{:.0}\"],[\"@act_parry\",\"{}\",\"{}\",\"{:.0}\"],[\"@act_riposte\",\"{}\",\"{}\",\"{:.0}\"]]}},\
\"notes\":[\"note_mask\",\"note_distance\"],\
\"hero\":{{\"labels\":[\"Attack\",\"Parry\",\"Riposte\"],\"values\":[{},{},{}]}}}}",
        r.needed_you, r.win_chance, r.efficiency, r.tempo,
        r.needed_opponent, r.best_action, r.distance_cue, r.recommendation,
        b.attacks, b.landed_attacks, r.rates[0],
        b.parries, b.landed_parries, r.rates[1],
        b.ripostes, b.landed_ripostes, r.rates[2],
        b.landed_attacks, b.landed_parries, b.landed_ripostes)
}

pub fn demo_json() -> String {
    let b = demo_bout();
    report_json(&b, &analyze(&b))
}
