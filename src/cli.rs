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
    /// sekkai の入力ログを確定文字列のテキストと代理指標にする（書き出し先はリポジトリの外）
    ImportLog(ImportLogArgs),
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
    /// 設定ファイルの counting を上書きする（流す左の文節の右の入力済み文節の数え方。gold: 正解境界、eng: エンジンの文節、stable:K: 区切りが K - 1 回の判定を続けて生き延びたエンジンの文節、K は 1 以上の整数。gold 以外は --rule m003 かつ --step keystroke のときだけ）
    #[arg(long, value_name = "gold|eng|stable:K", value_parser = crate::sim::Counting::parse)]
    pub counting: Option<crate::sim::Counting>,
    /// 設定ファイルの punct を上書きする（句読点の扱い。attach: 前の文節に付けて数えない、count: M003 と同じ。attach が効くのは m003 の規則の打鍵単位だけ）
    #[arg(long, value_name = "attach|count", value_parser = punct_parser())]
    pub punct: Option<crate::sim::Punct>,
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
    /// 設定ファイルの counting を上書きする（流す左の文節の右の入力済み文節の数え方。gold: 正解境界、eng: エンジンの文節、stable:K: 区切りが K - 1 回の判定を続けて生き延びたエンジンの文節、K は 1 以上の整数。gold 以外は --rule m003 かつ --step keystroke のときだけ）
    #[arg(long, value_name = "gold|eng|stable:K", value_parser = crate::sim::Counting::parse)]
    pub counting: Option<crate::sim::Counting>,
    /// 設定ファイルの punct を上書きする（句読点の扱い。attach: 前の文節に付けて数えない、count: M003 と同じ。attach が効くのは m003 の規則の打鍵単位だけ）
    #[arg(long, value_name = "attach|count", value_parser = punct_parser())]
    pub punct: Option<crate::sim::Punct>,
    /// 打鍵をかなにするローマ字表
    #[arg(long, default_value = "config/romaji.tsv")]
    pub romaji: std::path::PathBuf,
    /// 設定ファイルの decision.threshold_nats を上書きする（0 以上の有限の値。範囲外は終了コード 2 で何も書かない）
    #[arg(long, value_name = "F64", allow_negative_numbers = true)]
    pub threshold_nats: Option<f64>,
    /// 設定ファイルの decision.hold を上書きする（1..=4。範囲外は終了コード 2 で何も書かない）
    #[arg(long, value_name = "N", allow_negative_numbers = true)]
    pub hold: Option<i64>,
    /// 比較の掃引（保留数・読点・右の文脈・閾値）と下書きのみの区切りに使う文数の上限（採用後の文の先頭から。主設定は常に全文）
    #[arg(long, default_value_t = 500, value_parser = clap::value_parser!(u64).range(1..))]
    pub sweep_limit: u64,
}

#[derive(clap::Args, Debug)]
pub struct ImportLogArgs {
    /// sekkai の入力ログ置き場（省略時は $XDG_STATE_HOME/sekkai/log、なければ $HOME/.local/state/sekkai/log）
    #[arg(long)]
    pub log_dir: Option<std::path::PathBuf>,
    /// log.txt と import-summary.json の書き出し先（省略時は ${TACITYPE_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/tacitype}/log。git のリポジトリの中は拒む）
    #[arg(long)]
    pub out: Option<std::path::PathBuf>,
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

/// `--punct attach|count` (sekkai-rule `parse_punct`; the values are listed in `--help`).
fn punct_parser() -> impl clap::builder::TypedValueParser<Value = crate::sim::Punct> {
    use clap::builder::TypedValueParser as _;
    clap::builder::PossibleValuesParser::new(["attach", "count"])
        .try_map(|s: String| crate::engine::parse_punct(&s))
}
