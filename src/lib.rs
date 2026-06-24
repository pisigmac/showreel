pub mod cli;
pub mod config;
pub mod capture;
pub mod process;
pub mod export;
pub mod gpu;
pub mod audio;
pub mod ci_capture;
pub mod db;
pub mod storage;
pub mod render;
pub mod server;
pub mod metrics;
pub mod ratelimit;
pub mod error;
pub mod utils;


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lib_compiles() {
        // Ensure all modules compile
        assert!(true);
    }
}
