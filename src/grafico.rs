//! Deterministic SVG chart from the demo bout.
use crate::nucleo::demo_bout;
pub fn grafico_svg() -> String {
    let b = demo_bout();
    let labels = ["Attack", "Parry", "Riposte"];
    let values = [b.landed_attacks, b.landed_parries, b.landed_ripostes];
    let mx = *values.iter().max().unwrap_or(&1) as f64;
    let bw = 760.0 / values.len() as f64;
    let mut bars = String::new();
    for (i, (lab, v)) in labels.iter().zip(values.iter()).enumerate() {
        let h = 24.0 + *v as f64 / mx * 250.0;
        let x = 30.0 + i as f64 * bw;
        let w = bw - 18.0;
        bars.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"10\" fill=\"#f472b6\" opacity=\"{:.2}\"/>\
<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#eef2f8\" font-size=\"17\" font-weight=\"700\" text-anchor=\"middle\">{}</text>\
<text x=\"{:.1}\" y=\"356\" fill=\"#9fb0c3\" font-size=\"14\" text-anchor=\"middle\">{}</text>",
            x, 330.0 - h, w, h, 0.45 + 0.5 * *v as f64 / mx,
            x + w / 2.0, 318.0 - h, v, x + w / 2.0, lab));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 820 380\" role=\"img\" aria-label=\"Landed touches by action\">\
<rect width=\"820\" height=\"380\" rx=\"24\" fill=\"#0b101c\"/>\
<text x=\"30\" y=\"42\" fill=\"#eef2f8\" font-size=\"24\" font-weight=\"800\">ARA 1763 — Landed touches by action</text>{}</svg>\n", bars)
}
