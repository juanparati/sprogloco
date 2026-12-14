use std::collections::VecDeque;
use std::sync::Mutex;

use async_trait::async_trait;

use crate::ai::{AlternativeRequest, Correction, Corrector};

/// A corrector that answers from a script instead of calling a provider, so tests never
/// reach the network. Swap it in with `app.swap_as(..)`.
#[derive(Default)]
pub struct FakeCorrector {
    answers: Mutex<VecDeque<Answer>>,
    proposals: Mutex<VecDeque<Answer>>,
    corrections: Mutex<Vec<Correction>>,
    requests: Mutex<Vec<AlternativeRequest>>,
}

enum Answer {
    Structured(serde_json::Value),
    Failure(String),
}

impl FakeCorrector {
    /// Answer each correction with the next structured answer.
    pub fn answering(answers: impl IntoIterator<Item = serde_json::Value>) -> Self {
        Self {
            answers: Mutex::new(answers.into_iter().map(Answer::Structured).collect()),
            ..Self::default()
        }
    }

    /// Answer each request for an alternative with the next structured answer.
    pub fn proposing(proposals: impl IntoIterator<Item = serde_json::Value>) -> Self {
        Self {
            proposals: Mutex::new(proposals.into_iter().map(Answer::Structured).collect()),
            ..Self::default()
        }
    }

    /// Fail every call, as a provider that is down or overloaded would.
    pub fn failing(message: impl Into<String>) -> Self {
        let message = message.into();

        Self {
            answers: Mutex::new(VecDeque::from([Answer::Failure(message.clone())])),
            proposals: Mutex::new(VecDeque::from([Answer::Failure(message)])),
            ..Self::default()
        }
    }

    pub fn assert_corrected(&self, text: &str) {
        let corrections = self.corrections.lock().unwrap();

        assert!(
            corrections.iter().any(|correction| correction.text == text),
            "The AI was not asked to correct {text:?}.",
        );
    }

    pub fn assert_corrected_where(&self, matches: impl Fn(&Correction) -> bool) {
        let corrections = self.corrections.lock().unwrap();

        assert!(
            corrections.iter().any(matches),
            "No correction matched the expectation.",
        );
    }

    pub fn assert_never_corrected(&self) {
        let corrections = self.corrections.lock().unwrap();

        assert!(corrections.is_empty(), "The AI was asked to correct a text.");
    }

    pub fn assert_proposed_for(&self, text: &str) {
        let requests = self.requests.lock().unwrap();

        assert!(
            requests.iter().any(|request| request.text == text),
            "The AI was not asked to rephrase {text:?}.",
        );
    }

    pub fn assert_proposed_where(&self, matches: impl Fn(&AlternativeRequest) -> bool) {
        let requests = self.requests.lock().unwrap();

        assert!(
            requests.iter().any(matches),
            "No request for an alternative matched the expectation.",
        );
    }

    pub fn assert_never_proposed(&self) {
        let requests = self.requests.lock().unwrap();

        assert!(requests.is_empty(), "The AI was asked to rephrase a text.",);
    }

    pub fn corrections(&self) -> usize {
        self.corrections.lock().unwrap().len()
    }
}

#[async_trait]
impl Corrector for FakeCorrector {
    async fn correct(&self, correction: Correction) -> laravel::Result<serde_json::Value> {
        let answer = next(&self.answers);

        self.corrections.lock().unwrap().push(correction);

        answer
    }

    async fn propose(&self, request: AlternativeRequest) -> laravel::Result<serde_json::Value> {
        let answer = next(&self.proposals);

        self.requests.lock().unwrap().push(request);

        answer
    }
}

/// Take the next scripted answer, repeating the last one once the script runs out.
fn next(queue: &Mutex<VecDeque<Answer>>) -> laravel::Result<serde_json::Value> {
    let mut queue = queue.lock().unwrap();

    let answer = if queue.len() > 1 {
        queue.pop_front()
    } else {
        queue.front().map(|answer| match answer {
            Answer::Structured(value) => Answer::Structured(value.clone()),
            Answer::Failure(message) => Answer::Failure(message.clone()),
        })
    };

    match answer {
        Some(Answer::Structured(value)) => Ok(value),
        Some(Answer::Failure(message)) => Err(laravel::Error::msg(message)),
        None => Err(laravel::Error::msg("The fake corrector has no answer left.")),
    }
}
