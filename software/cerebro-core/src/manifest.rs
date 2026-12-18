//! Manifest vom Host (Spezifikation 2.2): Version, Standard-Plugin und Plugin-Liste.
//!
//! Der Leser ist bewusst klein: Er versteht genau das JSON, das der Host
//! erzeugt (Objekte, Arrays, Zeichenketten, Zahlen, `true`, `false`, `null`),
//! überspringt unbekannte Schlüssel (Erweiterungen des Hosts brechen das Gerät
//! nicht) und nimmt die Texte aus dem Eingang ohne Kopie. Zeichenketten mit
//! `\`-Escapes werden abgelehnt (shortcut: Namen mit Anführungszeichen gehen
//! nicht; erst nötig, wenn Plugin-Namen so etwas brauchen).

/// Höchstzahl der Plugins im Menü.
pub const MAX_PLUGINS: usize = 16;
/// Tiefste erlaubte Schachtelung beim Überspringen unbekannter Werte.
const MAX_DEPTH: u8 = 8;

/// Fehler beim Lesen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Kein gültiges JSON oder unerwartetes Ende.
    Syntax,
    /// Zeichenkette mit Escape-Folge.
    Escape,
    /// Pflichtfeld fehlt (`version`, `plugins`, `id`, `name`).
    Missing,
    /// Mehr als [`MAX_PLUGINS`] Plugins.
    TooMany,
    /// Zu tief geschachtelt.
    TooDeep,
}

/// Ein Plugin des Manifests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ManifestPlugin<'a> {
    /// Kennung, steht in den Metadaten der Aufnahme.
    pub id: &'a str,
    /// Anzeigename im Menü.
    pub name: &'a str,
    /// Pfad der Ansage-WAV im Eingang, falls vorhanden.
    pub announcement: Option<&'a str>,
    /// Längste Aufnahmedauer in Sekunden, falls begrenzt.
    pub max_duration_s: Option<u32>,
}

/// Gelesenes Manifest.
#[derive(Clone, Debug)]
pub struct Manifest<'a> {
    /// Versionsnummer, wächst mit jeder Änderung am Host.
    pub version: u32,
    plugins: [ManifestPlugin<'a>; MAX_PLUGINS],
    count: usize,
    default: usize,
}

struct Reader<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> Reader<'a> {
    fn skip_ws(&mut self) {
        while self
            .src
            .as_bytes()
            .get(self.pos)
            .is_some_and(u8::is_ascii_whitespace)
        {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.src.as_bytes().get(self.pos).copied()
    }

    fn expect(&mut self, byte: u8) -> Result<(), Error> {
        if self.peek() == Some(byte) {
            self.pos += 1;
            Ok(())
        } else {
            Err(Error::Syntax)
        }
    }

    fn eat(&mut self, byte: u8) -> bool {
        let hit = self.peek() == Some(byte);
        if hit {
            self.pos += 1;
        }
        hit
    }

    fn string(&mut self) -> Result<&'a str, Error> {
        self.expect(b'"')?;
        let start = self.pos;
        let rest = &self.src[start..];
        let len = rest.find(['"', '\\']).ok_or(Error::Syntax)?;
        if rest.as_bytes()[len] == b'\\' {
            return Err(Error::Escape);
        }
        if rest[..len].bytes().any(|b| b < 0x20) {
            return Err(Error::Syntax);
        }
        self.pos = start + len + 1;
        Ok(&rest[..len])
    }

    fn number(&mut self) -> Result<u32, Error> {
        self.skip_ws();
        let start = self.pos;
        while self
            .src
            .as_bytes()
            .get(self.pos)
            .is_some_and(u8::is_ascii_digit)
        {
            self.pos += 1;
        }
        self.src[start..self.pos].parse().map_err(|_| Error::Syntax)
    }

    /// Überspringt einen beliebigen Wert.
    fn skip_value(&mut self, depth: u8) -> Result<(), Error> {
        if depth > MAX_DEPTH {
            return Err(Error::TooDeep);
        }
        match self.peek().ok_or(Error::Syntax)? {
            b'"' => self.string().map(drop),
            b'{' => {
                self.pos += 1;
                if self.eat(b'}') {
                    return Ok(());
                }
                loop {
                    self.string()?;
                    self.expect(b':')?;
                    self.skip_value(depth + 1)?;
                    if self.eat(b'}') {
                        return Ok(());
                    }
                    self.expect(b',')?;
                }
            }
            b'[' => {
                self.pos += 1;
                if self.eat(b']') {
                    return Ok(());
                }
                loop {
                    self.skip_value(depth + 1)?;
                    if self.eat(b']') {
                        return Ok(());
                    }
                    self.expect(b',')?;
                }
            }
            _ => {
                // Zahl, true, false, null: bis zum nächsten Trenner.
                let start = self.pos;
                while self
                    .src
                    .as_bytes()
                    .get(self.pos)
                    .is_some_and(|b| !b",]} \t\r\n".contains(b))
                {
                    self.pos += 1;
                }
                let word = &self.src[start..self.pos];
                let is_number = word.parse::<f64>().is_ok();
                if is_number || matches!(word, "true" | "false" | "null") {
                    Ok(())
                } else {
                    Err(Error::Syntax)
                }
            }
        }
    }

    /// Liest ein Objekt und ruft für jeden Schlüssel `f` auf; `f` liest den Wert selbst.
    fn object(
        &mut self,
        mut f: impl FnMut(&mut Self, &'a str) -> Result<(), Error>,
    ) -> Result<(), Error> {
        self.expect(b'{')?;
        if self.eat(b'}') {
            return Ok(());
        }
        loop {
            let key = self.string()?;
            self.expect(b':')?;
            f(self, key)?;
            if self.eat(b'}') {
                return Ok(());
            }
            self.expect(b',')?;
        }
    }
}

impl<'a> Manifest<'a> {
    /// Liest das Manifest aus `src`.
    ///
    /// # Errors
    ///
    /// Bei ungültigem JSON, fehlenden Pflichtfeldern oder zu vielen Plugins.
    pub fn parse(src: &'a str) -> Result<Self, Error> {
        let mut r = Reader { src, pos: 0 };
        let mut version = None;
        let mut default_id = None;
        let mut plugins = [ManifestPlugin::default(); MAX_PLUGINS];
        let mut count = 0usize;
        let mut have_plugins = false;
        r.object(|r, key| match key {
            "version" => {
                version = Some(r.number()?);
                Ok(())
            }
            "standard" => {
                default_id = Some(r.string()?);
                Ok(())
            }
            "plugins" => {
                have_plugins = true;
                r.expect(b'[')?;
                if r.eat(b']') {
                    return Ok(());
                }
                loop {
                    if count == MAX_PLUGINS {
                        return Err(Error::TooMany);
                    }
                    plugins[count] = read_plugin(r)?;
                    count += 1;
                    if r.eat(b']') {
                        return Ok(());
                    }
                    r.expect(b',')?;
                }
            }
            _ => r.skip_value(0),
        })?;
        if r.peek().is_some() {
            return Err(Error::Syntax);
        }
        let version = version.ok_or(Error::Missing)?;
        if !have_plugins {
            return Err(Error::Missing);
        }
        let default = default_id
            .and_then(|id| plugins[..count].iter().position(|p| p.id == id))
            .unwrap_or(0);
        Ok(Self {
            version,
            plugins,
            count,
            default,
        })
    }

    /// Plugins in Menü-Reihenfolge.
    #[must_use]
    pub fn plugins(&self) -> &[ManifestPlugin<'a>] {
        &self.plugins[..self.count]
    }

    /// Index des Standard-Plugins; 0, wenn `standard` fehlt oder unbekannt ist.
    #[must_use]
    pub const fn default_index(&self) -> usize {
        self.default
    }
}

fn read_plugin<'a>(r: &mut Reader<'a>) -> Result<ManifestPlugin<'a>, Error> {
    let (mut id, mut name) = (None, None);
    let mut plugin = ManifestPlugin::default();
    r.object(|r, key| match key {
        "id" => {
            id = Some(r.string()?);
            Ok(())
        }
        "name" => {
            name = Some(r.string()?);
            Ok(())
        }
        "ansage" => {
            plugin.announcement = Some(r.string()?);
            Ok(())
        }
        "max_dauer_s" => {
            plugin.max_duration_s = Some(r.number()?);
            Ok(())
        }
        _ => r.skip_value(0),
    })?;
    plugin.id = id.ok_or(Error::Missing)?;
    plugin.name = name.ok_or(Error::Missing)?;
    Ok(plugin)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: &str = r#"{
  "version": 3,
  "standard": "auto",
  "plugins": [
    { "id": "auto", "name": "Auto", "ansage": "plugins/auto.wav" },
    { "id": "einkauf", "name": "Einkaufsliste", "ansage": "plugins/einkauf.wav", "max_dauer_s": 60 },
    { "id": "training", "name": "Trainingslog", "ansage": "plugins/training.wav" }
  ]
}"#;

    #[test]
    fn reads_the_example_from_the_specification() {
        let m = Manifest::parse(SPEC).unwrap();
        assert_eq!(m.version, 3);
        assert_eq!(m.plugins().len(), 3);
        assert_eq!(m.plugins()[1].name, "Einkaufsliste");
        assert_eq!(m.plugins()[1].announcement, Some("plugins/einkauf.wav"));
        assert_eq!(m.plugins()[1].max_duration_s, Some(60));
        assert_eq!(m.plugins()[0].max_duration_s, None);
        assert_eq!(m.default_index(), 0);
    }

    #[test]
    fn default_is_found_by_id_and_falls_back_to_first() {
        let training = SPEC.replace("\"standard\": \"auto\"", "\"standard\": \"training\"");
        assert_eq!(Manifest::parse(&training).unwrap().default_index(), 2);
        let unknown = SPEC.replace("\"standard\": \"auto\"", "\"standard\": \"gibtsnicht\"");
        assert_eq!(Manifest::parse(&unknown).unwrap().default_index(), 0);
        let m = Manifest::parse(r#"{"version":1,"plugins":[{"id":"a","name":"A"}]}"#).unwrap();
        assert_eq!(m.default_index(), 0);
    }

    #[test]
    fn unknown_keys_are_skipped_at_any_level() {
        let src = r#"{"x":{"a":[1,2,{"b":null}],"c":true},"version":7,"neu":[1.5,-2e3,"t"],
            "plugins":[{"id":"a","name":"Ä ö ü","farbe":{"r":1},"liste":[[],{}]}],"ende":false}"#;
        let m = Manifest::parse(src).unwrap();
        assert_eq!(m.version, 7);
        assert_eq!(m.plugins()[0].name, "Ä ö ü");
    }

    #[test]
    fn empty_plugin_list_is_valid() {
        let m = Manifest::parse(r#"{"version":1,"plugins":[]}"#).unwrap();
        assert!(m.plugins().is_empty());
    }

    #[test]
    fn missing_fields_are_reported() {
        assert_eq!(
            Manifest::parse(r#"{"plugins":[]}"#).unwrap_err(),
            Error::Missing
        );
        assert_eq!(
            Manifest::parse(r#"{"version":1}"#).unwrap_err(),
            Error::Missing
        );
        assert_eq!(
            Manifest::parse(r#"{"version":1,"plugins":[{"name":"A"}]}"#).unwrap_err(),
            Error::Missing
        );
        assert_eq!(
            Manifest::parse(r#"{"version":1,"plugins":[{"id":"a"}]}"#).unwrap_err(),
            Error::Missing
        );
    }

    #[test]
    fn too_many_plugins_are_refused() {
        let mut s = String::from(r#"{"version":1,"plugins":["#);
        for i in 0..=MAX_PLUGINS {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!(r#"{{"id":"p{i}","name":"P{i}"}}"#));
        }
        s.push_str("]}");
        assert_eq!(Manifest::parse(&s).unwrap_err(), Error::TooMany);
        let ok = s.replacen(r#",{"id":"p16","name":"P16"}"#, "", 1);
        assert_eq!(Manifest::parse(&ok).unwrap().plugins().len(), MAX_PLUGINS);
    }

    #[test]
    fn broken_input_is_an_error_not_a_panic() {
        for src in [
            "",
            "{",
            "[]",
            r#"{"version":}"#,
            r#"{"version":1,"plugins":[{"id":"a","name":"A"}]"#,
            r#"{"version":1,"plugins":[]} x"#,
            r#"{"version":-1,"plugins":[]}"#,
            r#"{"version":1,"plugins":[{"id":"a\"b","name":"A"}]}"#,
            "{\"version\":1,\"plugins\":[],\"a\":tru}",
            "{\"version\":1,\"plugins\":[{\"id\":\"a\",\"name\":\"\u{1}\"}]}",
        ] {
            assert!(Manifest::parse(src).is_err(), "{src:?}");
        }
        assert_eq!(
            Manifest::parse(r#"{"version":1,"plugins":[{"id":"a\"b","name":"A"}]}"#).unwrap_err(),
            Error::Escape
        );
    }

    #[test]
    fn deep_nesting_is_refused() {
        let deep = format!(
            r#"{{"version":1,"plugins":[],"x":{}{}}}"#,
            "[".repeat(20),
            "]".repeat(20)
        );
        assert_eq!(Manifest::parse(&deep).unwrap_err(), Error::TooDeep);
    }
}
