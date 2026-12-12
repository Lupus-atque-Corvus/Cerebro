//! Pinbelegung des Waveshare ESP32-S3-ePaper-1.54G mit der Zusatzelektronik
//! aus Hardware Rev H (CLAUDE.md, `hardware/rev-h/README.md`).
//!
//! Nur die Pins, die F0 benutzt; die übrigen kommen mit ihren Meilensteinen.
//! `main.rs` prüft beim Start, dass jeder Treiber am hier genannten Pin hängt.

use esp_idf_svc::sys::gpio_num_t;

/// BOOT-Taster. Nach dem Start ein normaler Eingang, Ersatz-REC (Spezifikation 4).
pub const BOOT: gpio_num_t = 0;

/// Taste HOCH an J1 Pin 1, interner Pull-up, aktiv LOW.
pub const UP: gpio_num_t = 1;

/// Taste RUNTER an J1 Pin 3, interner Pull-up, aktiv LOW.
pub const DOWN: gpio_num_t = 2;

/// Taste REC an J1 Pin 5, interner Pull-up, aktiv LOW.
/// Strapping-Pin, teilt die Leitung mit der grünen Onboard-LED.
pub const REC: gpio_num_t = 3;

/// Akkuspannung über Teiler 200 kΩ / 200 kΩ (ADC1, Kanal 3).
pub const BATTERY: gpio_num_t = 4;

/// Power-Hold: HIGH hält den Akku-Schalter Q4 über T2 eingeschaltet.
pub const POWER_HOLD: gpio_num_t = 17;

/// PWR-Taster, in Rev H vom Ein/Aus-Schieber gehalten.
pub const PWR: gpio_num_t = 18;

/// Status-LED an J1 Pin 11, aktiv LOW. Zugleich UART0 TXD.
pub const STATUS_LED: gpio_num_t = 43;

/// Gate des Motor-MOSFET AO3400A an J1 Pin 12. Zugleich UART0 RXD.
pub const MOTOR: gpio_num_t = 44;
