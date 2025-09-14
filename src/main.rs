use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};

#[derive(Debug)]
struct Game {
    winner: String,
    winner_score: i32,
    loser: String,
    loser_score: i32,
}

fn main() -> io::Result<()> {
    // paths
    let input_path = "sports.txt";
    let output_path = "results.txt";

    // parse
    let file = File::open(input_path)?;
    let reader = BufReader::new(file);
    let mut games = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() != 4 {
            continue;
        }
        let winner = parts[0].to_string();
        let winner_score: i32 = parts[1].parse().unwrap();
        let loser = parts[2].to_string();
        let loser_score: i32 = parts[3].parse().unwrap();

        games.push(Game {
            winner,
            winner_score,
            loser,
            loser_score,
        });
    }

    // --- 1: average margin of victory ---
    let mut margins: HashMap<String, Vec<i32>> = HashMap::new();

    for g in &games {
        let margin = g.winner_score - g.loser_score;
        margins.entry(g.winner.clone()).or_default().push(margin);
    }

    let mut avg_margins: Vec<(String, f64)> = margins
        .into_iter()
        .map(|(team, m)| {
            let avg = m.iter().map(|&x| x as f64).sum::<f64>() / (m.len() as f64);
            (team, avg)
        })
        .collect();

    avg_margins.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let (top_team, top_avg) = avg_margins[0].clone();

    // --- 2: domination ---
    let mut competitions: HashMap<String, HashSet<String>> = HashMap::new();
    let mut teams: HashSet<String> = HashSet::new();

    for g in &games {
        competitions
            .entry(g.winner.clone())
            .or_default()
            .insert(g.loser.clone());
        teams.insert(g.winner.clone());
        teams.insert(g.loser.clone());
    }

    // build reachability map
    let mut reachable: HashMap<String, HashSet<String>> = HashMap::new();
    for t in &teams {
        reachable.insert(t.clone(), competitions.get(t).cloned().unwrap_or_default());
    }

    // compute transitive closure
    let mut changed = true;
    while changed {
        changed = false;
        for a in teams.iter() {
            let mut new_reach = HashSet::new();
            if let Some(set_a) = reachable.get(a) {
                for b in set_a.iter() {
                    if let Some(set_b) = reachable.get(b) {
                        for c in set_b {
                            if !reachable.get(a).unwrap().contains(c) {
                                new_reach.insert(c.clone());
                            }
                        }
                    }
                }
            }
            if !new_reach.is_empty() {
                reachable.get_mut(a).unwrap().extend(new_reach);
                changed = true;
            }
        }
    }

    // --- domination calc ---
    let mut dominates: HashMap<String, Vec<String>> = HashMap::new();
    for a in &teams {
        if let Some(reach_a) = reachable.get(a) {
            for b in reach_a {
                if a != b {
                    let b_can_reach_a = reachable.get(b).map(|r| r.contains(a)).unwrap_or(false);
                    if !b_can_reach_a {
                        dominates.entry(a.clone()).or_default().push(b.clone());
                    }
                }
            }
        }
    }

    // --- sort and write output  ---
    for v in dominates.values_mut() {
        v.sort();
    }

    let mut output = File::create(output_path)?;
    writeln!(output, "{}: {:.1}\n", top_team, top_avg)?;

    let mut keys: Vec<&String> = dominates.keys().collect();
    keys.sort();
    for team in keys {
        let dominated_teams = &dominates[team];
        if !dominated_teams.is_empty() {
            writeln!(output, "{}: {}", team, dominated_teams.join(", "))?;
        }
    }

    println!("success: {}", output_path);
    Ok(())
}
