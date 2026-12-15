

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    NotInitialized,  
    HardwareFault,
    InvalidState,
}