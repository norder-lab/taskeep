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
        Command::List => { list() },
        Command::All => { all() },
        Command::Done => { done(args) },
        Command::Del => { del(args) },
        Command::Edit => { edit() },
    }
    Ok(())
}

// TODO: ヘルプを書く
pub fn help() {
    println!("this is help");
}

pub fn add(args: Vec<String>) -> Result<(), String>{
    if args.is_empty() { return Err("Contents is None".to_string()) }

    // TODO: jsonlに追加処理
    jsonlhandler::add(&args[0])?;

    Ok(())
}

pub fn list() {
    // TODO: jsonlから取得して表示(done==falseのみ)
}

pub fn all() {
    // TODO: jsonlから取得して表示
}

pub fn done(args: Vec<String>) {
    if args.is_empty() {
        // TODO: pickuiを利用して開く(選択されたらdoneする)
    } else {
        // TODO: 対象idを全てdoneにする
    }
}

pub fn del(args: Vec<String>) {
    if args.is_empty() {
        // TODO: pickuiを利用して開く(選択されたらdelする)
    } else {
        // TODO: 対象idを全てdelする
    }
}

pub fn edit() {
    // TODO: 標準のエディタでjsonlを開く
}

/*

## pickuiの基本的な使い方

MenuOptions を生成して pickui::run_menu を呼び出し,返却された MenuOutcome を分岐処理します.

usepickui::{MenuOptions,MenuOutcome,SelectKey};

fnmain()->std::io::Result<()>{
    letoptions=MenuOptions{
    title:"Selectanitem".to_string(),
    items:vec![
        "Apple".to_string(),
        "Banana".to_string(),
        "Cherry".to_string(),
    ],
    enable_command_mode:true,
};

matchpickui::run_menu(options)?{
    MenuOutcome::Selected{index,key}=>{
        letaction=matchkey{
            SelectKey::LowerO=>"opened",
            SelectKey::UpperO=>"openedinaltmode",
        };
        println!("Item{}{}",index,action);
    }
    MenuOutcome::Command(args)=>println!("Command:{:?}",args),
    MenuOutcome::Cancelled=>println!("Cancelled"),
}

Ok(())
}

*/
