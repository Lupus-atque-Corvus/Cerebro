//! Pinbelegung des Waveshare ESP32-S3-ePaper-1.54G mit der Zusatzelektronik
//! aus Hardware Rev H (CLAUDE.md, `archiv/hardware-rev-h/rev-h/README.md`).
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

/// E-Paper-Versorgung: LOW = Panel an (Waveshare `board_power_bsp.cpp`, am Board zu bestätigen).
pub const EPD_POWER: gpio_num_t = 6;

/// E-Paper BUSY: HIGH = beschäftigt (SSD1680); beim alten Panel (SSD2681) LOW.
pub const EPD_BUSY: gpio_num_t = 8;

/// E-Paper Reset, aktiv LOW.
pub const EPD_RST: gpio_num_t = 9;

/// E-Paper Daten/Befehl: LOW = Befehl.
pub const EPD_DC: gpio_num_t = 10;

/// E-Paper Chip-Select.
pub const EPD_CS: gpio_num_t = 11;

/// E-Paper SPI-Takt.
pub const EPD_SCLK: gpio_num_t = 12;

/// E-Paper SPI-Daten (SDI des Panels).
pub const EPD_SDI: gpio_num_t = 13;

/// I²C-Daten (ES8311, PCF85063, SHTC3).
pub const I2C_SDA: gpio_num_t = 47;

/// I²C-Takt.
pub const I2C_SCL: gpio_num_t = 48;

/// microSD Takt (SDMMC, 1 Bit).
pub const SD_CLK: gpio_num_t = 39;

/// microSD Daten 0.
pub const SD_D0: gpio_num_t = 40;

/// microSD Befehl.
pub const SD_CMD: gpio_num_t = 41;
