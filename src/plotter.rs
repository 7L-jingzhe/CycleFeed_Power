use plotly::common::{Line, Mode};
use plotly::layout::{Axis, Layout};
use plotly::{Plot, Scatter};
use std::fs::File;
use std::io::Write;
use std::process::Command;

use crate::constants::MAX_CAPACITY;

/// 生成并打开包含两个图表的 HTML 文件
pub fn plot_results(
    time_axis: &[f64],
    power_hist: &[f64],
    storage_hist: &[f64],
    load_power: f64,
    avg_power: f64,
    avg_storage: f64,
    encode_table: &str,
) {
    // ---------- 第一个图表：发电功率 ----------
    let power_trace = Scatter::new(time_axis.to_vec(), power_hist.to_vec())
        .mode(Mode::Lines)
        .name("发电功率")
        .line(Line::new().color("green").width(2.0));

    let load_trace = Scatter::new(
        vec![*time_axis.first().unwrap(), *time_axis.last().unwrap()],
        vec![load_power, load_power],
    )
    .mode(Mode::Lines)
    .name(format!("用电功率 {}", load_power))
    .line(
        Line::new()
            .color("red")
            .dash(plotly::common::DashType::Dash),
    );

    let avg_power_trace = Scatter::new(
        vec![*time_axis.first().unwrap(), *time_axis.last().unwrap()],
        vec![avg_power, avg_power],
    )
    .mode(Mode::Lines)
    .name(format!("平均发电功率 {:.1}", avg_power))
    .line(
        Line::new()
            .color("orange")
            .dash(plotly::common::DashType::Dot),
    );

    let mut plot1 = Plot::new();
    let layout1 = Layout::new()
        .title("发电功率变化曲线")
        .x_axis(Axis::new().title("时间 (秒)"))
        .y_axis(Axis::new().title("功率 (单位/秒)"));
    plot1.set_layout(layout1);
    plot1.add_trace(power_trace);
    plot1.add_trace(load_trace);
    plot1.add_trace(avg_power_trace);
    let html1 = plot1.to_inline_html(Some("chart1"));

    // ---------- 第二个图表：储存电量 ----------
    let storage_trace = Scatter::new(time_axis.to_vec(), storage_hist.to_vec())
        .mode(Mode::Lines)
        .name("储存电量")
        .line(Line::new().color("blue").width(2.0));

    let capacity_trace = Scatter::new(
        vec![*time_axis.first().unwrap(), *time_axis.last().unwrap()],
        vec![MAX_CAPACITY, MAX_CAPACITY],
    )
    .mode(Mode::Lines)
    .name(format!("容量上限 {}", MAX_CAPACITY))
    .line(
        Line::new()
            .color("gray")
            .dash(plotly::common::DashType::Dash),
    );

    let avg_storage_trace = Scatter::new(
        vec![*time_axis.first().unwrap(), *time_axis.last().unwrap()],
        vec![avg_storage, avg_storage],
    )
    .mode(Mode::Lines)
    .name(format!("平均储存电量 {:.1}", avg_storage))
    .line(
        Line::new()
            .color("purple")
            .dash(plotly::common::DashType::Dot),
    );

    let mut plot2 = Plot::new();
    let layout2 = Layout::new()
        .title("储能变化曲线")
        .x_axis(Axis::new().title("时间 (秒)"))
        .y_axis(Axis::new().title("储存电量 (单位)"));
    plot2.set_layout(layout2);
    plot2.add_trace(storage_trace);
    plot2.add_trace(capacity_trace);
    plot2.add_trace(avg_storage_trace);
    let html2 = plot2.to_inline_html(Some("chart2"));

    // ---------- 构建合并的 HTML 页面 ----------
    let combined_html = format!(
        r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>发电量-容量模拟结果</title>
    <script src="https://cdn.plot.ly/plotly-2.24.1.min.js"></script>
    <style>
        body {{
            font-family: Arial, sans-serif;
            margin: 20px;
            background-color: #f5f5f5;
        }}
        h1 {{
            text-align: center;
            color: #333;
        }}
        .subtitle {{
            text-align: center;
            color: #666;
            margin-bottom: 30px;
        }}
        .chart-container {{
            display: flex;
            flex-direction: column;
            align-items: center;
            gap: 20px;
        }}
        .chart-box {{
            width: 90%;
            max-width: 1200px;
            background: white;
            border-radius: 8px;
            box-shadow: 0 2px 10px rgba(0,0,0,0.1);
            padding: 15px;
        }}
        @media (max-width: 800px) {{
            .chart-box {{
                width: 100%;
            }}
        }}
    </style>
</head>
<body>
    <h1> 发电量与储能模拟 </h1>
    <div class="subtitle">编码表: {}... ({}位)</div>
    <div class="chart-container">
        <div class="chart-box">
            <div id="chart1" style="width:100%; height:500px;"></div>
        </div>
        <div class="chart-box">
            <div id="chart2" style="width:100%; height:500px;"></div>
        </div>
    </div>
    {}
    {}
</body>
</html>"#,
        &encode_table[..20.min(encode_table.len())],
        encode_table.len(),
        html1,
        html2
    );

    let path = "sim_result.html";
    let mut file = File::create(path).expect("无法创建 HTML 文件");
    file.write_all(combined_html.as_bytes())
        .expect("写入 HTML 失败");

    // 自动在浏览器中打开
    #[cfg(target_os = "windows")]
    Command::new("cmd")
        .args(["/C", "start", path])
        .spawn()
        .unwrap();
    #[cfg(target_os = "macos")]
    Command::new("open").arg(path).spawn().unwrap();
    #[cfg(target_os = "linux")]
    Command::new("xdg-open").arg(path).spawn().unwrap();

    println!("\n 图表已生成并打开: {}", path);
}
