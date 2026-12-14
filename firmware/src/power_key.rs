//! TG28 / AXP2101-compatible PMIC power-key event interpretation.
//!
//! The Waveshare board schematic routes the physical power button through the
//! TG28 PMIC rather than through one of the three application-button GPIOs. The
//! register-level I2C access remains in [`crate::power`]; this module keeps the
//! short/double/long-press product policy host-testable and
//! separate from PMIC transport.

use std::time::{Duration, Instant};

/// Polling cadence for PMIC power-key status bits.
pub const POWER_KEY_POLL_MS: u64 = 25;

/// PMIC IRQ status bit used for a POWERON long press.
///
/// X-Powers names the compatible source `PKEY_LONG_IRQ` at global bit 10,
/// which maps to bit 2 of the TG28-compatible IRQ enable/status registers.
pub const POWER_KEY_LONG_PRESS_MASK: u8 = 1 << 2;

/// PMIC IRQ status bit used for a POWERON short press.
///
/// X-Powers names the compatible source `PKEY_SHORT_IRQ` at global bit 11,
/// which maps to bit 3 of the TG28-compatible IRQ enable/status registers.
pub const POWER_KEY_SHORT_PRESS_MASK: u8 = 1 << 3;

pub const POWER_KEY_EVENT_MASK: u8 = POWER_KEY_LONG_PRESS_MASK | POWER_KEY_SHORT_PRESS_MASK;

/// Minimum quiet interval after sleep-image entry before a new PMIC Power
/// event can wake the device. This suppresses queued PEK events emitted by the
/// same physical hold that initiated the sleep transition.
pub const POWER_KEY_WAKE_GUARD_QUIET_MS: u64 = 900;
/// Delay a single short press long enough to distinguish it from a double tap.
pub const POWER_KEY_DOUBLE_PRESS_WINDOW_MS: u64 = 600;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PowerKeyAction {
    ToggleScreensaver,
    OpenAiAssistantPortal,
    PowerOff,
}

/// Turns PMIC press events into product actions without blocking the main loop.
#[derive(Debug, Default)]
pub struct PowerKeyGestureRecognizer {
    pending_short_press: Option<Instant>,
}

impl PowerKeyGestureRecognizer {
    /// Return a deferred single-press action after the double-tap window.
    pub fn poll(&mut self) -> Option<PowerKeyAction> {
        let pressed_at = self.pending_short_press?;
        if pressed_at.elapsed() < Duration::from_millis(POWER_KEY_DOUBLE_PRESS_WINDOW_MS) {
            return None;
        }
        self.pending_short_press = None;
        Some(PowerKeyAction::ToggleScreensaver)
    }

    /// Handle one decoded PMIC event. A long press cancels any pending tap.
    pub fn on_event(&mut self, event: PowerKeyEvent) -> Option<PowerKeyAction> {
        match event {
            PowerKeyEvent::LongPress => {
                self.pending_short_press = None;
                Some(PowerKeyAction::PowerOff)
            }
            PowerKeyEvent::ShortPress => match self.pending_short_press.take() {
                Some(pressed_at)
                    if pressed_at.elapsed()
                        < Duration::from_millis(POWER_KEY_DOUBLE_PRESS_WINDOW_MS) =>
                {
                    Some(PowerKeyAction::OpenAiAssistantPortal)
                }
                Some(_) => {
                    self.pending_short_press = Some(Instant::now());
                    Some(PowerKeyAction::ToggleScreensaver)
                }
                None => {
                    self.pending_short_press = Some(Instant::now());
                    None
                }
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SleepWakeGuardDecision {
    SuppressStalePress,
    AllowWake,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SleepWakeGuard {
    waiting_for_quiet_window: bool,
    armed: bool,
    suppressed_events: u32,
}

impl SleepWakeGuard {
    pub fn begin_sleep_entry(&mut self) {
        self.waiting_for_quiet_window = true;
        self.armed = false;
    }

    pub fn reset_after_wake(&mut self) {
        self.waiting_for_quiet_window = false;
        self.armed = false;
    }

    #[must_use]
    pub fn arm_after_quiet_window(&mut self, elapsed_ms: u64) -> bool {
        if self.waiting_for_quiet_window
            && !self.armed
            && elapsed_ms >= POWER_KEY_WAKE_GUARD_QUIET_MS
        {
            self.waiting_for_quiet_window = false;
            self.armed = true;
            true
        } else {
            false
        }
    }

    #[must_use]
    pub fn on_power_press(&mut self, elapsed_ms: u64) -> SleepWakeGuardDecision {
        let _ = self.arm_after_quiet_window(elapsed_ms);
        if self.armed {
            SleepWakeGuardDecision::AllowWake
        } else {
            self.suppressed_events = self.suppressed_events.saturating_add(1);
            SleepWakeGuardDecision::SuppressStalePress
        }
    }

    #[must_use]
    pub const fn suppressed_events(&self) -> u32 {
        self.suppressed_events
    }
}

/// Product-facing physical Power-key events.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PowerKeyEvent {
    /// One PMIC short-press edge, deferred until the double-press window closes.
    ShortPress,
    /// Request PMIC soft power-off.
    LongPress,
}

impl PowerKeyEvent {
    #[must_use]
    pub const fn marker(self) -> &'static str {
        match self {
            Self::ShortPress => "short-press",
            Self::LongPress => "long-press",
        }
    }
}

/// Interpret one PMIC key-status byte. Long press wins when both sticky bits
/// are present so one held Power action cannot be mistaken for a tap.
#[must_use]
pub const fn power_key_event_from_irq_status(status2: u8) -> Option<PowerKeyEvent> {
    if status2 & POWER_KEY_LONG_PRESS_MASK != 0 {
        Some(PowerKeyEvent::LongPress)
    } else if status2 & POWER_KEY_SHORT_PRESS_MASK != 0 {
        Some(PowerKeyEvent::ShortPress)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{
        power_key_event_from_irq_status, PowerKeyEvent, SleepWakeGuard, SleepWakeGuardDecision,
        POWER_KEY_EVENT_MASK, POWER_KEY_LONG_PRESS_MASK, POWER_KEY_SHORT_PRESS_MASK,
        POWER_KEY_WAKE_GUARD_QUIET_MS,
    };

    #[test]
    fn decodes_short_and_long_axp2101_power_key_bits_with_long_priority() {
        assert_eq!(POWER_KEY_LONG_PRESS_MASK, 0x04);
        assert_eq!(POWER_KEY_SHORT_PRESS_MASK, 0x08);
        assert_eq!(POWER_KEY_EVENT_MASK, 0x0C);
        assert_eq!(
            power_key_event_from_irq_status(0x08),
            Some(PowerKeyEvent::ShortPress)
        );
        assert_eq!(
            power_key_event_from_irq_status(0x04),
            Some(PowerKeyEvent::LongPress)
        );
        assert_eq!(
            power_key_event_from_irq_status(0x0C),
            Some(PowerKeyEvent::LongPress)
        );
    }

    #[test]
    fn ignores_unrelated_axp2101_irq2_bits() {
        assert_eq!(power_key_event_from_irq_status(0x00), None);
        assert_eq!(power_key_event_from_irq_status(0x10), None);
        assert_eq!(power_key_event_from_irq_status(0x80), None);
    }

    #[test]
    fn wake_guard_suppresses_entry_press_until_quiet_window() {
        let mut guard = SleepWakeGuard::default();
        guard.begin_sleep_entry();
        assert_eq!(POWER_KEY_WAKE_GUARD_QUIET_MS, 900);
        assert_eq!(
            guard.on_power_press(120),
            SleepWakeGuardDecision::SuppressStalePress
        );
        assert_eq!(guard.suppressed_events(), 1);
        assert!(!guard.arm_after_quiet_window(899));
        assert!(guard.arm_after_quiet_window(900));
        assert_eq!(guard.on_power_press(901), SleepWakeGuardDecision::AllowWake);
    }

    #[test]
    fn wake_guard_allows_first_press_after_elapsed_quiet_window() {
        let mut guard = SleepWakeGuard::default();
        guard.begin_sleep_entry();
        assert_eq!(
            guard.on_power_press(1_200),
            SleepWakeGuardDecision::AllowWake
        );
        guard.reset_after_wake();
        guard.begin_sleep_entry();
        assert_eq!(
            guard.on_power_press(0),
            SleepWakeGuardDecision::SuppressStalePress
        );
    }
}
