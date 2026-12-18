use std::rc::Rc;

use serde_json::{Value, json};

/// Tells the client how a tool call is going, when the call asked for progress with a `progressToken`.
#[derive(Clone)]
pub struct Progress {
    token: Option<Value>,
    send: Rc<dyn Fn(&Value)>,
}

impl Progress {
    pub fn new(token: Option<Value>, send: Rc<dyn Fn(&Value)>) -> Self {
        Self { token, send }
    }

    /// Sends a progress notification with a message. Nothing is sent when the call asked for no progress.
    pub fn report(&self, message: &str) {
        let Some(token) = &self.token else {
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
        let sent = Rc::new(RefCell::new(Vec::new()));
        let recorded = Rc::clone(&sent);
        let send: Rc<dyn Fn(&Value)> = Rc::new(move |message: &Value| recorded.borrow_mut().push(message.clone()));
        Progress::new(None, Rc::clone(&send)).report("ignored");
        assert!(sent.borrow().is_empty());
        Progress::new(Some(json!("call-1")), send).report("Installing");
        let sent = sent.borrow();
        assert_eq!(sent[0]["params"]["progressToken"], "call-1");
        assert_eq!(sent[0]["params"]["message"], "Installing");
    }
}
