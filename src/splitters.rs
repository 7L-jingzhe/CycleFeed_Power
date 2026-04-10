use std::collections::VecDeque;

/// 分流器：将输入的电池轮流分配到两个输出端口
pub struct Splitter {
    queue: VecDeque<String>,
    state: usize,
}

impl Splitter {
    pub fn new() -> Self {
        Splitter {
            queue: VecDeque::new(),
            state: 0,
        }
    }

    /// 向分流器的输入队列添加一个物品
    pub fn push(&mut self, item: String) {
        self.queue.push_back(item);
    }

    /// 处理一步：如果有物品，弹出并返回 (输出端口, 物品)
    pub fn step(&mut self) -> Option<(usize, String)> {
        if self.queue.is_empty() {
            return None;
        }
        let item = self.queue.pop_front().unwrap();
        let out_port = self.state;
        self.state = 1 - self.state;
        Some((out_port, item))
    }
}
