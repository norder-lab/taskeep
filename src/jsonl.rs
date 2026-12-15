use chrono::{Local, DateTime};
use jellie::{Error, JsonlFile}; 
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct Task {
    id: usize,
    done: bool,
    content: String,
    at: DateTime<Local>
}


pub fn add(content: String) -> Result<(), String> {
    let jfile: JsonlFile = JsonlFile::new("./taskeep.jsonl");
    // TEST:
    let task: Vec<Task> = vec![Task {
        id: 0,
        done: false,
        content: content,
        at: Local::now(),
    }];
    jfile.add(&task);
    Ok(())
}

pub fn del(id: usize) -> Result<(), String> {
    let jfile: JsonlFile = JsonlFile::new("./taskeep.jsonl");
    // TODO: ファイルがなければファイルが見つかりませんとエラー出す
    // TODO: jsonlから対象idのものを削除する
    Ok(())
}

pub fn get() -> Result<(), String> {
    let jfile: JsonlFile = JsonlFile::new("./taskeep.jsonl");
    // TODO: ファイルがなければファイルが見つかりませんとエラー出す
    // TODO: jsonlから構造体リストを返す
    Ok(())
}

pub fn done(id: usize) -> Result<(), String> {
    let jfile: JsonlFile = JsonlFile::new("./taskeep.jsonl");
    // TODO: ファイルがなければファイルが見つかりませんとエラー出す
    // TODO: jsonlから対象idのもののdoneをtrueに変更
    Ok(())
}
