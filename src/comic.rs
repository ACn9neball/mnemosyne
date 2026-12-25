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
struct Comic {
    id: i64,
    year: i32,
    chapter: String,
    completed: String,
    date: String,
    unique_id: i64,
    title: String,
}

pub fn add() -> Result<(), Box<dyn Error>> {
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
    println!("Chapter [V? C?]");
    let chapter = input();
    println!("Completed [y/n]");
    let complete = input().to_lowercase();
    let mut completed: String = "No".to_string();
    if complete == "y" {
        completed = "Yes".to_string();
    }
    let current_date: DateTime<Local> = Local::now();
    let date = current_date.format("%Y/%m/%d/%H/%M/%S").to_string();
    let comic = Comic {
        id: 0,
        year: year,
        date: date,
        unique_id: unique_id,
        chapter: chapter,
        completed: completed,
        title: "".to_string(),
    };
    c.execute(
        "INSERT INTO manga (year, chapter, completed, unique_id , date) VALUES (?1, ?2, ?3, ?4, ?5)",
        (&comic.year, &comic.chapter, &comic.completed, &comic.unique_id, &comic.date),
    )?;
    println!("Added.");

    Ok(())
}

pub fn view(id: i64) -> Result<()> {
    let c = conn();
    let mut comic_table = c.prepare(
        "SELECT comic.*, main.title FROM comic JOIN main ON comic.unique_id = main.unique_id",
    )?;
    let comic_iter = comic_table.query_map([], |row| {
        Ok(Comic {
            id: row.get(0)?,
            year: row.get(2)?,
            chapter: row.get(3)?,
            completed: row.get(4)?,
            unique_id: row.get(5)?,
            date: row.get(6)?,
            title: row.get(7)?,
        })
    })?;
    for comic in comic_iter {
        let c = comic.unwrap();
        let unique_id: i64 = c.id;
        if id == unique_id {
            println!("Title: {}", c.title);
            println!("Year: {}", c.year.to_string());
            println!("chapter: {}", c.chapter);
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
    println!("Chapter [V? C?]");
    let chapter = input();
    println!("Completed [y/n]");
    let complete = input().to_lowercase();
    let mut completed: String = "No".to_string();
    if complete == "y" {
        completed = "Yes".to_string();
    }
    let current_date: DateTime<Local> = Local::now();
    let date = current_date.format("%Y/%m/%d/%H/%M/%S").to_string();
    let comic = Comic {
        id: 0,
        year: year,
        date: date,
        unique_id: 0,
        chapter: chapter,
        completed: completed,
        title: "".to_string(),
    };
    c.execute(
        "UPDATE comic SET
        year = COALESCE(NULLIF(?3, 0), year), 
        chapter = COALESCE(NULLIF(?4, ''), chapter),
        completed = COALESCE(NULLIF(?5, ''), completed),
        date = COALESCE(NULLIF(?6, ''), date) 
    WHERE id = ?1",
        (
            id,
            &comic.year,
            &comic.chapter,
            &comic.completed,
            &comic.date,
        ),
    )?;
    println!("Updated!");

    Ok(())
}

pub fn remove(id: i64) -> Result<()> {
    let c = conn();
    c.execute("DELETE FROM comic WHERE id = ?1", (id,))?;
    println!("{} removed!", id);

    Ok(())
}

pub fn display() -> Result<(), Box<dyn Error>> {
    let c = conn();
    let mut all = c.prepare(
        "SELECT comic.*, main.title FROM comic JOIN main ON comic.unique_id = main.unique_id",
    )?;
    let comic_iter = all.query_map([], |row| {
        Ok(Comic {
            id: row.get(0)?,
            year: row.get(2)?,
            chapter: row.get(3)?,
            completed: row.get(4)?,
            unique_id: row.get(5)?,
            date: row.get(6)?,
            title: row.get(7)?,
        })
    })?;
    let mut data = Vec::new();
    for comic in comic_iter {
        let c = comic.unwrap();
        data.push(vec![
            c.id.cell(),
            c.title.cell(),
            c.year.cell(),
            c.chapter.cell(),
            c.completed.cell(),
            c.date.cell(),
        ]);
    }

    let table = data
        .table()
        .title(vec![
            "ID".cell().bold(true),
            "TITLE".cell().bold(true),
            "Year".cell().bold(true),
            "CHAPTER".cell().bold(true),
            "COMPLETED".cell().bold(true),
            "DATE".cell().bold(true),
        ])
        .bold(true);

    print_stdout(table)?;

    Ok(())
}

pub fn search() -> Result<(), Box<dyn Error>> {
    let c = conn();
    println!("Comic Title");
    let value = input();
    let mut all = c.prepare(
        "SELECT comic.*, main.title FROM comic JOIN main ON comic.unique_id = main.unique_id WHERE main.title LIKE ?1",
    )?;

    let sp = format!("%{}%", value);
    let comic_iter = all.query_map([&sp], |row| {
        Ok(Comic {
            id: row.get(0)?,
            year: row.get(2)?,
            chapter: row.get(3)?,
            completed: row.get(4)?,
            unique_id: row.get(5)?,
            date: row.get(6)?,
            title: row.get(7)?,
        })
    })?;
    let mut data = Vec::new();
    for comic in comic_iter {
        let c = comic.unwrap();
        data.push(vec![
            c.id.cell(),
            c.title.cell(),
            c.year.cell(),
            c.chapter.cell(),
            c.completed.cell(),
            c.date.cell(),
        ]);
    }

    let table = data
        .table()
        .title(vec![
            "ID".cell().bold(true),
            "TITLE".cell().bold(true),
            "Year".cell().bold(true),
            "CHAPTER".cell().bold(true),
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
        "SELECT comic.*, main.title FROM comic JOIN main ON comic.unique_id = main.unique_id WHERE comic.completed = 'No'",
    )?;
    } else {
        all = c.prepare(
        "SELECT comic.*, main.title FROM comic JOIN main ON comic.unique_id = main.unique_id WHERE comic.completed = 'Yes'",
    )?;
    }

    let comic_iter = all.query_map([], |row| {
        Ok(Comic {
            id: row.get(0)?,
            year: row.get(2)?,
            chapter: row.get(3)?,
            completed: row.get(4)?,
            unique_id: row.get(5)?,
            date: row.get(6)?,
            title: row.get(7)?,
        })
    })?;
    let mut data = Vec::new();
    for comic in comic_iter {
        let c = comic.unwrap();
        data.push(vec![
            c.id.cell(),
            c.title.cell(),
            c.year.cell(),
            c.chapter.cell(),
            c.completed.cell(),
            c.date.cell(),
        ]);
    }

    let table = data
        .table()
        .title(vec![
            "ID".cell().bold(true),
            "TITLE".cell().bold(true),
            "Year".cell().bold(true),
            "CHAPTER".cell().bold(true),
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
        "SELECT comic.*, main.title FROM comic JOIN main ON comic.unique_id = main.unique_id",
    )?;
    let comic_iter = all.query_map([], |row| {
        Ok(Comic {
            id: row.get(0)?,
            year: row.get(2)?,
            chapter: row.get(3)?,
            completed: row.get(4)?,
            unique_id: row.get(5)?,
            date: row.get(6)?,
            title: row.get(7)?,
        })
    })?;
    let mut data = Vec::new();
    let mut comic: Vec<Comic> = comic_iter.collect::<Result<Vec<_>, _>>()?;
    comic.sort_by(|a, b| a.date.cmp(&b.date));

    for c in comic {
        data.push(vec![
            c.id.cell(),
            c.title.cell(),
            c.year.cell(),
            c.chapter.cell(),
            c.completed.cell(),
            c.date.cell(),
        ]);
    }

    let table = data
        .table()
        .title(vec![
            "ID".cell().bold(true),
            "TITLE".cell().bold(true),
            "Year".cell().bold(true),
            "CHAPTER".cell().bold(true),
            "COMPLETED".cell().bold(true),
            "DATE".cell().bold(true),
        ])
        .bold(true);

    print_stdout(table)?;

    Ok(())
}

pub fn chapter(id: i64) -> Result<()> {
    let c = conn();
    println!("How many chapters to add");
    let additions: i32 = input().parse().expect("!Integer");
    let chapter = update_chapter(additions, id);
    let current_date: DateTime<Local> = Local::now();
    let date = current_date.format("%Y/%m/%d/%H/%M/%S").to_string();
    c.execute(
        "UPDATE comic SET 
        chapter = COALESCE(NULLIF(?2, ''), chapter), 
        date = COALESCE(NULLIF(?3, ''), date) 
    WHERE id = ?1",
        (id, &chapter, &date),
    )?;
    println!("Updated!");

    Ok(())
}

fn get_chapter(id: i64) -> Result<String, Box<dyn Error>> {
    let mut chapter = String::new();
    let c = conn();
    let mut stmt = c.prepare("SELECT chapter FROM comic WHERE id = ?1")?;

    let rows = stmt.query_map([id], |row| row.get::<_, String>(0))?;

    for row in rows {
        chapter = row?;
    }

    Ok(chapter)
}

fn update_chapter(number: i32, id: i64) -> String {
    let current_chapter = get_chapter(id).unwrap();
    let mut chars: Vec<char> = current_chapter.chars().collect();
    let mut count = 0;
    let mut add = 0;
    let mut chapter = String::new();
    chars.reverse();
    for c in &chars {
        if c.is_numeric() {
            chapter = format!("{} {}", chapter, c);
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
    let mut numbers: Vec<i32> = chapter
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
    let new_chapter = format!("{}{}", before, after);
    new_chapter
}
