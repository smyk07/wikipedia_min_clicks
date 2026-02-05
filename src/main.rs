use std::collections::{HashMap, VecDeque};
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

struct WikiGraph {
    pub links: HashMap<String, Vec<String>>,
}

impl WikiGraph {
    pub fn load_from_tsv(path: &str) -> Result<Self, Box<dyn Error>> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);

        let mut links: HashMap<String, Vec<String>> = HashMap::new();

        for line in reader.lines() {
            let line = line?;

            if line.starts_with('#') {
                continue;
            }

            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 2 {
                let from = parts[0].trim();
                let to = parts[1].trim();

                links
                    .entry(from.to_string())
                    .or_default()
                    .push(to.to_string());
            }
        }

        Ok(WikiGraph { links })
    }

    pub fn stats(&self) {
        let total_links: usize = self.links.values().map(|v| v.len()).sum();
        println!("WikiGraph Statistics:");
        println!("\tArticles: {}", self.links.len());
        println!("\tTotal links: {}", total_links);
    }

    pub fn get_links(&self, article: &str) -> Option<&Vec<String>> {
        self.links.get(article)
    }

    pub fn has_article(&self, article: &str) -> bool {
        self.links.contains_key(article)
    }

    pub fn find_min_clicks(&self, start: &str, end: &str) -> Option<(Vec<String>, usize)> {
        if !self.has_article(start) || !self.has_article(end) {
            return None;
        }

        if start == end {
            return Some((vec![start.to_string()], 1));
        }

        let mut queue = VecDeque::new();
        let mut visited = HashMap::new();
        let mut articles_visited = 0;

        queue.push_back(start.to_string());
        visited.insert(start.to_string(), None);

        while let Some(current) = queue.pop_front() {
            articles_visited += 1;

            if let Some(links) = self.get_links(&current) {
                for next in links {
                    if visited.contains_key(next) {
                        continue;
                    }

                    visited.insert(next.clone(), Some(current.clone()));

                    if next == end {
                        let mut path = Vec::new();
                        let mut current = end.to_string();

                        while current != start {
                            path.push(current.clone());
                            current = visited
                                .get(&current)
                                .and_then(|parent| parent.clone())
                                .expect("Path should exist");
                        }

                        path.push(start.to_string());
                        path.reverse();

                        return Some((path, articles_visited));
                    }

                    queue.push_back(next.clone());
                }
            }
        }

        None
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let graph = WikiGraph::load_from_tsv("wikispeedia_paths-and-graph/links.tsv")?;
    graph.stats();

    let start = "Programming_language";
    let end = "Cat";

    println!("\nFinding path from '{}' to '{}'...", start, end);

    match graph.find_min_clicks(start, end) {
        Some((path, articles_visited)) => {
            println!(
                "Found path with {} clicks (explored {} articles):",
                path.len() - 1,
                articles_visited
            );
            for (i, article) in path.iter().enumerate() {
                println!("\t{}. {}", i, article);
            }
        }
        None => {
            println!("No path found");
        }
    }

    Ok(())
}
