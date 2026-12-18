# Cerebro für Android

Zeigt die Web-Oberfläche des Hosts (H6). Beim ersten Start fragt die App nach der Adresse des Hosts, zum Beispiel `http://192.168.1.10:8484`; das Token gibt man auf der Seite ein. Menü: „Neu laden“, „Host-Adresse ändern“.

Der Host muss im Heimnetz erreichbar sein: `CEREBRO_ADDR=0.0.0.0:8484`.

## Bauen

JDK 17 oder neuer und das Android-SDK (Pfad in `local.properties`, `sdk.dir=…`):

```
gradlew.bat assembleRelease
```

Ergebnis `app/build/outputs/apk/release/app-release.apk`, mit dem Debug-Schlüssel signiert (zum Installieren per USB oder Datei, nicht für den Play Store).

Offen: Benachrichtigungen (Briefing fertig, Antwort da).
