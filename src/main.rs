use clap::Parser;
use std::net::SocketAddr;

#[derive(Parser, Debug)]
#[command(name = "catenaria")]
#[command(about = "Catenary sag mechanics web app for home hanging-load planning")]
struct Cli {
    /// Address to bind the local web server to
    #[arg(long, default_value = "127.0.0.1")]
    host: String,

    /// Port to bind the local web server to
    #[arg(long, default_value_t = 8080)]
    port: u16,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let addr: SocketAddr = format!("{}:{}", cli.host, cli.port).parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("Catenaria running at http://{}", listener.local_addr()?);
    println!("Educational planning only; not structural certification.");
    axum::serve(listener, catenaria::app()).await?;
    Ok(())
}
