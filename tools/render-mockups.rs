// Writes the pages of the patch as HTML files. Needs a patched checkout of Tobira in the folder "tobira" of this repository:
//   rustc --edition 2024 tools/render-mockups.rs -o render-mockups && ./render-mockups

#[path = "../tobira/backend/src/auth/lti/pages.rs"]
mod pages;
use pages::*;

fn item(kind: Kind, id: &str, title: &str, sub: &str, badge: Option<&str>, checked: bool) -> Item {
    Item { kind, id: id.into(), title: title.into(), subtitle: sub.into(), thumbnail: None, badge: badge.map(String::from), checked }
}

fn main() {
    let items = vec![
        item(Kind::Series, "a1", "Analysis I – Vorlesung WiSe 2026/27", "24 Videos", None, true),
        item(Kind::Video, "v1", "Analysis I – 12. Vorlesung: Der Hauptsatz der Differential- und Integralrechnung", "Prof. Dr. Jonas Weber", Some("1:28:14"), true),
        item(Kind::Video, "v2", "Analysis I – Übung 7: Grenzwerte von Folgen", "Dr. Anna Schmidt, Lena Hoffmann", Some("52:03"), false),
        item(Kind::Series, "a2", "Lineare Algebra für Informatiker", "31 Videos", None, false),
        item(Kind::Playlist, "p1", "Klausurvorbereitung Mathematik", "Playlist von Dr. Anna Schmidt", None, false),
        item(Kind::Video, "v3", "Analysis I – Tutorium: Konvergenzkriterien", "Lena Hoffmann", Some("38:47"), false),
    ];
    let carried = vec!["video:v9".to_string(), "series:a7".to_string()];
    let v = SelectView {
        lang: Lang::De, action: "/~lti/deeplink", ticket: "TICKET", site_title: "Videoportal der Universität Beispielstadt",
        user_name: "Dr. Anna Schmidt", context_title: Some("Analysis I (WiSe 2026/27)"),
        query: "Analysis I", filter: None, items: &items, carried: &carried, accept_multiple: true,
    };
    std::fs::write("picker-de.html", select_page(&v)).unwrap();
    let v2 = SelectView { lang: Lang::En, user_name: "Dr. Anna Schmidt", ..SelectView { lang: Lang::En, action: "/~lti/deeplink", ticket: "T", site_title: "Video portal", user_name: "", context_title: Some("Analysis I"), query: "", filter: Some(Kind::Series), items: &items[..1], carried: &[], accept_multiple: true } };
    std::fs::write("picker-en.html", select_page(&v2)).unwrap();
    std::fs::write("handoff-de.html", handoff_page(Lang::De, "Videoportal der Universität Beispielstadt", "https://video.uni-beispielstadt.de/~lti/enter?token=x")).unwrap();
    std::fs::write("error-de.html", error_page(Lang::De, "Videoportal der Universität Beispielstadt", "launch_rejected")).unwrap();
    std::fs::write("registered-de.html", registration_done_page(Lang::De, "Videoportal der Universität Beispielstadt")).unwrap();
}
