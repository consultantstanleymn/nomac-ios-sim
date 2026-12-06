//! Error type with a stable code, an exit status and a hint for the agent.
use serde_json::{json, Value};

pub const EXIT_ASSERT: i32 = 1;
pub const EXIT_USAGE: i32 = 2;
pub const EXIT_BUSY: i32 = 3;
pub const EXIT_TIMEOUT: i32 = 4;
pub const EXIT_SETUP: i32 = 5;

#[derive(Debug)]
pub struct Fail {
    pub code: &'static str,
    pub exit: i32,
    pub msg: String,
    pub hint: Option<String>,
}

pub type R = Result<Value, Fail>;

impl Fail {
    pub fn new(code: &'static str, exit: i32, msg: impl Into<String>) -> Self {
        Fail {
            code,
            exit,
            msg: msg.into(),
            hint: None,
        }
    }
    pub fn hint(mut self, h: impl Into<String>) -> Self {
        self.hint = Some(h.into());
        self
    }
    pub fn usage(msg: impl Into<String>) -> Self {
        Fail::new("usage", EXIT_USAGE, msg)
    }
    pub fn setup(msg: impl Into<String>) -> Self {
        Fail::new("setup", EXIT_SETUP, msg)
    }
    pub fn timeout(msg: impl Into<String>) -> Self {
        Fail::new("timeout", EXIT_TIMEOUT, msg)
    }
    pub fn assert(msg: impl Into<String>) -> Self {
        Fail::new("assert", EXIT_ASSERT, msg)
    }
    pub fn to_json(&self) -> Value {
        let mut e = json!({"code": self.code, "message": self.msg});
        if let Some(h) = &self.hint {
            e["hint"] = json!(h);
        }
        e
    }
}
