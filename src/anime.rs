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
struct Anime {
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
    println!("Audio [j/e/b/o]");
    let audio_char: String = input().to_lowercase();
    let audio: String;
    if audio_char == "j" {
        audio = "Japanese".to_string();
    } else if audio_char == "e" {
        audio = "English".to_string();
    } else if audio_char == "b" {
        audio = "Both".to_string();
    } else {
        audio = "Other".to_string();
    }
    println!("Episode [S? E?]");
    let episode = input();
    println!("Completed [y/n]");
    let complete = input().to_lowercase();
    let completed: String;
    if complete == "y" {
        completed = "Yes".to_string();
    } else if complete == "n" {
        completed = "No".to_string();
    } else {
        completed = "".to_string();
    }
    let current_date: DateTime<Local> = Local::now();
    let date = current_date.format("%Y/%m/%d/%H/%M/%S").to_string();
    let anime = Anime {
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
        "INSERT INTO anime (audio, year, episode, completed, unique_id , date) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        (&anime.audio, &anime.year, &anime.episode, &anime.completed, &anime.unique_id, &anime.date),
    )?;
    println!("Added.");

    Ok(())
}

pub fn view(id: i64) -> Result<()> {
    let c = conn();
    let mut anime_table = c.prepare(
        "SELECT anime.*, main.title FROM anime JOIN main ON anime.unique_id = main.unique_id",
    )?;
    let anime_iter = anime_table.query_map([], |row| {
        Ok(Anime {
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
    for anime in anime_iter {
        let a = anime.unwrap();
        let unique_id: i64 = a.id;
        if id == unique_id {
            println!("Title: {}", a.title);
            println!("Audio: {}", a.audio);
            println!("Year: {}", a.year.to_string());
            println!("Episode: {}", a.episode);
            println!("Completed: {}", a.completed);
            println!("Date: {}", a.date);
            println!("Unique_ID: {}", a.unique_id.to_string());
        }
    }

    Ok(())
}

pub fn update(id: i64) -> Result<()> {
    let c = conn();
    println!("Year");
    let year: i32 = input().parse().unwrap_or(0);
    println!("Audio [j/e/b/o]");
    let audio_char: String = input().to_lowercase();
    let audio: String;
    if audio_char == "j" {
        audio = "Japanese".to_string();
    } else if audio_char == "e" {
        audio = "English".to_string();
    } else if audio_char == "b" {
        audio = "Both".to_string();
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
    let anime = Anime {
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
        "UPDATE anime SET 
        audio = COALESCE(NULLIF(?2, ''), audio), 
        year = COALESCE(NULLIF(?3, 0), year), 
        episode = COALESCE(NULLIF(?4, ''), episode), 
        completed = COALESCE(NULLIF(?5, ''), completed), 
        date = COALESCE(NULLIF(?6, ''), date) 
    WHERE id = ?1",
        (
            id,
            &anime.audio,
            &anime.year,
            &anime.episode,
            &anime.completed,
            &anime.date,
        ),
    )?;
    println!("Updated!");

    Ok(())
}

pub fn remove(id: i64) -> Result<()> {
    let c = conn();
    c.execute("DELETE FROM anime WHERE id = ?1", (id,))?;
    println!("{} removed!", id);

    Ok(())
}

pub fn display() -> Result<(), Box<dyn Error>> {
    let c = conn();
    let mut all = c.prepare(
        "SELECT anime.*, main.title FROM anime JOIN main ON anime.unique_id = main.unique_id",
    )?;
    let anime_iter = all.query_map([], |row| {
        Ok(Anime {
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
    for anime in anime_iter {
        let a = anime.unwrap();

        data.push(vec![
            a.id.cell(),
            a.title.cell(),
            a.audio.cell(),
            a.year.cell(),
            a.episode.cell(),
            a.completed.cell(),
            a.date.cell(),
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
    println!("Anime Title");
    let value = input();

    let mut all = c.prepare(
        "SELECT anime.*, main.title FROM anime 
         JOIN main ON anime.unique_id = main.unique_id 
         WHERE main.title LIKE ?1",
    )?;

    let sp = format!("%{}%", value);

    let anime_iter = all.query_map([&sp], |row| {
        Ok(Anime {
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
    for anime in anime_iter {
        let a = anime.unwrap();
        data.push(vec![
            a.id.cell(),
            a.title.cell(),
            a.audio.cell(),
            a.year.cell(),
            a.episode.cell(),
            a.completed.cell(),
            a.date.cell(),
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
            "SELECT anime.*, main.title FROM anime 
         JOIN main ON anime.unique_id = main.unique_id 
         WHERE anime.completed = 'No'",
        )?;
    } else {
        all = c.prepare(
            "SELECT anime.*, main.title FROM anime 
         JOIN main ON anime.unique_id = main.unique_id 
         WHERE anime.completed = 'Yes'",
        )?;
    }

    let anime_iter = all.query_map([], |row| {
        Ok(Anime {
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
    for anime in anime_iter {
        let a = anime.unwrap();
        data.push(vec![
            a.id.cell(),
            a.title.cell(),
            a.audio.cell(),
            a.year.cell(),
            a.episode.cell(),
            a.completed.cell(),
            a.date.cell(),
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
        "SELECT anime.*, main.title FROM anime JOIN main ON anime.unique_id = main.unique_id",
    )?;
    let anime_iter = all.query_map([], |row| {
        Ok(Anime {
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

    let mut anime: Vec<Anime> = anime_iter.collect::<Result<Vec<_>, _>>()?;
    anime.sort_by(|a, b| a.date.cmp(&b.date));

    let mut data = Vec::new();
    for a in anime {
        data.push(vec![
            a.id.cell(),
            a.title.cell(),
            a.audio.cell(),
            a.year.cell(),
            a.episode.cell(),
            a.completed.cell(),
            a.date.cell(),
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
        "UPDATE anime SET 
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
    let mut stmt = c.prepare("SELECT episode FROM anime WHERE id = ?1")?;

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
