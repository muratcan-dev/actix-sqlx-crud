use actix_web::{get, post, put, delete, web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Postgres};
use std::env;
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
struct Item {
    id: Uuid,
    name: String,
}

#[derive(Deserialize)]
struct CreateItem {
    name: String,
}

#[post("/items")]
async fn create_item(pool: web::Data<Pool<Postgres>>, data: web::Json<CreateItem>) -> impl Responder {
    let id = Uuid::now_v7();
    let result = sqlx::query!("INSERT INTO items (id, name) VALUES ($1, $2)", id, data.name)
        .execute(pool.get_ref())
        .await;

    match result {
        Ok(_) => HttpResponse::Ok().json(Item { id, name: data.name.clone() }),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

#[get("/items")]
async fn list_items(pool: web::Data<Pool<Postgres>>) -> impl Responder {
    let rows = sqlx::query_as!(Item, "SELECT id, name FROM items")
        .fetch_all(pool.get_ref())
        .await;

    match rows {
        Ok(items) => HttpResponse::Ok().json(items),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

#[put("/items/{id}")]
async fn update_item(pool: web::Data<Pool<Postgres>>, path: web::Path<Uuid>, data: web::Json<CreateItem>) -> impl Responder {
    let id = path.into_inner();
    let result = sqlx::query!("UPDATE items SET name = $1 WHERE id = $2", data.name, id)
        .execute(pool.get_ref())
        .await;

    match result {
        Ok(res) if res.rows_affected() > 0 => HttpResponse::Ok().json(Item { id, name: data.name.clone() }),
        Ok(_) => HttpResponse::NotFound().body("Item not found"),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

#[delete("/items/{id}")]
async fn delete_item(pool: web::Data<Pool<Postgres>>, path: web::Path<Uuid>) -> impl Responder {
    let id = path.into_inner();
    let result = sqlx::query!("DELETE FROM items WHERE id = $1", id)
        .execute(pool.get_ref())
        .await;

    match result {
        Ok(res) if res.rows_affected() > 0 => HttpResponse::Ok().body("Deleted"),
        Ok(_) => HttpResponse::NotFound().body("Item not found"),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();
    let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL not set");

    let pool = Pool::<Postgres>::connect(&database_url)
        .await
        .expect("Veritabanına bağlanılamadı");

    println!("Server running at http://{}:{}", host, port);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .service(create_item)
            .service(list_items)
            .service(update_item)
            .service(delete_item)
    })
    .bind((host, port.parse::<u16>().expect("PORT bir sayı olmalı")))? 
    .run()
    .await
}
