use ara1467::nucleo::{demo, plan, plan_from_json, plan_json, CATALOG, SAFETY};
use ara1467::grafico::grafico_svg;
use ara1467::web::PAGE;
#[test] fn demo_fits() { let d=demo(); assert!(d.total_minutes<=75); assert!(d.items.len()>=3); }
#[test] fn age_gate() { let p=plan(5,120,"any",&["paper".into(),"blanket".into(),"flashlight".into()]).unwrap();
    assert!(p.items.iter().all(|(n,_,_)| CATALOG.iter().find(|c|c.name==n).unwrap().min_age<=5)); }
#[test] fn sky_and_materials() { let p=plan(9,60,"cloudy",&["paper".into()]).unwrap();
    assert!(p.items.iter().any(|(n,_,_)| n=="Planet Parade Cards")); }
#[test] fn validation() { assert!(plan(0,60,"clear",&[]).is_err()); assert!(plan(7,5,"clear",&[]).is_err());
    assert!(plan(7,60,"storm",&[]).is_err()); }
#[test] fn json_roundtrip() { let p=plan_from_json(r#"{"youngest_age":7,"minutes":75,"sky":"clear","materials":["paper","blanket","flashlight","stick"]}"#).unwrap();
    let j=plan_json(&p); assert!(j.contains("\"headline\"")); assert!(j.contains("Never look directly at the Sun")); }
#[test] fn safety_present() { assert!(SAFETY.len()>=4); }
#[test] fn grafico_deterministic() { assert_eq!(grafico_svg(),grafico_svg()); assert!(grafico_svg().contains("#fbbf24")); }
#[test] fn trilingual_page() {
    for t in ["data-lang=\"en\"","data-lang=\"pt\"","data-lang=\"es\"","localStorage","ara1467-lang"] { assert!(PAGE.contains(t),"{t}"); }
    // same i18n keys: count key occurrences per language block line
    let keys=["kicker","title","subtitle","run","privacy","result","how","limits","output"];
    for k in keys { assert_eq!(PAGE.matches(&format!("\"{k}\":")).count(),3,"key {k}"); }
}
#[test] fn readmes_link() {
    for f in ["README.md","README.pt-BR.md","README.es.md"] {
        let t=std::fs::read_to_string(f).unwrap();
        assert!(t.contains("README.pt-BR.md")&&t.contains("README.es.md")&&t.contains("assets/demo.gif"),"{f}");
    }
}
