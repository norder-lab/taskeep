use std::path::Path;

use edit;

use pickui::{MenuOptions,MenuOutcome,SelectKey};

use crate::jsonlhandler;

#[derive(Debug)]
pub enum Command {
    Help,
    Add,
    List,
    All,
    Done,
    Del,
    Edit
}

// 文字列から対応したEnumを返す
pub fn get_command(arg: &str) -> Result<Command, String> {
    match arg {
        "help" => { Ok(Command::Help) }
        "add" => { Ok(Command::Add) },
        "list" => { Ok(Command::List) },
        "all" => { Ok(Command::All) },
        "done" => { Ok(Command::Done) },
        "del" => { Ok(Command::Del) },
        "edit" => { Ok(Command::Edit) },
        _ => { Err("Command Not Found".to_string()) }
    }
}

// コマンドの実行
pub fn run_command(cmd: Command, args: Vec<String>) -> Result<(), String> {
    match cmd {
        Command::Help => { help() },
        Command::Add => { add(args)? },
        Command::List => { list()? },
        Command::All => { all()? },
        Command::Done => { done(args)? },
        Command::Del => { del(args)? },
        Command::Edit => { data_edit()? },
    }
    Ok(())
}

// TODO: ヘルプを書く
pub fn help() {
    println!("this is help");
}

pub fn add(args: Vec<String>) -> Result<(), String>{
    if args.is_empty() { return Err("Contents is None".to_string()) }

    jsonlhandler::add(&args[0])?;
    println!("タスクに [{}] を追加しました", args[0]);

    Ok(())
}

pub fn list() -> Result<(), String> {
    let tasks: Vec<jsonlhandler::Task> = jsonlhandler::get()?;
    println!(" id   content");
    println!("────────────────────────────────────────────────────────────────────────");
    for task in tasks {
        if !task.done {
            println!(" {:<4} {}", task.id, task.content);
        }
    }
    Ok(())
}

pub fn all() -> Result<(), String> {
    let tasks: Vec<jsonlhandler::Task> = jsonlhandler::get()?;
    println!(" id   content");
    println!("────────────────────────────────────────────────────────────────────────");
    for task in tasks {
        println!(" {:<4} {}", task.id, task.content);
    }
    Ok(())
}

pub fn done(mut args: Vec<String>) -> Result<(), String> {
    if args.is_empty() {
        let tasks: Vec<jsonlhandler::Task> = jsonlhandler::get()?;
        let id = match pickui(&tasks) { Some(i) => i, _ => return Ok(()) };
        args.push(id.to_string());
    }

    for arg in args {
        if let Ok(id) = arg.parse::<usize>() {
            let task = jsonlhandler::done(id)?;
            println!("タスク [{}] を完了しました", task.content);
        } else {
            return Err(format!("{} は数値ではありません", arg).to_string())
        };
    }
    Ok(())
}

pub fn del(mut args: Vec<String>) -> Result<(), String> {
    if args.is_empty() {
        let tasks: Vec<jsonlhandler::Task> = jsonlhandler::get()?;
        let id = match pickui(&tasks) { Some(i) => i, _ => return Ok(()) };
        args.push(id.to_string());
    }

    for arg in args {
        if let Ok(id) = arg.parse::<usize>() {
            let task = jsonlhandler::del(id)?;
            println!("タスク [{}] を削除しました", task.content);
        } else {
            return Err(format!("{} は数値ではありません", arg).to_string())
        };
    }
    Ok(())
}

pub fn data_edit() -> Result<(), String> {
    if edit::edit_file(Path::new("./taskeep.jsonl")).is_err() {
        return Err("ファイルをエディタで開けませんでした".to_string());
    }
    Ok(())
}

// Taskベクタを受け取り、選択したidを返す
fn pickui(tasks: &[jsonlhandler::Task]) -> Option<usize> {
    let options = MenuOptions {
        title:"Tasks".to_string(),
        items:tasks.iter().map(|t| format!("[{:>3}] {}", t.id, t.content).to_string()).collect(),
        enable_command_mode:false,
    };

    match pickui::run_menu(options).unwrap() {
        MenuOutcome::Selected{index, ..} => Some(tasks[index].id),
        pickui::MenuOutcome::Command(_) | pickui::MenuOutcome::Cancelled => None,
    }
}
