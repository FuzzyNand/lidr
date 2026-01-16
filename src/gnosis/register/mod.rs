pub mod service;
pub mod types;

#[macro_export]
macro_rules! register_cmd {
    ($cmd_type:ty) => {
        
        const _: () = {
            use $crate::gnosis::register::types::{CommandRegistration, GnosisCommand};
            
            fn create_instance() -> Box<dyn GnosisCommand> {
                Box::new(<$cmd_type>::default())
            }

            inventory::submit! {
                CommandRegistration {
                    factory: create_instance,
                }
            }
        };
    };
}
