//! Keeps the one shared copy of MetaBot.GG's Mayhem numbers: `mayhem-copy mayhem.json`. A test gives the address of its own pages after it.
//! Each run reads the two lists, and only the champion pages that are a day old, one every two seconds.
#[path = "../../../core/src/mayhem_pages.rs"]
#[allow(dead_code)]
mod pages;
use pages::{Entry, Shared, URL};
use std::{process::{Command, ExitCode}, time::{Duration, SystemTime, UNIX_EPOCH}};

/// Just under a day, so a run that starts a little late or early still renews them daily.
const DAY: u64 = 22 * 3600;

/// The page, or the status it was refused with (0 when there was no answer).
fn get(site: &str, path: &str) -> Result<String, u16> {
    if site == URL { std::thread::sleep(Duration::from_secs(2)); }
    let o = Command::new("curl").args(["-sS", "--compressed", "--max-time", "30", "-A", "Wardlight shared copy", "-w", "\n%{http_code}", &format!("{site}/{path}")]).output().map_err(|_| 0u16)?;
    let text = String::from_utf8_lossy(&o.stdout).into_owned();
    let (body, code) = text.rsplit_once('\n').ok_or(0u16)?;
    match code.trim().parse().unwrap_or(0) { 200 => Ok(body.into()), c => Err(c) }
}
fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() }

fn main() -> ExitCode {
    let Some(file) = std::env::args().nth(1) else { eprintln!("usage: mayhem-copy FILE"); return ExitCode::FAILURE };
    let site = std::env::args().nth(2).unwrap_or(URL.into());
    let mut s: Shared = match std::fs::read(&file) {
        Err(_) => Shared::default(),
        Ok(b) => match serde_json::from_slice(&b) { Ok(s) => s, Err(e) => { eprintln!("{file} can't be read, so it starts new: {e}"); Shared::default() } },
    };
    s.credit = "Data: MetaBot.GG".into();
    s.source = format!("{URL}/aram-mayhem/tier-list");
    // Without the list of champions there is nothing to do, and the last file stays as it is.
    let list = match get(&site, "aram-mayhem/tier-list") { Ok(h) => h, Err(c) => { eprintln!("tier list: status {c}"); return ExitCode::FAILURE } };
    let (rates, keys) = (pages::rates(&list), pages::keys(&list));
    if rates.len() <= 100 || keys.len() <= 100 { eprintln!("tier list: only {} win rates and {} champions found", rates.len(), keys.len()); return ExitCode::FAILURE; }
    (s.rates, s.rates_at) = (rates.into_iter().collect(), now());
    let (mut read, mut bad, mut stop) = (0, 0, false);
    match get(&site, "aram-mayhem/augments").map(|h| pages::overall(&h)) {
        Ok(g) if g.len() >= 20 => (s.general, s.general_at) = (g, now()),
        Ok(_) => { bad += 1; eprintln!("augments: unreadable"); }
        Err(c) => { bad += 1; stop = matches!(c, 403 | 429); eprintln!("augments: status {c}"); }
    }
    for k in &keys {
        // The site said no, so it is left alone until the next run.
        if stop { break; }
        let own = pages::plain(k);
        if s.champions.get(&own).is_some_and(|e| now().saturating_sub(e.at) < DAY) { continue; }
        let path = format!("champion/{k}/aram-mayhem");
        match get(&site, &path).map(|h| pages::page(&h)) {
            Ok(p) if !p.grades.is_empty() => { read += 1; s.champions.insert(own, Entry { source: format!("{URL}/{path}"), at: now(), page: p }); }
            Ok(_) => { bad += 1; eprintln!("{k}: unreadable"); }
            Err(c) => { bad += 1; stop = matches!(c, 403 | 429); eprintln!("{k}: status {c}"); }
        }
    }
    // Written beside the old file first, so a stopped run never leaves half a file.
    let new = format!("{file}.new");
    if let Err(e) = std::fs::write(&new, serde_json::to_string(&s).unwrap_or_default()).and_then(|_| std::fs::rename(&new, &file)) { eprintln!("{file}: {e}"); return ExitCode::FAILURE; }
    println!("{} win rates, {} general grades, {} champions kept, {read} read now, {bad} failed", s.rates.len(), s.general.len(), s.champions.len());
    // A failed run makes GitHub tell us. What was read is saved all the same.
    if stop || bad > 10 { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
