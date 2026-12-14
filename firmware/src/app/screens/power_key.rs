//! Global Power-key display-maintenance menu.

use core::convert::Infallible;

use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::{Drawable, Point, Primitive, Size},
    primitives::{PrimitiveStyle, Rectangle},
};

use crate::{
    app::{
        state::AppState,
        typography::{Text, UiTextStyle},
        widgets::{
            footer::draw_footer,
            header::draw_header,
            rows::draw_action_button,
            status_row::{draw_status_row, StatusRow},
        },
    },
    orientation::OrientedFrameBuffer,
};

pub fn render_power_key_menu(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();

    draw_header(display, state.display, "电源键", "屏幕维护")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: "PWR短按",
            middle: "切换屏保",
            right: "长按关机",
        },
    )?;

    Text::new("按键功能", Point::new(22, 174), heading).draw(display)?;
    Text::new(
        "PWR 双击打开手机 AI 与文件入口。",
        Point::new(22, 220),
        body,
    )
    .draw_ellipsized(display, 436)?;

    draw_action(
        display,
        292,
        "立即清除残影",
        state.power_key_menu.selected == 0,
        body,
    )?;
    draw_action(
        display,
        372,
        "取消",
        state.power_key_menu.selected == 1,
        body,
    )?;

    Rectangle::new(Point::new(22, 500), Size::new(436, 118))
        .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
        .draw(display)?;
    Text::new("BOOT 按键", Point::new(44, 546), heading).draw(display)?;
    Text::new(
        "短按返回 / 双击首页 / 长按主菜单",
        Point::new(44, 584),
        state.display.detail_style(),
    )
    .draw_ellipsized(display, 392)?;

    draw_footer(
        display,
        state.display,
        "上/下拨选择  中键执行  短按BOOT返回",
    )?;
    Ok(())
}

fn draw_action(
    display: &mut OrientedFrameBuffer<'_>,
    top: i32,
    label: &str,
    selected: bool,
    style: UiTextStyle,
) -> Result<(), Infallible> {
    draw_action_button(display, top, 62, label, selected, style)
}

#[cfg(test)]
mod tests {
    use super::render_power_key_menu;
    use crate::{app::AppState, framebuffer::FrameBuffer, orientation::OrientedFrameBuffer};

    #[test]
    fn power_key_menu_renders_without_optional_services() {
        let mut frame = FrameBuffer::new_white();
        let mut display = OrientedFrameBuffer::new(&mut frame, Default::default());
        render_power_key_menu(&mut display, &AppState::default()).unwrap();
    }
}
