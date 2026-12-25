use crate::{conn, input};
use chrono::prelude::*;
use cli_table::*;
use rusqlite::Result;
use std::error::Error;

#[derive(Debug)]
struct Main {
    title: String,
}

#[derive(Debug)]
struct Cartoon {
    id: i64,
    audio: String,
    year: i32,
    episode: String,
    completed: String,
    date: String,
    unique_id: i64,
    title: String,
}

pub fn add() -> Result<()> {
    let c = conn();
    println!("New [Y/n]");
    let new: String = input();
    let unique_id: i64;
    if new.to_lowercase() == "y" {
        println!("Title");
        let title: String = input();
        let main = Main {
            title: title.clone(),
        };
        c.execute("INSERT INTO main (title) VALUES (?1)", (&main.title,))?;
        unique_id = c.last_insert_rowid();
    } else {
        println!("Unique_ID");
        unique_id = input().parse().expect("!Integer");
    }
    println!("Year");
    let year: i32 = input().parse().expect("!Integer");
    println!("Audio [e/o]");
    let audio_char: String = input().to_lowercase();
    let mut audio: String = "Other".to_string();
    if audio_char == "e" {
        audio = "English".to_string();
    }
    println!("Episode [S? E?]");
    let episode = input();
    println!("Completed [y/n]");
    let complete = input().to_lowercase();
    let mut completed: String = "No".to_string();
    if complete == "y" {
        completed = "Yes".to_string();
    }
    let current_date: DateTime<Local> = Local::now();
    let date = current_date.format("%Y/%m/%d/%H/%M/%S").to_string();
    let cartoon = Cartoon {
        id: 0,
        audio: audio,
        year: year,
        date: date,
        unique_id: unique_id,
        episode: episode,
        completed: completed,
        title: "".to_string(),
    };
    c.execute(
        "INSERT INTO cartoon (audio, year, episode, completed, unique_id , date) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        (&cartoon.audio, &cartoon.year, &cartoon.episode, &cartoon.completed, &cartoon.unique_id, &cartoon.date),
    )?;
    println!("Added.");

    Ok(())
}

pub fn view(id: i64) -> Result<()> {
    let c = conn();
    let mut cartoon_table = c.prepare(
        "SELECT cartoon.*, main.title FROM cartoon JOIN main ON cartoon.unique_id = main.unique_id",
    )?;
    let cartoon_iter = cartoon_table.query_map([], |row| {
        Ok(Cartoon {
            id: row.get(0)?,
            audio: row.get(1)?,
            year: row.get(2)?,
            episode: row.get(3)?,
            completed: row.get(4)?,
            unique_id: row.get(5)?,
            date: row.get(6)?,
            title: row.get(7)?,
        })
    })?;
    for cartoon in cartoon_iter {
        let c = cartoon.unwrap();
        let unique_id: i64 = c.id;
        if id == unique_id {
            println!("Title: {}", c.title);
            println!("Audio: {}", c.audio);
            println!("Year: {}", c.year.to_string());
            println!("Episode: {}", c.episode);
            println!("Completed: {}", c.completed);
            println!("Date: {}", c.date);
            println!("Unique_ID: {}", c.unique_id.to_string());
        }
    }

    Ok(())
}

pub fn update(id: i64) -> Result<()> {
    let c = conn();
    println!("Year");
    let year: i32 = input().parse().unwrap_or(0);
    println!("Audio [e/o]");
    let audio_char: String = input().to_lowercase();
    let audio: String;
    if audio_char == "e" {
        audio = "English".to_string();
    } else if audio_char == "o" {
        audio = "Other".to_string();
    } else {
        audio = "".to_string();
    }
    println!("Episode [S? E?]");
    let episode = input();
    println!("Completed [y/n]");
    let complete = input().to_lowercase();
    let mut completed: String = "No".to_string();
    if complete == "y" {
        completed = "Yes".to_string();
    }
    let current_date: DateTime<Local> = Local::now();
    let date = current_date.format("%Y/%m/%d/%H/%M/%S").to_string();
    let cartoon = Cartoon {
        id: 0,
        audio: audio,
        year: year,
        date: date,
        unique_id: 0,
        episode: episode,
        completed: completed,
        title: "".to_string(),
    };
    c.execute(
        "UPDATE cartoon SET 
        audio = COALESCE(NULLIF(?2, ''), audio), 
        year = COALESCE(NULLIF(?3, 0), year), 
        episode = COALESCE(NULLIF(?4, ''), episode), 
        completed = COALESCE(NULLIF(?5, ''), completed), 
        date = COALESCE(NULLIF(?6, ''), date) 
    WHERE id = ?1",
        (
            id,
            &cartoon.audio,
            &cartoon.year,
            &cartoon.episode,
            &cartoon.completed,
            &cartoon.date,
        ),
    )?;
    println!("Updated!");

    Ok(())
}

pub fn remove(id: i64) -> Result<()> {
    let c = conn();
    c.execute("DELETE FROM cartoon WHERE id = ?1", (id,))?;
    println!("{} removed!", id);

    Ok(())
}

pub fn display() -> Result<(), Box<dyn Error>> {
    let c = conn();
    let mut all = c.prepare(
        "SELECT cartoon.*, main.title FROM cartoon JOIN main ON cartoon.unique_id = main.unique_id",
    )?;
    let cartoon_iter = all.query_map([], |row| {
        Ok(Cartoon {
            id: row.get(0)?,
            audio: row.get(1)?,
            year: row.get(2)?,
            episode: row.get(3)?,
            completed: row.get(4)?,
            unique_id: row.get(5)?,
            date: row.get(6)?,
            title: row.get(7)?,
        })
    })?;
    let mut data = Vec::new();
    for cartoon in cartoon_iter {
        let c = cartoon.unwrap();
        data.push(vec![
            c.id.cell(),
            c.title.cell(),
            c.audio.cell(),
            c.year.cell(),
            c.episode.cell(),
            c.completed.cell(),
            c.date.cell(),
        ]);
    }

    let table = data
        .table()
        .title(vec![
            "ID".cell().bold(true),
            "TITLE".cell().bold(true),
            "AUDIO".cell().bold(true),
            "Year".cell().bold(true),
            "EPISODE".cell().bold(true),
            "COMPLETED".cell().bold(true),
            "DATE".cell().bold(true),
        ])
        .bold(true);

    print_stdout(table)?;

    Ok(())
}

pub fn search() -> Result<(), Box<dyn Error>> {
    let c = conn();
    println!("Cartoon Title");
    let value = input();
    let mut all = c.prepare(
        "SELECT cartoon.*, main.title FROM cartoon JOIN main ON cartoon.unique_id = main.unique_id WHERE main.title LIKE ?1",
    )?;

    let sp = format!("%{}%", value);
    let cartoon_iter = all.query_map([&sp], |row| {
        Ok(Cartoon {
            id: row.get(0)?,
            audio: row.get(1)?,
            year: row.get(2)?,
            episode: row.get(3)?,
            completed: row.get(4)?,
            unique_id: row.get(5)?,
            date: row.get(6)?,
            title: row.get(7)?,
        })
    })?;
    let mut data = Vec::new();
    for cartoon in cartoon_iter {
        let c = cartoon.unwrap();
        data.push(vec![
            c.id.cell(),
            c.title.cell(),
            c.audio.cell(),
            c.year.cell(),
            c.episode.cell(),
            c.completed.cell(),
            c.date.cell(),
        ]);
    }

    let table = data
        .table()
        .title(vec![
            "ID".cell().bold(true),
            "TITLE".cell().bold(true),
            "AUDIO".cell().bold(true),
            "Year".cell().bold(true),
            "EPISODE".cell().bold(true),
            "COMPLETED".cell().bold(true),
            "DATE".cell().bold(true),
        ])
        .bold(true);

    print_stdout(table)?;

    Ok(())
}

pub fn incomplete(complete: bool) -> Result<(), Box<dyn Error>> {
    let c = conn();
    let mut all;

    if complete {
        all = c.prepare(
        "SELECT cartoon.*, main.title FROM cartoon JOIN main ON cartoon.unique_id = main.unique_id WHERE cartoon.completed = 'No'",
    )?;
    } else {
        all = c.prepare(
        "SELECT cartoon.*, main.title FROM cartoon JOIN main ON cartoon.unique_id = main.unique_id WHERE cartoon.completed = 'Yes'",
    )?;
    }

    let cartoon_iter = all.query_map([], |row| {
        Ok(Cartoon {
            id: row.get(0)?,
            audio: row.get(1)?,
            year: row.get(2)?,
            episode: row.get(3)?,
            completed: row.get(4)?,
            unique_id: row.get(5)?,
            date: row.get(6)?,
            title: row.get(7)?,
        })
    })?;
    let mut data = Vec::new();
    for cartoon in cartoon_iter {
        let c = cartoon.unwrap();
        data.push(vec![
            c.id.cell(),
            c.title.cell(),
            c.audio.cell(),
            c.year.cell(),
            c.episode.cell(),
            c.completed.cell(),
            c.date.cell(),
        ]);
    }

    let table = data
        .table()
        .title(vec![
            "ID".cell().bold(true),
            "TITLE".cell().bold(true),
            "AUDIO".cell().bold(true),
            "Year".cell().bold(true),
            "EPISODE".cell().bold(true),
            "COMPLETED".cell().bold(true),
            "DATE".cell().bold(true),
        ])
        .bold(true);

    print_stdout(table)?;

    Ok(())
}

pub fn order() -> Result<(), Box<dyn Error>> {
    let c = conn();
    let mut all = c.prepare(
        "SELECT cartoon.*, main.title FROM cartoon JOIN main ON cartoon.unique_id = main.unique_id",
    )?;
    let cartoon_iter = all.query_map([], |row| {
        Ok(Cartoon {
            id: row.get(0)?,
            audio: row.get(1)?,
            year: row.get(2)?,
            episode: row.get(3)?,
            completed: row.get(4)?,
            unique_id: row.get(5)?,
            date: row.get(6)?,
            title: row.get(7)?,
        })
    })?;
    let mut data = Vec::new();
    let mut cartoon: Vec<Cartoon> = cartoon_iter.collect::<Result<Vec<_>, _>>()?;
    cartoon.sort_by(|a, b| a.date.cmp(&b.date));

    for c in cartoon {
        data.push(vec![
            c.id.cell(),
            c.title.cell(),
            c.audio.cell(),
            c.year.cell(),
            c.episode.cell(),
            c.completed.cell(),
            c.date.cell(),
        ]);
    }

    let table = data
        .table()
        .title(vec![
            "ID".cell().bold(true),
            "TITLE".cell().bold(true),
            "AUDIO".cell().bold(true),
            "Year".cell().bold(true),
            "EPISODE".cell().bold(true),
            "COMPLETED".cell().bold(true),
            "DATE".cell().bold(true),
        ])
        .bold(true);

    print_stdout(table)?;

    Ok(())
}

pub fn episode(id: i64) -> Result<()> {
    let c = conn();
    println!("How many episodes to add");
    let additions: i32 = input().parse().expect("!Integer");
    let episode = update_episode(additions, id);
    let current_date: DateTime<Local> = Local::now();
    let date = current_date.format("%Y/%m/%d/%H/%M/%S").to_string();
    c.execute(
        "UPDATE cartoon SET 
        episode = COALESCE(NULLIF(?2, ''), episode), 
        date = COALESCE(NULLIF(?3, ''), date) 
    WHERE id = ?1",
        (id, &episode, &date),
    )?;
    println!("Updated!");

    Ok(())
}

fn get_episode(id: i64) -> Result<String, Box<dyn Error>> {
    let mut episode = String::new();
    let c = conn();
    let mut stmt = c.prepare("SELECT episode FROM cartoon WHERE id = ?1")?;

    let rows = stmt.query_map([id], |row| row.get::<_, String>(0))?;

    for row in rows {
        episode = row?;
    }

    Ok(episode)
}

fn update_episode(number: i32, id: i64) -> String {
    let current_episode = get_episode(id).unwrap();
    let mut chars: Vec<char> = current_episode.chars().collect();
    let mut count = 0;
    let mut add = 0;
    let mut episode = String::new();
    chars.reverse();
    for c in &chars {
        if c.is_numeric() {
            episode = format!("{} {}", episode, c);
            count -= 1;
        } else {
            break;
        }
    }
    chars.reverse();
    while count != 0 {
        chars.pop();
        count += 1;
    }
    let mut numbers: Vec<i32> = episode
        .split_whitespace()
        .filter_map(|s| s.parse().ok())
        .collect();
    for n in 0..numbers.len() {
        let add_here = if n == 0 { number as i32 } else { 0 };
        let value = numbers[n] + add_here + add;
        if value < 10 {
            numbers[n] = value;
            add = 0;
            break;
        } else {
            numbers[n] = value % 10;
            add = value / 10;
        }
    }
    while add > 0 {
        numbers.push(add % 10);
        add /= 10;
    }

    numbers.reverse();
    let before: String = chars.into_iter().collect();
    let after: String = numbers.iter().map(|n| n.to_string()).collect();
    let new_episode = format!("{}{}", before, after);
    new_episode
}
