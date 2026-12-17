use chrono::{Local, DateTime};
use jellie::{Error, JsonlFile}; 
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Task {
    pub id: usize,
    pub done: bool,
    pub content: String,
    pub at: DateTime<Local>
}


pub fn add(content: &str) -> Result<(), String> {
    let jfile: JsonlFile = JsonlFile::new("./taskeep.jsonl");

    // ファイルを読み込むが、なかったら空ベクタ
    let tasks: Vec<Task> = get().unwrap_or_default();

    // 最大のidを探す
    let max_val: usize = tasks.iter().map(|t| t.id).max().unwrap_or(0);

    let task: Task = Task {
        id: max_val + 1,
        done: false,
        content: content.to_string(),
        at: Local::now(),
    };

    if jfile.add(&[task]).is_err() { return Err("ファイルへの追記に失敗しました".to_string()); };

    Ok(())
}

pub fn del(id: usize) -> Result<Task, String> {
    let jfile: JsonlFile = JsonlFile::new("./taskeep.jsonl");

    let mut tasks: Vec<Task> = get()?;

    let pos = match tasks.iter().position(|t| t.id == id) {
        Some(p) => p,
        _ => return Err(format!("対象id( {} )が見つかりませんでした", id))
    };

    tasks.remove(pos);

    if jfile.write(&tasks).is_err() { return Err("タスクの更新に失敗しました".to_string()) };

    Ok(tasks[pos].clone())
}

pub fn get() -> Result<Vec<Task>, String> {
    let jfile: JsonlFile = JsonlFile::new("./taskeep.jsonl");
    match jfile.get::<Task>() {
        Ok(tasks) => Ok(tasks),
        Err(_) => Err("ファイルの読み込みに失敗しました".to_string()),
    }
}

pub fn done(id: usize) -> Result<Task, String> {
    let jfile: JsonlFile = JsonlFile::new("./taskeep.jsonl");

    let mut tasks: Vec<Task> = get()?;

    let task = match tasks.iter_mut().find(|t| t.id == id) {
        Some(t) => t,
        _ => return Err(format!("対象id( {} )が見つかりませんでした", id))
    };

    task.done = true;
    let task = task.clone();

    if jfile.write(&tasks).is_err() { return Err("タスクの更新に失敗しました".to_string()) };

    Ok(task)
}
