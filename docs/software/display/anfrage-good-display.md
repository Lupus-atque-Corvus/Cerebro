# Anfrage an den Support von Good Display (Entwurf)

Entwurf vom 17.12.2026, zum Abschicken durch Traum über das Kontaktformular oder per E-Mail an Good Display. Persönliche Angaben (Name, Absender) ergänzt Traum beim Versand.

---

Subject: GDEM0154F61H / SSD2681 – questions on LUT access, undocumented commands and partial update

Hello Good Display team,

I am building a small battery-powered device with the GDEM0154F61H (1.54", 200×200, BWRY, SSD2681). I am using the "SSD2681 Advance Information Rev 1.0 (Oct 2025)", the "GDEM0154F61H Product Specifications Rev 1.0 (2026/05/15)" and your sample code A32-GDEM0154F61H (2026-05-13). Could you please help with the following questions?

1. **LUT access.** The SSD2681 command table lists no LUT registers. Is there a documented way to load a custom waveform into volatile registers (not OTP/MTP), for example with PSR B[7] LUT_EN=1? If yes, which commands and data format apply? We will never send any OTP/MTP programming command.
2. **Reading the factory waveform.** Is the format of the "Compressed LUT" in MTP (readable with 0x92 RMTP) documented? Can phases, voltage levels and frame counts be derived from it?
3. **Undocumented commands.** Your sample code and the specification (section 10.2) send 0xE9 0x01. The fast mode sends 0xEF 0x01, 0xF6 0x24, 0xEF 0x00 and 0xA5 without parameters. What do these commands do, and are they safe to send on every power-up?
4. **Fast mode.** Does 0xE0 0x02 / 0xE6 0x5C select a dedicated fast waveform in OTP? For which temperature range is the fast mode intended?
5. **Partial update.** Does the OTP of the GDEM0154F61H contain a waveform suitable for 0x83 PTLW partial updates? The command table shows 9 bytes for PTLW (and 4 bytes for 0x61 TRES), the text describes 5 parameters (A–E). Which is correct? With PMODE=1, does 0x10 DTM expect only the window data or the full frame?
6. **Refresh interval.** What minimum interval between two full refreshes do you recommend for this panel, and how many refreshes in a row are acceptable during active use?
7. **Sample code license.** Under which license may the sample code A32-GDEM0154F61H be used? We would like to credit it correctly in a non-commercial open project.

Thank you very much for your help.

Best regards
