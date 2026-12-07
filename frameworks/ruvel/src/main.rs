use std::ops::Add;

use ruvel::{
    foundation::Application,
    http::{Response, Status},
};
use tokio::net::TcpListener;

use crate::app::http::controllers::HttpArenaController;

mod app;
mod bootstrap;
mod routes;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Instantiate application through bootstrap file
    let app = bootstrap::app().await;

    let tlsapp = Application::configure("")
        .with_routing(|router| {
            router.web(|route| {
                route.post("/echo", async move |_req| _req.body);
                route.post("baseline11", |req| async move {
                    HttpArenaController.baseline_post(req).await
                });
                route.get("baseline11", |req| async move {
                    HttpArenaController.baseline(req).await
                });
            });
        })
        .with_tls("/certs/server.crt", "/certs/server.key")?
        .create()
        .serve(TcpListener::bind("0.0.0.0:8081").await.unwrap());

    tokio::try_join!(app.handle_requests(), tlsapp);

    Ok(())
}
