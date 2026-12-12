use std::env;

#[derive(Debug)]
enum Commands {
    Add,
    List,
    All,
    Done,
    Del,
    Edit
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if let Err(error) = run(args) {
        println!("{}", error);
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    if args.len() <= 1 {
        help();
        return Ok(())
    }

    // コマンドをCommandsに変換して格納
    let cmd: Commands = get_command(&args[1])?;

    // 引数があったら格納
    let args: Vec<String> = args[2..].to_vec();

    run_command(cmd, args)?;

    Ok(())
}

// 文字列から対応したEnumを返す
fn get_command(arg: &str) -> Result<Commands, String> {
    match arg {
        "add" => { Ok(Commands::Add) },
        "list" => { Ok(Commands::List) },
        "all" => { Ok(Commands::All) },
        "done" => { Ok(Commands::Done) },
        "del" => { Ok(Commands::Del) },
        "edit" => { Ok(Commands::Edit) },
        _ => { Err("Command Not Found".to_string()) }
    }
}

// コマンドの実行
fn run_command(cmd: Commands, args: Vec<String>) -> Result<(), String> {
    match cmd {
        Commands::Add => { add(args)? },
        Commands::List => { list() },
        Commands::All => { all() },
        Commands::Done => { done(args) },
        Commands::Del => { del(args) },
        Commands::Edit => { edit() },
    }
    Ok(())
}

// TODO: ヘルプを書く
fn help() {
    println!("this is help");
}

fn add(args: Vec<String>) -> Result<(), String>{
    if args.len() < 1 { Err("Contents is None".to_string()) }

    // TODO: jsonlに追加処理

    Ok(())
}

fn list() {
    // TODO: jsonlから取得して表示
}

fn all() {
    // TODO: jsonlから取得して表示
}

fn done(args: Vec<String>) {
    if args.len() < 1 {
        // TODO: 
    } else {
        // TODO: 
    }
}

fn del(args: Vec<String>) {
    if args.len() < 1 {
        // TODO: 
    } else {
        // TODO: 
    }
}

fn edit() {
    // TODO: 
}


