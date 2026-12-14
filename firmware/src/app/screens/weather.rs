//! Open-Meteo current conditions overview and readable cache details.

use core::convert::Infallible;

use embedded_graphics::prelude::Point;

use crate::{
    app::{
        state::AppState,
        typography::{Text, UiTextStyle},
        widgets::{
            footer::draw_footer,
            header::draw_header,
            rows::{draw_action_button, draw_key_value},
            status_row::{draw_status_row, status_row_bottom, StatusRow},
        },
    },
    orientation::OrientedFrameBuffer,
    weather::DailyForecast,
};

pub fn render_weather(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let weather = &state.weather;
    let current = weather.current.as_ref();
    let temperature = current.map_or_else(|| "--.- °C".into(), |value| value.temperature_label());
    let apparent = current.map_or_else(
        || "--.- °C".into(),
        |value| value.apparent_temperature_label(),
    );
    let humidity = current.map_or_else(
        || "--%".into(),
        |value| format!("{}%", value.humidity_percent),
    );
    let wind = current.map_or_else(|| "--.- 英里/小时".into(), |value| value.wind_label());
    let condition = current.map_or("天气暂不可用", |value| value.condition_label());

    draw_header(display, state.display, "天气", "Open-Meteo 天气预报")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: weather.state.label(),
            middle: &temperature,
            right: weather.home_badge(),
        },
    )?;

    let heading_height = i32::from(heading.glyph_height());
    let body_height = i32::from(body.glyph_height());
    let row_style = body.row_compact();
    let row_height = i32::from(row_style.glyph_height());
    let location_y = status_row_bottom(state.display) + heading_height + 8;
    let condition_y = location_y + heading_height + 8;
    let first_metric_y = condition_y + body_height + 8;
    let metric_step = row_height + 8;
    Text::new(&weather.location, Point::new(22, location_y), heading)
        .draw_ellipsized(display, 436)?;
    Text::new(condition, Point::new(22, condition_y), body).draw_ellipsized(display, 436)?;
    line(display, first_metric_y, "体感", &apparent, body)?;
    line(
        display,
        first_metric_y + metric_step,
        "湿度",
        &humidity,
        body,
    )?;
    line(
        display,
        first_metric_y + 2 * metric_step,
        "风速",
        &wind,
        body,
    )?;

    let last_metric_bottom = first_metric_y + 2 * metric_step;
    let forecast_heading_y = last_metric_bottom + heading_height + 8;
    let forecast_y = forecast_heading_y + heading_height + 8;
    Text::new("未来预报", Point::new(22, forecast_heading_y), heading).draw(display)?;
    if weather.forecast.is_empty() {
        Text::new(
            if weather.state == crate::weather::WeatherFetchState::Retrying {
                "暂无缓存预报，系统会自动重试。"
            } else {
                "暂无缓存预报，请选择刷新。"
            },
            Point::new(22, forecast_y),
            row_style,
        )
        .draw_ellipsized(display, 436)?;
    } else {
        let forecast_height = i32::from(row_style.glyph_height());
        let forecast_step = 2 * forecast_height + 12;
        let available = 604 - 12 - forecast_y - forecast_height - 6;
        let forecast_count = (available / forecast_step + 1).max(1) as usize;
        for (index, row) in weather
            .forecast
            .iter()
            .take(forecast_count.min(4))
            .enumerate()
        {
            draw_forecast_row(
                display,
                forecast_y + index as i32 * forecast_step,
                row,
                row_style,
            )?;
        }
    }

    draw_action(
        display,
        604,
        "刷新天气",
        state.weather_action_selected == 0,
        body,
    )?;
    draw_action(
        display,
        658,
        "天气详情",
        state.weather_action_selected == 1,
        body,
    )?;
    draw_footer(
        display,
        state.display,
        "上/下拨选择  中键执行  短按BOOT返回",
    )?;
    Ok(())
}

pub fn render_weather_details(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let detail = state.display.detail_style();
    let weather = &state.weather;
    let observed = weather
        .current
        .as_ref()
        .map_or("尚未获取", |value| value.observed_at.as_str());
    let error = if weather.error.is_some() {
        "天气请求失败，请检查网络和配置。"
    } else {
        "无"
    };

    draw_header(display, state.display, "天气详情", "缓存与配置")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: weather.state.label(),
            middle: weather.home_badge(),
            right: "详情",
        },
    )?;

    Text::new("缓存预报", Point::new(22, 160), heading).draw(display)?;
    line(display, 204, "数据源", &weather.provider, body)?;
    line(display, 244, "时区", &weather.provider_timezone, body)?;
    line(display, 284, "观测时间", observed, body)?;
    line(display, 324, "上次成功", weather.last_success_label(), body)?;

    Text::new("配置", Point::new(22, 374), heading).draw(display)?;
    Text::new(
        crate::weather::WeatherSnapshot::config_path(),
        Point::new(22, 416),
        body,
    )
    .draw(display)?;

    Text::new("最近错误", Point::new(22, 488), heading).draw(display)?;
    Text::new(error, Point::new(22, 530), detail).draw(display)?;
    Text::new("短按BOOT返回天气页。", Point::new(22, 666), body).draw(display)?;
    draw_footer(display, state.display, "短按BOOT返回")?;
    Ok(())
}

fn line(
    display: &mut OrientedFrameBuffer<'_>,
    y: i32,
    label: &str,
    value: &str,
    style: UiTextStyle,
) -> Result<(), Infallible> {
    draw_key_value(display, y, label, value, style)
}

fn draw_forecast_row(
    display: &mut OrientedFrameBuffer<'_>,
    y: i32,
    row: &DailyForecast,
    style: UiTextStyle,
) -> Result<(), Infallible> {
    let precipitation = row
        .precipitation_probability_percent
        .map_or_else(|| "--%".into(), |value| format!("{value}%"));
    Text::new(
        &format!("{}  {}", row.date, row.condition_label()),
        Point::new(22, y),
        style,
    )
    .draw_ellipsized(display, 436)?;
    Text::new(
        &format!(
            "最高 {} °C 最低 {} °C 降水 {precipitation}",
            format_tenths(row.high_tenths_c),
            format_tenths(row.low_tenths_c)
        ),
        Point::new(22, y + i32::from(style.glyph_height()) + 6),
        style,
    )
    .draw_ellipsized(display, 436)?;
    Ok(())
}

fn format_tenths(value: i16) -> String {
    let sign = if value < 0 { "-" } else { "" };
    let magnitude = i32::from(value).abs();
    format!("{sign}{}.{:01}", magnitude / 10, magnitude % 10)
}

fn draw_action(
    display: &mut OrientedFrameBuffer<'_>,
    top: i32,
    label: &str,
    selected: bool,
    style: UiTextStyle,
) -> Result<(), Infallible> {
    draw_action_button(display, top, 44, label, selected, style)
}

#[cfg(test)]
mod tests {
    use super::{render_weather, render_weather_details};
    use crate::{app::AppState, framebuffer::FrameBuffer, orientation::OrientedFrameBuffer};

    #[test]
    fn weather_overview_and_details_render_without_cache() {
        let mut frame = FrameBuffer::new_white();
        let mut display = OrientedFrameBuffer::new(&mut frame, Default::default());
        let state = AppState::default();
        render_weather(&mut display, &state).unwrap();
        render_weather_details(&mut display, &state).unwrap();
    }
}
