/// 发电机集群：管理一组发电机的剩余供电时间
pub struct GeneratorBank {
    gen_power: f64,
    battery_duration: f64,
    remaining_time: Vec<f64>,
    next_index: usize,
}

impl GeneratorBank {
    pub fn new(num_gen: usize, gen_power: f64, battery_duration: f64) -> Self {
        GeneratorBank {
            gen_power,
            battery_duration,
            remaining_time: vec![battery_duration; num_gen],
            next_index: 0,
        }
    }

    /// 添加一节新电池（增加指定时长的供电能力）
    pub fn add_battery(&mut self) {
        let idx = self.next_index;
        self.remaining_time[idx] += self.battery_duration;
        self.next_index = (self.next_index + 1) % self.remaining_time.len();
    }

    /// 更新所有发电机的剩余时间，返回当前总功率
    pub fn update(&mut self, dt: f64) -> f64 {
        let mut power = 0.0;
        for t in &mut self.remaining_time {
            if *t > 0.0 {
                *t = (*t - dt).max(0.0);
                power += self.gen_power;
            }
        }
        power
    }
}
