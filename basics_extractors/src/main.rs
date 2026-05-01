use actix_web::{error, get, post, web, App, HttpResponse, HttpServer, Result};
use serde::Deserialize;

#[derive(Deserialize)]
struct Info {
    user_id: u32,
    friend: String,
}

#[derive(Deserialize)]
struct Data {
    username: String,
}

#[get("/users/{user_id}/{friend}")]
async fn index(info: web::Path<Info>) -> Result<String> {
    Ok(format!("Welcom {}, user_id {}!", info.friend, info.user_id))
}

#[get("/query")]
async fn query(query: web::Query<Data>) -> Result<String> {
    Ok(format!("Resource for: {}", query.username))
}

#[derive(Deserialize)]
struct FormData {
    username: String,
}

#[post("/json")]
async fn json(data: web::Json<Data>) -> Result<String> {
    println!("Username {}", data.username);
    Ok(format!("Deserialized data {}", data.username))
}

/// extract form data using serde
/// this handler gets called only if the content type is *x-www-form-urlencoded*
/// and the content of the request could be deserialized to a `FormData` struct
#[post("/")]
async fn form(form: web::Form<FormData>) -> Result<String> {
    Ok(format!("Welcome {}!", form.username))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        let json_config = web::JsonConfig::default()
            .limit(4096)
            .error_handler(|err, _req| {
                error::InternalError::from_response(err, HttpResponse::Conflict().finish()).into()
            });
        App::new()
            .service(web::scope("/").app_data(json_config).service(json))
            .service(index)
            .service(query)
    })
    .bind(("127.0.0.1", 7878))?
    .run()
    .await
}
