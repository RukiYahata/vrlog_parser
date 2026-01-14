use crate::struct_def::TimeSeries;
use plotters::prelude::*;

pub fn draw_lines(
    filename: &str,
    title: &str,
    x_label: &str,
    y_label: &str,
    series: Vec<(&str, &TimeSeries, RGBColor)>,
) -> Result<(), Box<dyn std::error::Error>> {
    let root = BitMapBackend::new(filename, (1280, 720)).into_drawing_area();
    root.fill(&WHITE)?;

    let x_max = series[0].1.frames.len();

    let y_min = series// Y軸の最小値を計算：全シリーズの全データの中から最小値を探す
        .iter()
        .flat_map(|(_, s, _)| s.values.iter())// 全シリーズの数値を1つの列にまとめる
        .cloned()
        .fold(f32::INFINITY, f32::min);// 最小値を比較しながら取り出す

    let y_max = series
        .iter()
        .flat_map(|(_, s, _)| s.values.iter())
        .cloned()
        .fold(f32::NEG_INFINITY, f32::max);

    let mut chart = ChartBuilder::on(&root)
        .caption(title, ("sans-serif", 30))
        .margin(20)
        .x_label_area_size(40)
        .y_label_area_size(60)
        .build_cartesian_2d(0usize..x_max, y_min..y_max)?;

    chart
        .configure_mesh()
        .x_desc(x_label)
        .y_desc(y_label)
        .draw()?;

    for (label, series, color) in series {
        chart
            .draw_series(LineSeries::new(
                series
                    .frames
                    .iter()
                    .zip(series.values.iter())
                    .map(|(x, y)| (*x, *y)),
                &color,
            ))?
            .label(label)
            .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &color));
    }

    chart
        .configure_series_labels()
        .border_style(&BLACK)
        .background_style(&WHITE.mix(0.8))
        .draw()?;

    Ok(())
}
