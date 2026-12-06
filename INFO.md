# Tobira für Moodle, Canvas & Co.

**Videos gehören in den Kurs, nicht in eine weitere Plattform, bei der man sich erst anmelden muss.**

Mit der neuen LTI-1.3-Anbindung wird Tobira zu einem Werkzeug, das Lehrende direkt in ihrer Lernplattform benutzen: Aufzeichnung auswählen, in den Kurs einfügen, fertig. Studierende klicken auf die Aktivität und sehen das Video. Kein zweites Passwort, kein Umweg über einen Link in der Mail.

## Was sich ändert

**Für Lehrende:** In Moodle auf „Aktivität anlegen“ klicken, „Videoportal“ wählen, nach der Vorlesung suchen, anhaken, bestätigen. Mehrere Videos, ganze Serien oder Playlists lassen sich in einem Rutsch einfügen, jedes wird eine eigene Aktivität im Kurs. Es erscheint nur, was die Person auch sehen darf.

**Für Studierende:** Ein Klick im Kurs genügt. Wer im Kurs eingeschrieben ist, ist im Videoportal angemeldet und landet direkt bei der richtigen Serie oder dem richtigen Video.

**Für Administrierende:** Eine URL in Moodle einfügen, die Registrierung läuft von selbst. Keine Schlüssel kopieren, keine Client-IDs abtippen. Wer es lieber von Hand macht, bekommt eine vollständige Anleitung mit allen Feldern.

**Für das Rechtekonzept:** Zugriff „für alle in diesem Kurs“ ist eine Zeile in der Zugriffsliste. Tobira bildet aus den LTI-Rollen automatisch Rollen wie `ROLE_LTI_COURSE_4711`. Niemand pflegt Gruppen von Hand: Die Rollen kommen bei jedem Start aus der Lernplattform.

## Was drinsteckt

- **LTI 1.3 und LTI Advantage:** OIDC-Anmeldung, signierte Starts, ausschliesslich RS256
- **Deep Linking 2.0:** Videos, Serien und Playlists als Aktivitäten, mit Suche, Filter und Mehrfachauswahl
- **Namen und Rollen (NRPS 2.0):** Teilnehmendenlisten werden abgeholt und zwischengespeichert
- **Dynamische Registrierung:** eine URL, fertig
- **Rollenabbildung:** Lehrende, Tutorinnen, Lernende, Administratoren, jeweils mit eigenen Zusatzrollen
- **Mehrere Plattformen gleichzeitig:** Moodle der Hochschule, Canvas der Fakultät, ILIAS im Fachbereich
- **Einbettung im iframe:** Wo Browser Cookies von Drittanbietern blockieren, öffnet ein Klick das Portal im eigenen Tab
- **Deutsch und Englisch**, nach Browsereinstellung
- **Ohne neue Abhängigkeiten:** gebaut auf dem, was Tobira ohnehin mitbringt

## Sicherheit, die man nicht ständig erklären muss

Anmeldedaten bleiben in der Lernplattform. Tobira prüft bei jedem Start Signatur, Aussteller, Zielgruppe, Ablaufzeit, Nonce und Deployment. Weiterleitungen führen nur auf die eigene Domain. Schlüsselrotation bei der Plattform wird erkannt, ohne dass jemand die Plattform mit Anfragen fluten kann. Die dynamische Registrierung ist standardmässig aus und durch ein Geheimnis geschützt.

## In fünf Minuten startklar

```toml
[auth]
source = "tobira-session"

[auth.lti]
enabled = true
public_url = "https://video.uni-beispielstadt.de"
tool_key = "/etc/tobira/lti-key.pem"

[auth.lti.dynamic_registration]
mode = "token"
token = "ein-langes-zufälliges-geheimnis"
```

Dann in Moodle unter *Website-Administration › Plugins › Aktivitäten › Externes Tool › Tools verwalten* die Registrierungs-URL einfügen.

---

# Tobira for Moodle, Canvas and friends (English)

Videos belong in the course, not behind yet another login. With LTI 1.3, teachers pick recordings straight from their learning platform and students open them with a single click: signed in, in the right place, with the right permissions.

Deep Linking turns videos, series and playlists into proper course activities. Dynamic registration sets the platform up from one pasted URL. Course roles become Tobira roles automatically, so "everyone in this course may watch" is one line in an access list. Several platforms can be connected at the same time, and the picker speaks German and English.
