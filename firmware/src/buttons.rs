//! Polling button adapters for the active-low onboard keys and GPIO0 BOOT actions.

use core::fmt::Debug;

use anyhow::{anyhow, Result};
use embedded_hal::{delay::DelayNs, digital::InputPin};

const DEBOUNCE_MS: u32 = 25;
/// Hold duration required for GPIO0 BOOT to run its contextual action.
pub const BOOT_LONG_PRESS_MS: u32 = 900;
/// Time allowed after a released BOOT press to recognize a second press.
pub const BOOT_DOUBLE_PRESS_WINDOW_MS: u32 = 350;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ButtonEvent {
    Up,
    Select,
    Down,
}

/// Small polling adapter. The first milestone deliberately avoids interrupt
/// callbacks and global mutable state; the product UI can add an event queue
/// behind this interface later.
pub struct Buttons<UP, SELECT, DOWN> {
    up: UP,
    select: SELECT,
    down: DOWN,
}

impl<UP, SELECT, DOWN> Buttons<UP, SELECT, DOWN>
where
    UP: InputPin,
    UP::Error: Debug,
    SELECT: InputPin,
    SELECT::Error: Debug,
    DOWN: InputPin,
    DOWN::Error: Debug,
{
    #[must_use]
    pub fn new(up: UP, select: SELECT, down: DOWN) -> Self {
        Self { up, select, down }
    }

    /// Return one debounced press. Keys are active low on the Waveshare board.
    pub fn poll<D: DelayNs>(&mut self, delay: &mut D) -> Result<Option<ButtonEvent>> {
        if self.is_pressed(ButtonEvent::Up)? {
            return self.confirm(delay, ButtonEvent::Up);
        }
        if self.is_pressed(ButtonEvent::Select)? {
            return self.confirm(delay, ButtonEvent::Select);
        }
        if self.is_pressed(ButtonEvent::Down)? {
            return self.confirm(delay, ButtonEvent::Down);
        }
        Ok(None)
    }

    fn confirm<D: DelayNs>(
        &mut self,
        delay: &mut D,
        event: ButtonEvent,
    ) -> Result<Option<ButtonEvent>> {
        delay.delay_ms(DEBOUNCE_MS);
        if !self.is_pressed(event)? {
            return Ok(None);
        }

        // Do not generate repeated UI events while the panel is refreshing.
        while self.is_pressed(event)? {
            delay.delay_ms(10);
        }
        Ok(Some(event))
    }

    fn is_pressed(&mut self, event: ButtonEvent) -> Result<bool> {
        match event {
            ButtonEvent::Up => self
                .up
                .is_low()
                .map_err(|error| anyhow!("GPIO4 UP read failed: {error:?}")),
            ButtonEvent::Select => self
                .select
                .is_low()
                .map_err(|error| anyhow!("GPIO5 SELECT read failed: {error:?}")),
            ButtonEvent::Down => self
                .down
                .is_low()
                .map_err(|error| anyhow!("GPIO6 DOWN read failed: {error:?}")),
        }
    }
}

/// Dedicated active-low GPIO0 BOOT-button adapter.
///
/// A short press returns one level, a double press returns Home and a long
/// press runs the route-specific action.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BootButtonEvent {
    ShortPress,
    DoublePress,
    LongPress,
}

pub struct BootButton<BACK> {
    back: BACK,
}

impl<BACK> BootButton<BACK>
where
    BACK: InputPin,
    BACK::Error: Debug,
{
    #[must_use]
    pub fn new(back: BACK) -> Self {
        Self { back }
    }

    /// Return one BOOT action: short press, double press, or long press.
    pub fn poll<D: DelayNs>(&mut self, delay: &mut D) -> Result<Option<BootButtonEvent>> {
        if !self.is_pressed()? {
            return Ok(None);
        }
        delay.delay_ms(DEBOUNCE_MS);
        if !self.is_pressed()? {
            return Ok(None);
        }

        if self.wait_for_release_or_long_press(delay, DEBOUNCE_MS)? {
            return Ok(Some(BootButtonEvent::LongPress));
        }

        let mut elapsed_ms = 0;
        while elapsed_ms < BOOT_DOUBLE_PRESS_WINDOW_MS {
            delay.delay_ms(10);
            elapsed_ms = elapsed_ms.saturating_add(10);
            if !self.is_pressed()? {
                continue;
            }
            delay.delay_ms(DEBOUNCE_MS);
            if !self.is_pressed()? {
                return Ok(Some(BootButtonEvent::ShortPress));
            }
            return Ok(Some(
                if self.wait_for_release_or_long_press(delay, DEBOUNCE_MS)? {
                    BootButtonEvent::LongPress
                } else {
                    BootButtonEvent::DoublePress
                },
            ));
        }
        Ok(Some(BootButtonEvent::ShortPress))
    }

    /// Return true when the held press crosses the long-press threshold.
    fn wait_for_release_or_long_press<D: DelayNs>(
        &mut self,
        delay: &mut D,
        mut held_ms: u32,
    ) -> Result<bool> {
        while self.is_pressed()? {
            if held_ms >= BOOT_LONG_PRESS_MS {
                while self.is_pressed()? {
                    delay.delay_ms(10);
                }
                return Ok(true);
            }
            delay.delay_ms(10);
            held_ms = held_ms.saturating_add(10);
        }
        Ok(false)
    }

    fn is_pressed(&mut self) -> Result<bool> {
        self.back
            .is_low()
            .map_err(|error| anyhow!("GPIO0 BOOT read failed: {error:?}"))
    }
}
