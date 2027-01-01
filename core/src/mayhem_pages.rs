//! Reads MetaBot.GG's public Mayhem pages. The shared copy's collector (tools/mayhem-copy) uses this same file, so it needs nothing but serde.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

pub const URL: &str = "https://metabot.gg/en/league";
pub const GRADES: [&str; 6] = ["S", "A", "B", "C", "D", "F"];

/// Letters and digits only, so "Dr. Mundo", "DrMundo" and "DR_MUNDO" are the same.
pub fn plain(s: &str) -> String { s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect() }

/// The one file every Wardlight reads, so MetaBot.GG is asked once for all of them. Times are in seconds since 1970.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Shared {
    /// Whose numbers these are, with the address.
    pub credit: String, pub source: String,
    pub rates_at: u64, pub rates: BTreeMap<String, f64>,
    pub general_at: u64, pub general: Vec<(String, String)>,
    /// By `plain` champion key.
    pub champions: BTreeMap<String, Entry>,
}
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Entry { /** the exact page */ pub source: String, pub at: u64, pub page: Page }

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Build { pub items: Vec<String>, pub then: Vec<String>, pub games: i64 }
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Page {
    /// Augment name and grade, best first as on the page.
    pub grades: Vec<(String, String)>,
    /// The commonest build first.
    pub builds: Vec<Build>, pub boots: Vec<String>, pub games: i64,
}

/// The words of a page, one entry for each piece of text between tags.
fn words(html: &str) -> Vec<String> {
    let mut out = vec![];
    let (mut rest, mut line) = (html, String::new());
    while let Some(i) = rest.find('<') {
        line.push_str(&rest[..i]);
        rest = &rest[i..];
        // A comment only separates parts of the same text.
        if rest.starts_with("<!--") { rest = rest.find("-->").map_or("", |e| &rest[e + 3..]); continue; }
        let t = clean(&line); if !t.is_empty() { out.push(t); }
        line.clear();
        let skip = ["script", "style"].into_iter().find(|s| rest[1..].starts_with(s));
        rest = match skip { Some(s) => rest.find(&format!("</{s}>")).map_or("", |e| &rest[e..]), None => rest };
        rest = rest.find('>').map_or("", |e| &rest[e + 1..]);
    }
    out
}
fn clean(s: &str) -> String {
    let s = s.replace("&#x27;", "'").replace("&#39;", "'").replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", " ").replace("&amp;", "&");
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
pub fn grade(s: &str) -> Option<&'static str> { GRADES.into_iter().find(|g| *g == s) }
fn count(s: &str) -> Option<i64> { s.split(' ').next()?.replace(',', "").parse().ok() }

/// Graded augments: the cards ("Name", "Gold · Tier S") and the rows below them ("Name", "S", "1.3%", "12").
fn grades(w: &[String]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = vec![];
    for i in 1..w.len() {
        let card = ["Prismatic", "Gold", "Silver"].iter().find_map(|r| w[i].strip_prefix(r)?.trim().strip_prefix("· Tier ")).and_then(grade);
        let row = || grade(&w[i]).filter(|_| i + 2 < w.len() && w[i + 1].ends_with('%') && count(&w[i + 2]).is_some());
        let Some(g) = card.or_else(row) else { continue };
        if !out.iter().any(|x| x.0 == w[i - 1]) { out.push((w[i - 1].clone(), g.into())); }
    }
    out
}
/// General grades: the cards, the list of the best that the page keeps for search engines, and the best per class ("Name", "Gold", "S", "1,015").
pub fn overall(html: &str) -> Vec<(String, String)> {
    let w = words(html);
    let mut out = grades(&w);
    let mut add = |name: &str, g: &str| if let Some(g) = grade(g) { if !out.iter().any(|x| x.0 == name) { out.push((name.into(), g.into())); } };
    for part in html.split("application/ld+json").skip(1) {
        let Some(v) = part.split_once('>').and_then(|x| x.1.split_once("</script>")).and_then(|x| serde_json::from_str::<serde_json::Value>(x.0).ok()) else { continue };
        for x in v["itemListElement"].as_array().into_iter().flatten() {
            if let (Some(n), Some((_, g))) = (x["item"]["name"].as_str(), x["item"]["description"].as_str().and_then(|d| d.split_once("· Tier "))) { add(n, g); }
        }
    }
    for i in 1..w.len().saturating_sub(2) {
        if ["Prismatic", "Gold", "Silver"].contains(&w[i].as_str()) && count(&w[i + 2]).is_some() { add(&w[i - 1], &w[i + 1]); }
    }
    out
}
/// Champion and Mayhem win rate, from the tier list's cards.
pub fn rates(html: &str) -> HashMap<String, f64> {
    let w = words(html);
    (2..w.len()).filter(|i| w[*i].starts_with("View Stats")).filter_map(|i| {
        let r: f64 = w[i - 1].strip_suffix('%')?.parse().ok()?;
        (20.0..80.0).contains(&r).then(|| (plain(&w[i - 2]), r / 100.0))
    }).collect()
}
pub fn page(html: &str) -> Page {
    let w = words(html);
    let mut p = Page { grades: grades(&w), ..Default::default() };
    if let Some(i) = w.iter().position(|x| x == "Games") { p.games = w.get(i + 1).and_then(|x| count(x)).unwrap_or(0); }
    let Some(i) = w.iter().position(|x| x == "Most played core") else { return p };
    let end = w[i..].iter().position(|x| x == "Summoner spells").map_or(w.len(), |e| i + e);
    let w = &w[i..end];
    let named = |label: &str| w.iter().position(|x| x == label).and_then(|k| w.get(k + 1)).cloned();
    let share = |x: &str| x.ends_with(" of players");
    let mut first = Build { items: ["1st item", "2nd item", "3rd item"].iter().filter_map(|l| named(l)).collect(), ..Default::default() };
    first.games = w.iter().take(6).flat_map(|x| x.split('·')).find_map(|x| x.trim().strip_suffix(" games").and_then(count)).unwrap_or(0);
    first.then = (1..w.len()).filter(|k| share(&w[*k])).map(|k| w[k - 1].clone()).collect();
    p.boots = named("Boots").into_iter().collect();
    if first.items.len() == 3 { p.builds.push(first); }
    for k in 0..w.len() {
        let items: Vec<String> = w[k].split(" → ").map(Into::into).collect();
        if items.len() < 2 { continue; }
        let after = &w[k + 1..(k + 4).min(w.len())];
        let then = after.iter().find_map(|x| x.strip_prefix("Then: ")).map(|x| x.split(", ").map(Into::into).collect()).unwrap_or_default();
        let games = after.iter().find_map(|x| x.strip_suffix(" games").and_then(count)).unwrap_or(0);
        p.builds.push(Build { items, then, games });
    }
    p
}
/// The champions the tier list links to, as the site spells them in an address.
pub fn keys(html: &str) -> Vec<String> {
    let mut v: Vec<String> = html.split("/league/champion/").skip(1).filter_map(|x| x.split_once("/aram-mayhem")).map(|x| x.0).filter(|k| !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric())).map(Into::into).collect();
    v.sort(); v.dedup();
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    const CHAMPION: &str = r#"<style>Gold · Tier F</style><dt>Games</dt><dd>1,953</dd><h3><span>1<!-- -->. </span>Mystic Punch<small>Prismatic<!-- --> · Tier S</small></h3><dd>14.4%</dd>
        <tr><td>—</td><td><span><img alt=""/>Upgrade Death&#x27;s Dance</span></td><td><span>A</span></td><td>3.5%</td><td>33</td></tr>
        <h3>Most played core</h3><small>19.1% of three-item builds · 151 games<!-- --> · <!-- -->66.9% Win rate</small><span>1st item</span><a>One</a><span>2nd item</span><a>Two</a><span>3rd item</span><a>Three</a><span>Boots</span><a>Shoes</a><small>built in 62%</small>
        <span>4th item</span><a>Four</a><small>35.9% of players</small><b>One → Three → Four</b><small>Then: Two, Five</small><span>55.1%<small>69 games</small></span><h3>Summoner spells</h3><b>A → B</b>"#;
    #[test]
    fn reads_a_champion_page() {
        let p = page(CHAMPION);
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(p.grades, [("Mystic Punch".into(), "S".into()), ("Upgrade Death's Dance".into(), "A".to_string())]);
        assert_eq!((p.games, p.boots), (1953, s(&["Shoes"])));
        assert_eq!(p.builds, [Build { items: s(&["One", "Two", "Three"]), then: s(&["Four"]), games: 151 }, Build { items: s(&["One", "Three", "Four"]), then: s(&["Two", "Five"]), games: 69 }]);
        assert_eq!(page("<b>nothing"), Page::default());
        assert_eq!(page("<!-- <script"), Page::default());
    }
    #[test]
    fn reads_general_grades() {
        let v = overall(r#"<h3>Dash<small>Gold<!-- --> · Tier S</small></h3><script type="application/ld+json">{"itemListElement":[{"item":{"name":"Dash","description":"Gold · Tier A"}},{"item":{"name":"Punch","description":"Gold · Tier A"}}]}</script><script type="application/ld+json">broken</script><td>Stats on Stats!</td><td>Gold</td><td>C</td><td>1,394</td>"#);
        assert_eq!(v, [("Dash", "S"), ("Punch", "A"), ("Stats on Stats!", "C")].map(|x| (x.0.to_string(), x.1.to_string())));
        assert!(overall("").is_empty());
    }
    #[test]
    fn reads_win_rates() {
        let r = rates("<a><span>Dr. Mundo</span><span>52.8%</span><span>View Stats →</span></a><a><span>View Stats →</span></a>");
        assert_eq!((r.len(), r.get("drmundo")), (1, Some(&0.528)));
    }
    #[test]
    fn finds_the_champions() {
        assert_eq!(keys(r#"<a href="/en/league/champion/Vi/aram-mayhem"><a href="/en/league/champion/Ahri/build"><a href="/en/league/champion/Vi/aram-mayhem">"#), ["Vi"]);
    }
}
