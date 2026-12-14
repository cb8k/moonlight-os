//! TG28 / AXP2101-compatible PMIC support for panel power and battery status.
//!
//! The verified panel contract remains narrow: enable `ALDO3` before panel
//! initialization and disable it after deep sleep. The v0.4.0 sample-app slice
//! adds read-only battery / VBUS monitoring through reviewed register helpers.

use core::fmt::Debug;

use anyhow::{anyhow, bail, Result};
use embedded_hal::i2c::I2c;

use crate::power_key::{power_key_event_from_irq_status, PowerKeyEvent, POWER_KEY_EVENT_MASK};

const PMIC_ADDRESS: u8 = 0x34;
const STATUS1: u8 = 0x00;
const STATUS2: u8 = 0x01;
const ADC_CHANNEL_CTRL: u8 = 0x30;
const ADC_BAT_VOLTAGE_HIGH: u8 = 0x34;
const ADC_BAT_VOLTAGE_LOW: u8 = 0x35;
const BAT_DET_CTRL: u8 = 0x68;
const LDO_ONOFF_CTRL0: u8 = 0x90;
const LDO_VOL2_CTRL: u8 = 0x94;
const BAT_PERCENT_DATA: u8 = 0xA4;
const INTEN2: u8 = 0x41;
const INTSTS2: u8 = 0x49;
const PMU_COMMON_CONFIG: u8 = 0x10;
const PMU_RESET_BIT: u8 = 1 << 1;
const PMU_SOFT_POWEROFF_BIT: u8 = 1 << 0;
const ALDO3_ENABLE_BIT: u8 = 1 << 2;
const ALDO3_MIN_MV: u16 = 500;
const ALDO3_MAX_MV: u16 = 3500;
const ALDO3_STEP_MV: u16 = 100;
const EPAPER_RAIL_MV: u16 = 3300;

/// Read-only TG28 / AXP2101-compatible status consumed by the UI shell.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PowerSnapshot {
    /// Fuel-gauge percentage when a battery is detected.
    pub battery_percent: Option<u8>,
    /// Battery voltage in millivolts when a battery is detected.
    pub battery_voltage_mv: Option<u16>,
    /// USB VBUS is present and reported good by the PMIC.
    pub vbus_present: bool,
    /// PMIC charge state reports active charging.
    pub charging: bool,
}

/// Power contract consumed by the panel driver.
pub trait PanelPower {
    /// Configure and enable the panel rail.
    fn enable_panel_rail(&mut self) -> Result<()>;
    /// Disable the panel rail after e-paper deep sleep.
    fn disable_panel_rail(&mut self) -> Result<()>;
}

/// Narrow driver for the TG28 / AXP2101-compatible register interface.
pub struct Axp2101<I2C> {
    i2c: I2C,
}

impl<I2C> Axp2101<I2C> {
    #[must_use]
    pub fn new(i2c: I2C) -> Self {
        Self { i2c }
    }
}

impl<I2C> Axp2101<I2C>
where
    I2C: I2c,
    I2C::Error: Debug,
{
    fn read_register(&mut self, register: u8) -> Result<u8> {
        let mut value = [0_u8; 1];
        self.i2c
            .write_read(PMIC_ADDRESS, &[register], &mut value)
            .map_err(|error| anyhow!("PMIC read 0x{register:02X} failed: {error:?}"))?;
        Ok(value[0])
    }

    fn write_register(&mut self, register: u8, value: u8) -> Result<()> {
        self.i2c
            .write(PMIC_ADDRESS, &[register, value])
            .map_err(|error| anyhow!("PMIC write 0x{register:02X} failed: {error:?}"))
    }

    fn update_bits(&mut self, register: u8, mask: u8, enabled: bool) -> Result<()> {
        let value = self.read_register(register)?;
        let next = if enabled { value | mask } else { value & !mask };
        self.write_register(register, next)
    }

    fn verify_present(&mut self) -> Result<()> {
        // TG28's published register map does not define an IC_TYPE register.
        // Validate its documented status register encodings instead of reading
        // an AXP2101-only chip-ID address that is reserved on the target board.
        let status1 = self.read_register(STATUS1)?;
        let status2 = self.read_register(STATUS2)?;
        let current_direction = (status2 >> 5) & 0x03;
        let charge_state = status2 & 0x07;
        if status1 & 0xC0 != 0
            || status2 & 0x80 != 0
            || current_direction == 0x03
            || charge_state >= 0x06
        {
            bail!(
                "unexpected TG28-compatible PMIC status encoding: status1=0x{status1:02X} status2=0x{status2:02X}"
            );
        }
        Ok(())
    }

    fn set_aldo3_voltage_mv(&mut self, millivolts: u16) -> Result<()> {
        let current = self.read_register(LDO_VOL2_CTRL)?;
        let encoded = encode_aldo3_voltage_mv(millivolts)?;
        self.write_register(LDO_VOL2_CTRL, (current & 0xE0) | encoded)
    }

    /// Enable only the PMIC measurement channels needed by the sample-app
    /// status slice. Charging policy remains untouched.
    pub fn initialize_sample_monitoring(&mut self) -> Result<()> {
        self.verify_present()?;
        self.update_bits(BAT_DET_CTRL, 1 << 0, true)?;
        self.update_bits(ADC_CHANNEL_CTRL, 1 << 0, true)
    }

    /// Enable PMIC short- and long-press Power-key reporting and clear any
    /// stale key status before the event loop starts.
    pub fn initialize_power_key_events(&mut self) -> Result<()> {
        self.verify_present()?;
        self.update_bits(INTEN2, POWER_KEY_EVENT_MASK, true)?;
        self.write_register(INTSTS2, POWER_KEY_EVENT_MASK)
    }

    /// Read and clear one latched PMIC Power-key event. Long press takes
    /// priority when both sticky bits are present.
    ///
    /// The status register is write-one-to-clear. Unrelated PMIC IRQ status bits
    /// are deliberately preserved for later isolated milestones.
    pub fn take_power_key_event(&mut self) -> Result<Option<PowerKeyEvent>> {
        self.verify_present()?;
        let status2 = self.read_register(INTSTS2)?;
        let event = power_key_event_from_irq_status(status2);
        let latched_key_bits = status2 & POWER_KEY_EVENT_MASK;
        if latched_key_bits != 0 {
            self.write_register(INTSTS2, latched_key_bits)?;
        }
        Ok(event)
    }

    /// Request an orderly PMIC soft power-off using TG28/AXP2101 register 0x10.
    /// Clear the adjacent one-shot reset bit so a stale read cannot trigger a
    /// restart while issuing the power-off command.
    pub fn request_soft_power_off(&mut self) -> Result<()> {
        self.verify_present()?;
        let current = self.read_register(PMU_COMMON_CONFIG)?;
        let command = (current & !PMU_RESET_BIT) | PMU_SOFT_POWEROFF_BIT;
        self.write_register(PMU_COMMON_CONFIG, command)
    }

    /// Read battery and VBUS state using the documented compatible register meanings as
    /// the uploaded sample application.
    pub fn read_power_snapshot(&mut self) -> Result<PowerSnapshot> {
        self.verify_present()?;
        let status1 = self.read_register(STATUS1)?;
        let status2 = self.read_register(STATUS2)?;
        let battery_connected = status1 & (1 << 3) != 0;

        let battery_percent = if battery_connected {
            Some(self.read_register(BAT_PERCENT_DATA)?.min(100))
        } else {
            None
        };
        let battery_voltage_mv = if battery_connected {
            let high = self.read_register(ADC_BAT_VOLTAGE_HIGH)?;
            let low = self.read_register(ADC_BAT_VOLTAGE_LOW)?;
            Some(decode_battery_voltage_mv(high, low))
        } else {
            None
        };

        Ok(PowerSnapshot {
            battery_percent,
            battery_voltage_mv,
            vbus_present: status1 & (1 << 5) != 0 && status2 & (1 << 3) == 0,
            charging: status2 >> 5 == 0x01,
        })
    }
}

impl<I2C> PanelPower for Axp2101<I2C>
where
    I2C: I2c,
    I2C::Error: Debug,
{
    fn enable_panel_rail(&mut self) -> Result<()> {
        self.verify_present()?;
        self.set_aldo3_voltage_mv(EPAPER_RAIL_MV)?;
        self.update_bits(LDO_ONOFF_CTRL0, ALDO3_ENABLE_BIT, true)
    }

    fn disable_panel_rail(&mut self) -> Result<()> {
        self.update_bits(LDO_ONOFF_CTRL0, ALDO3_ENABLE_BIT, false)
    }
}

fn decode_battery_voltage_mv(high: u8, low: u8) -> u16 {
    (u16::from(high & 0x1F) << 8) | u16::from(low)
}

fn encode_aldo3_voltage_mv(millivolts: u16) -> Result<u8> {
    if !(ALDO3_MIN_MV..=ALDO3_MAX_MV).contains(&millivolts) {
        bail!("ALDO3 voltage {millivolts} mV is outside the supported range");
    }
    if millivolts % ALDO3_STEP_MV != 0 {
        bail!("ALDO3 voltage {millivolts} mV must use {ALDO3_STEP_MV} mV steps");
    }

    Ok(((millivolts - ALDO3_MIN_MV) / ALDO3_STEP_MV) as u8)
}

#[cfg(test)]
mod tests {
    use super::{decode_battery_voltage_mv, encode_aldo3_voltage_mv};

    #[test]
    fn decodes_reference_battery_voltage_registers() {
        assert_eq!(decode_battery_voltage_mv(0x0F, 0x8C), 3_980);
    }

    #[test]
    fn encodes_epaper_rail_voltage() {
        assert_eq!(encode_aldo3_voltage_mv(3_300).unwrap(), 0x1C);
    }

    #[test]
    fn rejects_out_of_range_voltage() {
        assert!(encode_aldo3_voltage_mv(400).is_err());
        assert!(encode_aldo3_voltage_mv(3_600).is_err());
    }

    #[test]
    fn rejects_non_step_voltage() {
        assert!(encode_aldo3_voltage_mv(3_350).is_err());
    }
}
