//! Herunterfahren (F8): Power-Hold GPIO17 freigeben. Im Akkubetrieb ist das Board
//! danach aus. Hängt es an USB, bleibt Strom; dann geht es in den Deep-Sleep und
//! wacht erst mit PWR wieder auf (Neustart).
//!
//! Vor dem Aufruf: Aufnahme beenden und auf das Ende eines laufenden Refreshs warten,
//! damit kein Panel mitten im Bildaufbau stromlos wird.

use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::sys;
use log::warn;

use crate::board;

/// Fährt herunter; kehrt nicht zurück.
pub fn power_off(reason: &str) -> ! {
    power_off_with(reason, None)
}

/// Wie [`power_off`]; `wake_after_s` weckt zusätzlich nach dieser Zeit (Prüfung am
/// Board ohne Hand an PWR).
pub fn power_off_with(reason: &str, wake_after_s: Option<u64>) -> ! {
    warn!("Herunterfahren: {reason}");
    // SAFETY: Feste Pins; Motor aus und LED aus werden für den Deep-Sleep gehalten,
    // GPIO44 ohne Pull-up (CLAUDE.md: sonst rund 66 µA Ruhestrom).
    unsafe {
        sys::gpio_set_level(board::MOTOR, 0);
        sys::gpio_set_pull_mode(board::MOTOR, sys::gpio_pull_mode_t_GPIO_FLOATING);
        sys::gpio_hold_en(board::MOTOR);
        sys::gpio_set_level(board::STATUS_LED, 1);
        sys::gpio_hold_en(board::STATUS_LED);
        sys::gpio_hold_dis(board::POWER_HOLD);
        sys::gpio_set_level(board::POWER_HOLD, 0);
    }
    // Im Akkubetrieb endet hier die Versorgung.
    FreeRtos::delay_ms(1000);
    warn!("Herunterfahren: noch Strom (USB), Deep-Sleep bis PWR");
    FreeRtos::delay_ms(100);
    // SAFETY: Weckquelle PWR (GPIO18, RTC-fähig, gedrückt = LOW) mit internem Pull-up.
    unsafe {
        sys::gpio_deep_sleep_hold_en();
        sys::rtc_gpio_pullup_en(board::PWR);
        sys::rtc_gpio_pulldown_dis(board::PWR);
        sys::esp_sleep_enable_ext0_wakeup(board::PWR, 0);
        if let Some(s) = wake_after_s {
            sys::esp_sleep_enable_timer_wakeup(s * 1_000_000);
        }
        sys::esp_deep_sleep_start();
    }
}
