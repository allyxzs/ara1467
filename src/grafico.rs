use crate::nucleo::demo;
pub fn grafico_svg()->String{
    let d=demo(); let mut rows=String::new();
    for (i,(name,mins,_)) in d.items.iter().enumerate(){
        let y=70+i*64; let w=mins*16;
        rows.push_str(&format!("<text x=\"30\" y=\"{}\" fill=\"#eef4ff\" font-family=\"sans-serif\" font-size=\"18\">{}</text><rect x=\"340\" y=\"{}\" width=\"{}\" height=\"30\" rx=\"15\" fill=\"#fbbf24\"/><text x=\"{}\" y=\"{}\" fill=\"#fbbf24\" font-family=\"sans-serif\" font-size=\"16\">{} min</text>",
            y+21,name,y,w,352+w,y+21,mins));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 420\"><rect width=\"900\" height=\"420\" rx=\"28\" fill=\"#0a1022\"/><text x=\"30\" y=\"42\" fill=\"#fff\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"700\">Young Astronomers — demo session</text>{}</svg>\n",rows)
}
