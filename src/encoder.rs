use crate::constants::BELT_SPEED;

/// 根据负载、冗余和分流器位数生成二进制编码表
pub fn get_encode_table(
    load_power: f64,
    num_splitters: usize,
    gen_power: f64,
    battery_duration: f64,
    total_redundancy: f64,
) -> String {
    let max_belt_power = (gen_power * battery_duration) / BELT_SPEED;
    let ratio = ((load_power + total_redundancy) / max_belt_power).clamp(0.0, 1.0);

    let mut binary = String::new();
    let mut value = ratio;
    for _ in 0..num_splitters {
        value *= 2.0;
        if value >= 1.0 {
            binary.push('1');
            value -= 1.0;
        } else {
            binary.push('0');
        }
    }
    binary
}
