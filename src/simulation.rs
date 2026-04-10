use crate::constants::{BATTERY_DURATION, MAX_CAPACITY, TIME_STEP};
use crate::encoder::get_encode_table;
use crate::generators::GeneratorBank;
use crate::splitters::Splitter;

/// 执行模拟，返回：
/// - 功率历史
/// - 储能历史
/// - 平均功率
/// - 平均储能
/// - 编码表字符串
pub fn simulate(
    load_power: f64,
    gen_power: f64,
    num_generators: usize,
    num_splitters: usize,
    duration_seconds: f64,
    total_redundancy: f64,
) -> (Vec<f64>, Vec<f64>, f64, f64, String) {
    let total_steps = (duration_seconds / TIME_STEP) as usize;
    if total_steps == 0 {
        panic!("模拟时长至少需要2秒");
    }

    let mut splitters: Vec<Splitter> = (0..num_splitters).map(|_| Splitter::new()).collect();
    let mut generators = GeneratorBank::new(num_generators, gen_power, BATTERY_DURATION);
    let encode_table = get_encode_table(
        load_power,
        num_splitters,
        gen_power,
        BATTERY_DURATION,
        total_redundancy,
    );

    let mut storage = MAX_CAPACITY;
    let mut power_history = Vec::with_capacity(total_steps);
    let mut storage_history = Vec::with_capacity(total_steps);

    for _ in 0..total_steps {
        // 向第一个分流器投放电池
        splitters[0].push("battery".to_string());

        // 从后向前处理分流器网络
        for i in (0..num_splitters).rev() {
            if let Some((out_port, item)) = splitters[i].step() {
                if out_port == 0 {
                    if i + 1 < num_splitters {
                        splitters[i + 1].push(item);
                    }
                } else {
                    if encode_table.chars().nth(i) == Some('1') {
                        generators.add_battery();
                    }
                }
            }
        }

        let current_power = generators.update(TIME_STEP);
        let net_power = current_power - load_power;
        storage += net_power * TIME_STEP;
        storage = storage.clamp(0.0, MAX_CAPACITY);

        power_history.push(current_power);
        storage_history.push(storage);
    }

    let avg_power = power_history.iter().sum::<f64>() / power_history.len() as f64;
    let avg_storage = storage_history.iter().sum::<f64>() / storage_history.len() as f64;

    (
        power_history,
        storage_history,
        avg_power,
        avg_storage,
        encode_table,
    )
}
