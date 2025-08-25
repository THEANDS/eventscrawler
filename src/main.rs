
use reqwest;
use serde::Deserialize;
use serde_json;


#[derive(Debug, Deserialize)]
struct Event {
    link: String,
    date: String,
    title: Rendered,
    content: Rendered,
    yoast_head_json: Option<Yoast>, // alguns eventos podem não ter
}

#[derive(Debug, Deserialize)]
struct Rendered {
    rendered: String,
}

#[derive(Debug, Deserialize)]
struct Yoast {
    description: Option<String>,
    og_image: Option<Vec<OgImage>>,
}

#[derive(Debug, Deserialize)]
struct OgImage {
    url: String,
}

fn main() {
    let response = reqwest::blocking::get("https://visitveadeiros.com.br/wp-json/wp/v2/evento").unwrap();

    let body = response.text().unwrap();

    let events: Vec<Event> = serde_json::from_str(&body).unwrap();

    for event in events {
        println!("---------------------------");
        println!("Evento: {}", event.title.rendered);
        println!("Data: {}", event.date);
        println!("Link: {}", event.link);
        print!("Conteúdo: {}\n", event.content.rendered);
        println!("Descrição curta: {:?}", event.yoast_head_json.as_ref().and_then(|y| y.description.clone()));
        if let Some(yoast) = &event.yoast_head_json {
            if let Some(images) = &yoast.og_image {
                println!("Imagem: {}", images[0].url);
            }
        }
    }
   
}
