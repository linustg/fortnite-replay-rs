//! Prints an overview of a match: `cargo run --release --example summary -- match.replay`

use std::error::Error;

use fortnite_replay::{KillFeedKind, MatchData, Replay};

fn name(data: &MatchData, player: usize) -> &str {
    data.players[player].name.as_deref().unwrap_or("?")
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).ok_or("usage: summary <file.replay>")?;
    let bytes = std::fs::read(path)?;
    let replay = Replay::parse(&bytes)?;
    let data = replay.match_data();

    println!("{}, {} s, {} events", replay.header.branch, replay.info.length_ms / 1000, replay.events.len());
    if let Some(me) = data.recorded_by {
        println!("recorded by {}", name(&data, me));
    }

    println!("\n{:>5} {:>5} {:>5}  {:<24} positions", "place", "team", "kills", "name");
    let mut players: Vec<_> = data.players.iter().collect();
    players.sort_by_key(|p| (p.placement.unwrap_or(u32::MAX), std::cmp::Reverse(p.kills)));
    for p in players {
        let number = |n: Option<u32>| n.map_or("-".into(), |n| n.to_string());
        let bot = if p.is_bot { " (bot)" } else { "" };
        let name = format!("{}{bot}", p.name.as_deref().unwrap_or("?"));
        println!("{:>5} {:>5} {:>5}  {name:<24} {}", number(p.placement), number(p.team), p.kills, p.positions.len());
    }

    println!();
    for entry in &data.kill_feed {
        let verb = match entry.kind {
            KillFeedKind::Downed => "downed",
            KillFeedKind::Eliminated => "eliminated",
            KillFeedKind::Revived => "is back up",
        };
        let player = name(&data, entry.player);
        match entry.by {
            Some(by) => println!("{:>7.1}s  {} {verb} {player}", entry.time, name(&data, by)),
            None => println!("{:>7.1}s  {player} {verb}", entry.time),
        }
    }
    Ok(())
}
