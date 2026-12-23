//! Herunterfahren (F8): Power-Hold GPIO17 freigeben. Im Akkubetrieb ist das Board
//! danach aus. Hängt es an USB, bleibt Strom; dann geht es in den Deep-Sleep und
//! wacht erst mit PWR wieder auf (Neustart). Steht der Schieber noch auf EIN (leerer Akku),
//! bleibt auch im Akkubetrieb Strom; dann wecken RUNTER oder das Dock.
//!
//! Vor dem Aufruf: Motor anhalten, Aufnahme beenden und auf das Ende eines laufenden Refreshs warten,
//! damit kein Panel mitten im Bildaufbau stromlos wird.

use cerebro_core::power::{WakeButton, wake_button};
use cerebro_core::ui::data::PowerSwitch;
use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::sys;
use log::warn;

use crate::board;

/// Fährt herunter; kehrt nicht zurück.
pub fn power_off(reason: &str, mode: PowerSwitch) -> ! {
    power_off_with(reason, mode, None)
}

/// Wie [`power_off`]; `wake_after_s` weckt zusätzlich nach dieser Zeit (Prüfung am
/// Board ohne Hand an PWR).
pub fn power_off_with(reason: &str, mode: PowerSwitch, wake_after_s: Option<u64>) -> ! {
    warn!("Herunterfahren: {reason}");
    // Netz- und Abhak-Thread schreiben noch fertig; danach bleibt die Karte gesperrt.
    let _writing = crate::sd::write_lock();
    // SAFETY: Feste Pins; die LED bleibt im Deep-Sleep aus (HIGH gehalten). GPIO43 (VBUS)
    // ist Eingang und bleibt es.
    unsafe {
        sys::gpio_set_level(board::STATUS_LED, 1);
        sys::gpio_hold_en(board::STATUS_LED);
        sys::gpio_hold_dis(board::POWER_HOLD);
        sys::gpio_set_level(board::POWER_HOLD, 0);
    }
    // Im Akkubetrieb endet hier die Versorgung, außer der Schieber steht auf EIN.
    FreeRtos::delay_ms(1000);
    // SAFETY: Liest nur den Pegel eines festen Eingangs.
    let is_pressed = || unsafe { sys::gpio_get_level(board::PWR) } == 0;
    // Der Taster, der ausgeschaltet hat, weckte sonst sofort wieder. Höchstens 30 s.
    let mut waited_ms = 0;
    while mode == PowerSwitch::Button && is_pressed() && waited_ms < 30_000 {
        FreeRtos::delay_ms(50);
        waited_ms += 50;
    }
    let pressed = is_pressed();
    let button = wake_button(mode, pressed);
    let pin = match button {
        WakeButton::Power => board::PWR,
        WakeButton::Down => board::DOWN,
    };
    warn!("Herunterfahren: noch Strom, Deep-Sleep bis {button:?} (GPIO{pin})");
    FreeRtos::delay_ms(100);
    // SAFETY: Weckquelle GPIO18 oder GPIO2 (beide RTC-fähig, gedrückt = LOW) mit internem Pull-up.
    unsafe {
        sys::gpio_deep_sleep_hold_en();
        sys::rtc_gpio_pullup_en(pin);
        sys::rtc_gpio_pulldown_dis(pin);
        sys::esp_sleep_enable_ext0_wakeup(pin, 0);
        if let Some(s) = wake_after_s {
            sys::esp_sleep_enable_timer_wakeup(s * 1_000_000);
        }
        sys::esp_deep_sleep_start();
    }
}
