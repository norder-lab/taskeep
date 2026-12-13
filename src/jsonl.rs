use chrono::{Local, DateTime};

pub struct Data {
    id: usize,
    done: bool,
    content: String,
    at: DateTime<Local>
}

pub fn crate_file() {
    // TODO: taskeep.jsonlをカレント直下に作成するが、すでに存在していたら作成しない
}

pub fn add(content: String, timestamp) -> Result<(), String> {
    // TODO: ファイルがなければファイルが見つかりませんとエラー出す
    // TODO: jsonlにデータを追加(データ形式は仕様書参照)
    // TODO: timestampはchronoで、仕様書と同じ形式でなくても可
    Ok(())
}

pub fn del(id: usize) -> Result<(), String> {
    // TODO: ファイルがなければファイルが見つかりませんとエラー出す
    // TODO: jsonlから対象idのものを削除する
    Ok(())
}

pub fn get() -> Result<(), String> {
    // TODO: ファイルがなければファイルが見つかりませんとエラー出す
    // TODO: jsonlから対象idのものを返す
    Ok(())
}

pub fn done() -> Result<(), String> {
    // TODO: ファイルがなければファイルが見つかりませんとエラー出す
    // TODO: jsonlから対象idのもののdoneをtrueに変更
    Ok(())
}
