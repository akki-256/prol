use clap::{Args, Parser, Subcommand};
use inquire::{Select, error::InquireError};

mod commands;
use crate::commands::record::record;

/// CLI上で機能する支出管理アプリ
#[derive(Parser, Debug)]
#[command(name = "prol")]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// 実行するサブコマンド。指定がない場合は対話モード(TUI)を起動する
    #[command(subcommand)]
    pub command: Option<Commands>,
}

// Record用の引数をまとめた構造体
#[derive(Args, Debug)]
#[command(
    override_usage = "prol record\n   [CATEGORY] [VALUE]\n  category=[CATEGORY] value=[VALUE]\n   [CATEGORY]+=[VALUE]\n"
)]
pub struct RecordArgs {
    args: Option<Vec<String>>,
    // カテゴリ名
    // pub category: Option<String>,
    // /// 金額（四則演算式を許容）
    // pub value: Option<String>,
    // #[arg(short, long)]
    // pub name: Option<String>,
    // #[arg(short, long)]
    // pub memo: Option<String>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// 出金履歴を保存する
    Record(RecordArgs),

    /// 出金カテゴリの操作を行う
    Category {
        #[command(subcommand)]
        action: Option<CategoryAction>,
    },

    /// 出金履歴を表示する
    Show {
        /// 表示したいカテゴリ名
        #[arg(short, long)]
        category: Option<String>,
    },

    /// カメラを起動し、レシートを撮影して出金履歴を保存する
    Photo {
        /// 使用するカメラ番号
        #[arg(short, long)]
        camera: Option<u32>,
    },

    /// 写真フォルダの画像を入力として出金履歴を保存する
    Image {
        /// 画像ファイルのパス
        #[arg(short, long)]
        file: Option<String>,
    },

    /// サブスク料金の登録を行う
    Subscribe {
        /// 期日 (yyyy/mm/dd)
        #[arg(short, long)]
        date: Option<String>,
    },
}

#[derive(Subcommand, Debug)]
pub enum CategoryAction {
    /// カテゴリを追加する
    Add {
        /// 追加するカテゴリ名
        name: String,
    },
    /// カテゴリ一覧を表示する
    List,
}

fn main() {
    let args = Cli::parse();
    match args.command {
        Some(args) => {
            run_command(args);
        }
        None => {
            select_command();
        }
    }
}

fn run_command(command: Commands) {
    match command {
        Commands::Record(RecordArgs { args }) => {
            record(RecordArgs { args });
        }
        Commands::Category { action } => {
            println!("category: action={:?}", action);
        }
        Commands::Show { category } => {
            println!("show: category={:?}", category);
        }
        Commands::Photo { camera } => {
            println!("photo: camera={:?}", camera);
        }
        Commands::Image { file } => {
            println!("image: file={:?}", file);
        }
        Commands::Subscribe { date } => {
            println!("subscribe: date={:?}", date);
        }
    }
}

fn select_command() {
    let options: Vec<&str> = vec![
        "Record a new expense",
        "Manage categories",
        "Show expense history",
        "Take a photo of a receipt",
        "Import an image of a receipt",
        "Register a subscription fee",
    ];

    let ans: Result<&str, InquireError> = Select::new("", options).prompt();
    match ans {
        Ok(select) => match select {
            "Record a new expense" => record(RecordArgs { args: None }),
            "Manage categories" => println!("You selected: Manage categories"),
            "Show expense history" => println!("You selected: Show expense history"),
            "Take a photo of a receipt" => println!("You selected: Take a photo of a receipt"),
            "Import an image of a receipt" => {
                println!("You selected: Import an image of a receipt")
            }
            "Register a subscription fee" => println!("You selected: Register a subscription fee"),
            _ => unreachable!(),
        },
        Err(err) => {
            println!("Error: {}", err);
        }
    }
}
