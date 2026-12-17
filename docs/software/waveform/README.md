# Werks-MTP des SSD2681 (Sicherung)

`werk-mtp.bin`: 4096 Byte, rein lesend gesichert am 17.12.2026 vom verbauten Panel GDEM0154F61H (Board ESP32-S3-ePaper-1.54G). Nur zur Sicherung; das Format der komprimierten LUT ist nicht dokumentiert (`../display-ssd2681.md`).

- SHA-256: `1601fc8f9554e2b04696e6275abe04b34a8026bb00ddb183ffb138fdc0354969`
- Gelesen mit 0x92 RMTP (erstes Byte Dummy, danach Adresse 0 bis 4095), zweimal mit Hardware-Reset dazwischen, beide Lesungen identisch. Dazu 0xA3 PGM_STAT = `00` (normal) und 0xA4 MTP_STAT = `01 06 2d`.
- Gesendet wurden nur 0x70, 0x92, 0xA3 und 0xA4 (Freigabe Traum 17.12.2026), siehe `software/firmware/src/ident.rs`. Keine Programmier-, VCOM- oder PSR-Befehle.
- Die Leitung GPIO13 (SDA) ist Halbduplex. Gelesen wird von Hand (Bit-Banging, rund 100 kHz), REV liefert `48 01 01`, abgetastet auf HIGH, ohne Dummy-Bit.
- Wiederholen: `cargo build --release --features display-ident` in `software/firmware`, flashen; das Log enthält die Zeilen `MTP xxxx: ...` (32 Byte je Zeile).
