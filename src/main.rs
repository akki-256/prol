use clap::Parser;
use clap::Subcommand;

/// CLI上で機能する支出管理アプリ
#[derive(Parser, Debug)]
#[command(name = "pral")]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// 実行するサブコマンド。指定がない場合は対話モード(TUI)を起動する
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// 出金履歴を保存する
    Recode {
        /// カテゴリ名
        #[arg(short, long)]
        category: Option<String>,

        /// 金額（四則演算式を許容）
        #[arg(short, long)]
        value: Option<String>,
        // 必須ではない商品名やメモもCLIから一発で渡せるようにしておくのも便利です
        // #[arg(short, long)]
        // name: Option<String>,
        // #[arg(short, long)]
        // memo: Option<String>,
    },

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
    println!("{:?}", command);
}

fn select_command() {
    println!("select");
}
