#!/bin/sh
# Erzeugt die drei Flash-Dateien für ein Release (Web-Flasher): bootloader.bin, partitions.bin, app.bin.
# Aufruf aus software/firmware nach `cargo build --release`: ./release-dateien.sh <Zielordner>
set -e
out="${1:?Zielordner fehlt}"
rel=C:/cerebro-out/xtensa-esp32s3-espidf/release
mkdir -p "$out"
cp "$rel/bootloader.bin" "$out/bootloader.bin"
cp "$rel/partition-table.bin" "$out/partitions.bin"
espflash save-image --chip esp32s3 --flash-mode dio --flash-size 8mb "$rel/cerebro-fw" "$out/app.bin"
ls -l "$out"
