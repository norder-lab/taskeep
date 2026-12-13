use chrono::{Local, DateTime};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::io::prelude::*;

#[derive(Serialize)]
pub struct Task {
    id: usize,
    done: bool,
    content: String,
    at: DateTime<Local>
}

pub fn add(content: String) -> Result<(), String> {
    let task: Task = Task {
        id: 0,
        done: false,
        content: content,
        at: Local::now(),
    };
    let mut file = OpenOptions::new().create(true).append(true).open("./taskeep.jsonl").map_err(|e| e.to_string())?;
    serde_json::to_writer(&mut file, &task).map_err(|e| e.to_string())?;
    writeln!(&mut file).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn del(id: usize) -> Result<(), String> {
    // TODO: ファイルがなければファイルが見つかりませんとエラー出す
    // TODO: jsonlから対象idのものを削除する
    Ok(())
}

pub fn get() -> Result<(), String> {
    // TODO: ファイルがなければファイルが見つかりませんとエラー出す
    // TODO: jsonlから構造体リストを返す
    Ok(())
}

pub fn done(id: usize) -> Result<(), String> {
    // TODO: ファイルがなければファイルが見つかりませんとエラー出す
    // TODO: jsonlから対象idのもののdoneをtrueに変更
    Ok(())
}
