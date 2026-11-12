#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    kombinat::ingress::run_daemon().await
}
