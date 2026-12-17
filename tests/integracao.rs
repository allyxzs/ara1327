use ara1327::{audit, chart_svg, demo, grade, parse, risk_score, stringify, web::PAGINA, Value, PORTA};
#[test] fn demo_deterministic() { assert_eq!(stringify(&demo()), stringify(&demo())); }
#[test] fn demo_has_records() {
    let d = demo();
    assert_eq!(d.get("summary").and_then(|s| s.get("records")).and_then(|v| v.as_num()), Some(8.0));
}
#[test] fn reel_riskier_than_digital() {
    assert!(risk_score("reel", 1960.0, false, 3.0, 1.0) > risk_score("digital", 2020.0, true, 8.0, 4.0));
}
#[test] fn checksum_and_copies_reduce_risk() {
    assert!(risk_score("cassette", 1980.0, true, 8.0, 3.0) < risk_score("cassette", 1980.0, false, 8.0, 1.0));
}
#[test] fn grades() { assert_eq!(grade(80.0), "urgent"); assert_eq!(grade(50.0), "watch"); assert_eq!(grade(10.0), "stable"); }
#[test] fn empty_rejected() { assert!(audit(&parse("{\"records\":[]}").unwrap()).is_err()); }
#[test] fn missing_title_rejected() { assert!(audit(&parse("{\"records\":[{\"year\":1970}]}").unwrap()).is_err()); }
#[test] fn json_roundtrip() {
    let v = parse("{\"a\":[1,true,\"x\\u00e7\"]}").unwrap();
    assert_eq!(parse(&stringify(&v)).unwrap(), v);
}
#[test] fn chart_deterministic() { assert_eq!(chart_svg(), chart_svg()); assert!(chart_svg().contains("<svg")); }
#[test] fn port() { assert_eq!(PORTA, 13270); }
#[test] fn page_trilingual() {
    for marker in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1327-lang"] {
        assert!(PAGINA.contains(marker), "{marker}");
    }
}
#[test] fn i18n_equal_keys() {
    let start = PAGINA.find("const I18N=").unwrap() + "const I18N=".len();
    let end = PAGINA[start..].find(";let lang").unwrap() + start;
    let dict = parse(&PAGINA[start..end]).unwrap();
    let keys = |lang: &str| -> Vec<String> {
        match dict.get(lang) { Some(Value::Obj(pairs)) => { let mut k: Vec<String> = pairs.iter().map(|(n, _)| n.clone()).collect(); k.sort(); k } _ => vec![] }
    };
    assert_eq!(keys("pt"), keys("en")); assert_eq!(keys("es"), keys("en"));
}
#[test] fn readmes_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let t = std::fs::read_to_string(f).unwrap();
        assert!(t.contains("README.pt-BR.md") && t.contains("README.es.md") && t.contains("assets/demo.gif"), "{f}");
    }
}
