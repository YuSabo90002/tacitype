//! Command-line interface. Each subcommand's arguments are handed to that module's `run_cli`.

use crate::assets::Model;

#[derive(clap::Parser, Debug)]
#[command(name = "tacitype", version, about = "エンジン主導の暗黙確定型日本語入力のオフライン検証")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(clap::Subcommand, Debug)]
pub enum Command {
    /// Zenz::score 1回の時間を計測し、README 値と比べる
    Bench(BenchArgs),
    /// コーパスを前処理して JSONL を作る
    Prep(PrepArgs),
    /// 決定と切り離しの規則でシミュレーションする
    Sim(SimArgs),
    /// 指標表・グラフ・誤確定一覧を作る
    Eval(EvalArgs),
    /// 履歴学習（前半で学び、後半で効果を測る）
    Learn(LearnArgs),
}

#[derive(clap::Args, Debug)]
pub struct BenchArgs {
    /// 計測するモデル（複数可。省略時は xsmall と small の両方）
    #[arg(long = "model", value_enum)]
    pub models: Vec<Model>,
    /// 計測用の読みを何周するか
    #[arg(long, default_value_t = 3)]
    pub laps: usize,
    /// 結果の CSV
    #[arg(long, default_value = "out/bench/bench.csv")]
    pub out: std::path::PathBuf,
    /// 比が 2.0 以上のモデルがあれば終了コード 3 で終わる
    #[arg(long)]
    pub fail_on_slow: bool,
}

#[derive(clap::Args, Debug)]
pub struct PrepArgs {
    /// 入力のファイルまたはディレクトリ（リポジトリ外のパスでよい）
    #[arg(required = true)]
    pub inputs: Vec<std::path::PathBuf>,
    #[arg(long, default_value = "out/prep/corpus.jsonl")]
    pub out: std::path::PathBuf,
    #[arg(long, default_value = "config/romaji.tsv")]
    pub romaji: std::path::PathBuf,
}

#[derive(clap::Args, Debug)]
pub struct SimArgs {
    #[arg(long, default_value = "out/prep/corpus.jsonl")]
    pub corpus: std::path::PathBuf,
    #[arg(long, default_value = "config/default.toml")]
    pub config: std::path::PathBuf,
    /// 設定ファイルの model を上書きする
    #[arg(long, value_enum)]
    pub model: Option<Model>,
    #[arg(long, default_value = "out/sim")]
    pub out: std::path::PathBuf,
    /// 設定ファイルの step を上書きする（keystroke: 1 打鍵ずつ、bunsetsu: M001 の正解文節 1 つずつ）
    #[arg(long, value_enum)]
    pub step: Option<crate::sim::Step>,
    /// 設定ファイルの rule を上書きする（m003: 流す時点で決める規則、m002: M002 の規則）
    #[arg(long, value_enum)]
    pub rule: Option<crate::sim::Rule>,
    /// 設定ファイルの right_reading を上書きする（m003 の規則で判定に使う読み。preedit: preedit 全体、completed: 入りきった正解文節の終わりまで）
    #[arg(long, value_enum)]
    pub right_reading: Option<crate::sim::RightReading>,
    /// 打鍵をかなにするローマ字表
    #[arg(long, default_value = "config/romaji.tsv")]
    pub romaji: std::path::PathBuf,
}

#[derive(clap::Args, Debug)]
pub struct EvalArgs {
    #[arg(long, default_value = "out/prep/corpus.jsonl")]
    pub corpus: std::path::PathBuf,
    #[arg(long, default_value = "config/default.toml")]
    pub config: std::path::PathBuf,
    /// 設定ファイルの model を上書きする
    #[arg(long, value_enum)]
    pub model: Option<Model>,
    #[arg(long, default_value = "out/eval")]
    pub out: std::path::PathBuf,
    /// 設定ファイルの step を上書きする（keystroke: 1 打鍵ずつ、bunsetsu: M001 の正解文節 1 つずつ）
    #[arg(long, value_enum)]
    pub step: Option<crate::sim::Step>,
    /// 設定ファイルの rule を上書きする（m003: 流す時点で決める規則、m002: M002 の規則）
    #[arg(long, value_enum)]
    pub rule: Option<crate::sim::Rule>,
    /// 設定ファイルの right_reading を上書きする（m003 の規則で判定に使う読み。preedit: preedit 全体、completed: 入りきった正解文節の終わりまで）
    #[arg(long, value_enum)]
    pub right_reading: Option<crate::sim::RightReading>,
    /// 打鍵をかなにするローマ字表
    #[arg(long, default_value = "config/romaji.tsv")]
    pub romaji: std::path::PathBuf,
    /// 比較の掃引（保留数・読点・右の文脈・閾値）と下書きのみの区切りに使う文数の上限（採用後の文の先頭から。主設定は常に全文）
    #[arg(long, default_value_t = 500, value_parser = clap::value_parser!(u64).range(1..))]
    pub sweep_limit: u64,
}

#[derive(clap::Args, Debug)]
pub struct LearnArgs {
    #[arg(long, default_value = "out/prep/corpus.jsonl")]
    pub corpus: std::path::PathBuf,
    #[arg(long, default_value = "config/default.toml")]
    pub config: std::path::PathBuf,
    /// 設定ファイルの model を上書きする
    #[arg(long, value_enum)]
    pub model: Option<Model>,
    #[arg(long, default_value = "out/learn")]
    pub out: std::path::PathBuf,
    /// 設定ファイルの step を上書きする（keystroke: 1 打鍵ずつ、bunsetsu: M001 の正解文節 1 つずつ）
    #[arg(long, value_enum)]
    pub step: Option<crate::sim::Step>,
    /// 設定ファイルの rule を上書きする（m003: 流す時点で決める規則、m002: M002 の規則）
    #[arg(long, value_enum)]
    pub rule: Option<crate::sim::Rule>,
    /// 設定ファイルの right_reading を上書きする（m003 の規則で判定に使う読み。preedit: preedit 全体、completed: 入りきった正解文節の終わりまで）
    #[arg(long, value_enum)]
    pub right_reading: Option<crate::sim::RightReading>,
    /// 打鍵をかなにするローマ字表
    #[arg(long, default_value = "config/romaji.tsv")]
    pub romaji: std::path::PathBuf,
}
