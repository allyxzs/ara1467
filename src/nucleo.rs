//! Core: safe astronomy activities planner for kids and families.
#[derive(Debug, Clone)]
pub struct Activity { pub name:&'static str, pub min_age:u32, pub minutes:u32, pub sky:&'static str, pub needs:&'static str, pub kind:&'static str }
pub const CATALOG: &[Activity] = &[
 Activity{name:"Constellation Story Circle",min_age:4,minutes:15,sky:"any",needs:"blanket",kind:"story"},
 Activity{name:"Moon Sketching",min_age:5,minutes:20,sky:"clear",needs:"paper",kind:"observe"},
 Activity{name:"Paper Rocket Launch",min_age:6,minutes:25,sky:"any",needs:"paper",kind:"build"},
 Activity{name:"Shadow Clock",min_age:7,minutes:20,sky:"clear",needs:"stick",kind:"measure"},
 Activity{name:"Red-Light Treasure Hunt",min_age:5,minutes:15,sky:"any",needs:"flashlight",kind:"game"},
 Activity{name:"Binocular Star Hopping",min_age:8,minutes:30,sky:"clear",needs:"binoculars",kind:"observe"},
 Activity{name:"Planet Parade Cards",min_age:6,minutes:15,sky:"cloudy",needs:"paper",kind:"game"},
 Activity{name:"Crater Clay Models",min_age:5,minutes:25,sky:"cloudy",needs:"clay",kind:"build"},
 Activity{name:"Meteor Counting Picnic",min_age:7,minutes:30,sky:"clear",needs:"blanket",kind:"observe"},
 Activity{name:"Telescope Safety Drill",min_age:8,minutes:15,sky:"any",needs:"telescope",kind:"safety"},
];
pub const SAFETY: &[&str] = &[
 "Never look directly at the Sun — not even at sunset, and never through binoculars or a telescope without a certified solar filter fitted by an adult.",
 "An adult supervises the whole session; keep a charged phone and a warm layer for every child.",
 "Use dim red light at night to protect night vision; watch footing, cables and tripod legs in the dark.",
 "Check weather and local rules for the site; end early if anyone is cold, tired or uncomfortable.",
];
#[derive(Debug, Clone)]
pub struct Plan { pub headline:String, pub total_minutes:u32, pub items:Vec<(String,u32,String)>, pub skipped:Vec<String> }
pub fn plan(youngest_age:u32, minutes:u32, sky:&str, materials:&[String]) -> Result<Plan,String> {
    if youngest_age==0 || youngest_age>17 { return Err("youngest_age must be 1..17".into()); }
    if minutes<10 || minutes>480 { return Err("minutes must be 10..480".into()); }
    let sky=sky.to_lowercase();
    if !["clear","cloudy","any"].contains(&sky.as_str()) { return Err("sky must be clear|cloudy|any".into()); }
    let has=|need:&str| materials.iter().any(|m| m.to_lowercase()==need);
    let mut items=Vec::new(); let mut skipped=Vec::new(); let mut used=0u32; let mut clock=0u32;
    // deterministic order: safety/story first, then catalog order
    let mut ordered:Vec<&Activity>=CATALOG.iter().collect();
    ordered.sort_by_key(|x| match x.kind {"safety"=>0,"story"=>1,_=>2});
    for act in ordered {
        if act.min_age>youngest_age { skipped.push(format!("{} (needs age {}+)",act.name,act.min_age)); continue; }
        if act.sky!="any" && sky!="any" && act.sky!=sky { skipped.push(format!("{} (needs {} sky)",act.name,act.sky)); continue; }
        if !has(act.needs) { skipped.push(format!("{} (needs {})",act.name,act.needs)); continue; }
        if used+act.minutes>minutes { skipped.push(format!("{} (does not fit remaining time)",act.name)); continue; }
        items.push((act.name.to_string(),act.minutes,format!("T+{} min",clock)));
        clock+=act.minutes; used+=act.minutes;
    }
    if items.is_empty() { return Err("no activity fits: add materials, time, or check age/sky".into()); }
    Ok(Plan{headline:format!("{} activities · {} min",items.len(),used),total_minutes:used,items,skipped})
}
pub fn demo() -> Plan {
    plan(7,75,"clear",&["paper".into(),"blanket".into(),"flashlight".into(),"stick".into()]).expect("demo")
}
pub fn esc(s:&str)->String{ s.replace('\\',"\\\\").replace('"',"\\\"") }
pub fn plan_json(p:&Plan)->String{
    let items=p.items.iter().map(|(n,m,t)|format!("{{\"activity\":\"{}\",\"minutes\":{},\"starts\":\"{}\"}}",esc(n),m,t)).collect::<Vec<_>>().join(",");
    let skipped=p.skipped.iter().map(|s|format!("\"{}\"",esc(s))).collect::<Vec<_>>().join(",");
    let safety=SAFETY.iter().map(|s|format!("\"{}\"",esc(s))).collect::<Vec<_>>().join(",");
    format!("{{\"headline\":\"{}\",\"score\":{},\"total_minutes\":{},\"activities\":[{}],\"skipped\":[{}],\"safety\":[{}],\"note\":\"Family planning aid — adult supervision always; never look at the Sun.\"}}",
        esc(&p.headline),p.items.len(),p.total_minutes,items,skipped,safety)
}
/// Minimal JSON field extraction for our flat input shape.
pub fn num_field(src:&str,key:&str)->Option<u32>{
    let pat=format!("\"{}\"",key); let i=src.find(&pat)?; let rest=&src[i+pat.len()..];
    let rest=rest.trim_start().strip_prefix(':')?.trim_start();
    let digits:String=rest.chars().take_while(|c|c.is_ascii_digit()).collect();
    digits.parse().ok()
}
pub fn str_field(src:&str,key:&str)->Option<String>{
    let pat=format!("\"{}\"",key); let i=src.find(&pat)?; let rest=&src[i+pat.len()..];
    let rest=rest.trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    Some(rest.chars().take_while(|c|*c!='"').collect())
}
pub fn arr_field(src:&str,key:&str)->Vec<String>{
    let pat=format!("\"{}\"",key); let Some(i)=src.find(&pat) else {return vec![]};
    let rest=&src[i+pat.len()..]; let Some(b)=rest.find('[') else {return vec![]};
    let Some(e)=rest[b..].find(']') else {return vec![]};
    rest[b..b+e].split('"').skip(1).step_by(2).map(|s|s.to_string()).collect()
}
pub fn plan_from_json(src:&str)->Result<Plan,String>{
    plan(num_field(src,"youngest_age").ok_or("youngest_age required")?,
         num_field(src,"minutes").ok_or("minutes required")?,
         &str_field(src,"sky").unwrap_or_else(||"any".into()),
         &arr_field(src,"materials"))
}
