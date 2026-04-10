mod constants;
mod encoder;
mod generators;
mod plotter;
mod simulation;
mod splitters;

use clap::{Arg, Command as ClapCommand};
use plotter::plot_results;
use simulation::simulate;

fn main() {
    let matches = ClapCommand::new("发电量-容量模拟程序")
        .version("0.1.0")
        .author("Your Name")
        .about("模拟游戏中的发电量与容量的关系")
        .arg(
            Arg::new("load_power")
                .help("用电功率（单位/秒）")
                .required(true)
                .value_parser(clap::value_parser!(f64)),
        )
        .arg(
            Arg::new("gen_power")
                .short('g')
                .long("gen_power")
                .help("单台发电机输出功率（单位/秒），默认420")
                .default_value("420")
                .value_parser(clap::value_parser!(f64)),
        )
        .arg(
            Arg::new("gen_count")
                .short('c')
                .long("gen_count")
                .help("发电机数量，默认4")
                .default_value("4")
                .value_parser(clap::value_parser!(usize)),
        )
        .arg(
            Arg::new("splitters")
                .short('s')
                .long("splitters")
                .help("分流器数量（编码器位数），默认13")
                .default_value("13")
                .value_parser(clap::value_parser!(usize)),
        )
        .arg(
            Arg::new("duration")
                .short('d')
                .long("duration")
                .help("模拟时长（秒），默认400秒")
                .default_value("400")
                .value_parser(clap::value_parser!(f64)),
        )
        .arg(
            Arg::new("redundancy_abs")
                .short('r')
                .long("redundancy-abs")
                .help("绝对冗余功率（单位/秒）")
                .value_parser(clap::value_parser!(f64))
                .conflicts_with("redundancy_percent"),
        )
        .arg(
            Arg::new("redundancy_percent")
                .short('p')
                .long("redundancy-percent")
                .help("百分比冗余（用电功率的百分比）")
                .value_parser(clap::value_parser!(f64))
                .conflicts_with("redundancy_abs"),
        )
        .get_matches();

    let load = *matches.get_one::<f64>("load_power").unwrap();
    let gen_power = *matches.get_one::<f64>("gen_power").unwrap();
    let gen_count = *matches.get_one::<usize>("gen_count").unwrap();
    let num_splitters = *matches.get_one::<usize>("splitters").unwrap();
    let duration = *matches.get_one::<f64>("duration").unwrap();

    let redundancy_abs = matches.get_one::<f64>("redundancy_abs").copied();
    let redundancy_percent = matches.get_one::<f64>("redundancy_percent").copied();

    let (total_redundancy, redundancy_desc) = match (redundancy_abs, redundancy_percent) {
        (None, None) => (1.0, "绝对冗余（默认）: 1.0 单位/秒".to_string()),
        (Some(abs), _) => (abs, format!("绝对冗余: {} 单位/秒", abs)),
        (_, Some(pct)) => {
            let val = load * pct / 100.0;
            (val, format!("百分比冗余: {}% (即 {:.2} 单位/秒)", pct, val))
        }
    };

    let max_possible_power = gen_count as f64 * gen_power;
    if load < 0.0 || load > max_possible_power {
        eprintln!(
            "警告：用电功率 {} 超出合理范围 [0, {}]，模拟仍将继续但可能储能耗尽。",
            load, max_possible_power
        );
    }

    println!("\n===== 模拟参数 =====");
    println!("用电功率: {} 单位/秒", load);
    println!("冗余模式: {}", redundancy_desc);
    println!("发电机功率: {} 单位/秒/台", gen_power);
    println!("发电机数量: {}", gen_count);
    println!("分流器数量: {}", num_splitters);
    println!("模拟时长: {} 秒", duration);
    println!("储能容量上限: {} 单位", constants::MAX_CAPACITY);
    println!("==================\n");

    let (power_hist, storage_hist, avg_power, avg_storage, encode_table) = simulate(
        load,
        gen_power,
        gen_count,
        num_splitters,
        duration,
        total_redundancy,
    );

    println!("\n========== 模拟结果 ==========");
    println!("平均发电功率: {:.2} 单位/秒", avg_power);
    println!("平均储存电量: {:.2} 单位", avg_storage);
    println!("编码表（二进制）: {}", encode_table);
    println!("==============================\n");

    let steps = power_hist.len();
    let time_axis: Vec<f64> = (0..steps)
        .map(|i| i as f64 * constants::TIME_STEP)
        .collect();

    plot_results(
        &time_axis,
        &power_hist,
        &storage_hist,
        load,
        avg_power,
        avg_storage,
        &encode_table,
    );
}
