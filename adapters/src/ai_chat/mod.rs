pub mod adapter;
pub mod input;
pub mod results;

// Re-export the main adapter type
pub use adapter::AiChat;
pub use input::{InputState, NotepadState};
pub use results::Results;
