use lumenize::Runner;

#[tokio::main]
async fn main() -> lumenize::Result<()> {
    Runner::from_args(lumenize::package!())?.run().await
}
