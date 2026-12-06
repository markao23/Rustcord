use std::io::ErrorKind;

use rustcord::{build_router, state::AppState, ui};
use std::net::TcpListener as StdTcpListener;
use tracing::{error, info};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

fn main() -> eframe::Result<()> {
    init_logs();

    if std::env::args().any(|arg| arg == "--serve") {
        run_server_blocking();
        return Ok(());
    }

    start_embedded_server();
    ui::run_client()
}

fn init_logs() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rustcord=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
}

fn start_embedded_server() {
    match StdTcpListener::bind("127.0.0.1:3000") {
        Ok(std_listener) => {
            if let Err(err) = std_listener.set_nonblocking(true) {
                error!(%err, "falha ao configurar socket non-blocking");
                return;
            }

            std::thread::spawn(move || {
                let rt = tokio::runtime::Builder::new_multi_thread()
                    .enable_all()
                    .build()
                    .expect("falha ao criar o runtime tokio do servidor");
                
                rt.block_on(async move {
                    let listener = tokio::net::TcpListener::from_std(std_listener)
                        .expect("falha ao converter TcpListener");
                    let app = build_router(AppState::new());

                    info!("Servidor Rustcord online em background (127.0.0.1:3000)");
                    if let Err(err) = axum::serve(listener, app).await {
                        error!(%err, "erro no servidor em background");
                    }
                });
            });
        }
        Err(err) if err.kind() == ErrorKind::AddrInUse => {
            info!("Servidor ja ta em rodando na porta 3000; conectado nele");
        }
        Err(err) => {
            error!(%err, "não foi possivel abrir a porta 3000");
        }
    }
}

fn run_server_blocking() {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("falha ao criar runtime Tokio");

    rt.block_on(async {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
            .await
            .expect("falha ao abrir porta 3000");
        let app = build_router(AppState::new());

        info!("Servidor Rustcord (modo dedicado) em http://127.0.0.1:3000");
        axum::serve(listener, app)
            .await
            .expect("erro fatal no servidor");
    });
}
