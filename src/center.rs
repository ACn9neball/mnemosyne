use cli_table::*;
use rusqlite::{Connection, Result};
use std::{error::Error, fs, io};

#[derive(Debug)]
struct Main {
    unique_id: i64,
    title: String,
}

pub fn update(id: i64) -> Result<()> {
    let c = conn();
    println!("Title");
    let title: String = input();
    let main = Main {
        unique_id: 0,
        title: title.clone(),
    };
    c.execute(
        "UPDATE main SET title = COALESCE(NULLIF(?2, ''), title) WHERE unique_id = ?1",
        (id, &main.title),
    )?;
    println!("{} added.", title);

    Ok(())
}

pub fn display() -> Result<(), Box<dyn Error>> {
    let c = conn();
    let mut all = c.prepare("SELECT * FROM main")?;
    let main_iter = all.query_map([], |row| {
        Ok(Main {
            unique_id: row.get(0)?,
            title: row.get(1)?,
        })
    })?;
    let mut data = Vec::new();
    for main in main_iter {
        let m = main.unwrap();
        data.push(vec![
            m.unique_id.cell().bold(true),
            m.title.cell().bold(true),
        ]);
    }

    let table = data
        .table()
        .title(vec![
            "Unique_ID".cell().bold(true),
            "Title".cell().bold(true),
        ])
        .bold(true);

    print_stdout(table)?;

    Ok(())
}

pub fn search() -> Result<(), Box<dyn Error>> {
    let c = conn();
    println!("Title");
    let value = input();
    let mut all = c.prepare("SELECT * FROM main WHERE main.title LIKE ?1")?;

    let sp = format!("%{}%", value);
    let main_iter = all.query_map([&sp], |row| {
        Ok(Main {
            unique_id: row.get(0)?,
            title: row.get(1)?,
        })
    })?;
    let mut data = Vec::new();
    for main in main_iter {
        let m = main.unwrap();
        data.push(vec![
            m.unique_id.cell().bold(true),
            m.title.cell().bold(true),
        ]);
    }

    let table = data
        .table()
        .title(vec![
            "Unique_ID".cell().bold(true),
            "Title".cell().bold(true),
        ])
        .bold(true);

    print_stdout(table)?;

    Ok(())
}

fn input() -> String {
    let mut value: String = String::new();
    io::stdin().read_line(&mut value).expect("Failed");

    return value.trim().parse().unwrap();
}

fn conn() -> Connection {
    let name = "mnemosyne";
    let mut path = dirs::config_dir().ok_or("No system config file").unwrap();
    path.push(name);
    fs::create_dir_all(&path).unwrap();

    let data = "database.db";
    path.push(data);
    let db: &str = path.to_str().unwrap();
    let c = Connection::open(db).unwrap();
    return c;
}
