use serde_json::{Value, json};

/// Tells the client how a tool call is going, when the call asked for progress with a `progressToken`.
pub struct Progress<'a> {
    token: Option<&'a Value>,
    send: &'a dyn Fn(&Value),
}

impl<'a> Progress<'a> {
    pub fn new(token: Option<&'a Value>, send: &'a dyn Fn(&Value)) -> Self {
        Self { token, send }
    }

    /// Sends a progress notification with a message. Nothing is sent when the call asked for no progress.
    pub fn report(&self, message: &str) {
        let Some(token) = self.token else {
            return;
        };
        (self.send)(&json!({
            "jsonrpc": "2.0",
            "method": "notifications/progress",
            "params": { "progressToken": token, "progress": 0, "message": message },
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn reports_only_when_the_call_asked_for_progress() {
        let sent = RefCell::new(Vec::new());
        let send = |message: &Value| sent.borrow_mut().push(message.clone());
        Progress::new(None, &send).report("ignored");
        assert!(sent.borrow().is_empty());
        let token = json!("call-1");
        Progress::new(Some(&token), &send).report("Installing");
        let sent = sent.borrow();
        assert_eq!(sent[0]["params"]["progressToken"], "call-1");
        assert_eq!(sent[0]["params"]["message"], "Installing");
    }
}
