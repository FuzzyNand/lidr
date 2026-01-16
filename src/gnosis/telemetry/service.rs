use tracing_subscriber::FmtSubscriber;
use tracing::Level;

pub struct Telemetry;

impl Telemetry {
    pub fn init() {
        let subscriber = FmtSubscriber::builder()
            .with_max_level(Level::INFO)
            .without_time() 
            .finish();
        tracing::subscriber::set_global_default(subscriber)
            .expect("setting default subscriber failed");
    }
}
