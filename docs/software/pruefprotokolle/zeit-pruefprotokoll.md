# Prüfprotokoll Zeitabgleich per SNTP (20.12.2026)

Aufbau wie `ki-pruefprotokoll.md` (WLAN „Apfel“). Nach dem Flashen stand die Uhr auf dem Bauzeitpunkt plus Laufzeit.

```
I (4091) cerebro_fw::uhr: Uhr: 02:06:51 20.12.2026
I (8286) cerebro_fw::netz: Netz: verbunden mit Netz 1
I (9041) cerebro_fw::uhr: Zeit: per SNTP gestellt auf 02:07:28 20.12.2026, Uhr gestellt: true
```

Die Uhr ging um etwa 30 s nach. Der Abgleich läuft nach jedem WLAN-Aufbau, danach höchstens alle 6 h, nach einem Fehlschlag in 1 h noch einmal. Ohne WLAN-Einrichtung (Netz, Host oder Schlüssel) baut das Gerät nur für den Zeitabgleich auf, wenn ein WLAN gespeichert ist.

Nicht geprüft: Verhalten ohne erreichbaren Zeitserver, Uhr nach langem Stromverlust (Abgleich ist dann der erste Schritt nach dem Einrichten).
