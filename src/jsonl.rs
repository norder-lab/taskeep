pub struct Data {
    id: usize,
    done: bool,
    content: String,
    at: // TODO: 形式書く
}

pub fn crate_file() {
    // TODO: taskeep.jsonlをカレント直下に作成するが、すでに存在していたら作成しない
}

pub fn add(content: String, timestamp) -> Result<(), String> {
    // TODO: ファイルがなければファイルが見つかりませんとエラー出す
    // TODO: jsonlにデータを追加(データ形式は仕様書参照)
    // TODO: timestampはchronoで、仕様書と同じ形式でなくても可
}

pub fn del(id: usize) -> Result<(), String> {
    // TODO: ファイルがなければファイルが見つかりませんとエラー出す
    // TODO: jsonlから対象idのものを削除する
}

pub fn get() -> Result<(), String> {
    // TODO: ファイルがなければファイルが見つかりませんとエラー出す
    // TODO: jsonlから対象idのものを返す
}

pub fn done() -> Result<(), String> {
    // TODO: ファイルがなければファイルが見つかりませんとエラー出す
    // TODO: jsonlから対象idのもののdoneをtrueに変更
}
