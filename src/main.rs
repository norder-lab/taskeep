use std::env;

mod command;
mod jsonlhandler;
use crate::command::*;

fn main() {
    let args: Vec<String> = env::args().collect();
    if let Err(error) = run(args) {
        println!("{}", error);
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    // 引数が存在しなかったらhelpを実行
    if args.len() <= 1 { 
        command::help();
        return Ok(())
    }

    let cmd: Command = get_command(&args[1])?;

    // 引数があったら格納(なかった場合どうなるの？)
    let args: Vec<String> = args[2..].to_vec();

    run_command(cmd, args)?;

    Ok(())
}


