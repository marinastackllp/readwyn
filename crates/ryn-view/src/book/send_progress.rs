use ryn_api::{BookDetail, ServiceProgressSent, Timestamp, progress_percent};

use super::state::BookTarget;
use crate::format::day_and_month;
use crate::state::ViewState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendProgressItem {
    pub service: String,
    pub label: String,
    pub line: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendProgressAsk {
    pub target: BookTarget,
    pub service: String,
    pub name: String,
    pub title: String,
    pub percent: u8,
    pub last_sent: Option<ServiceProgressSent>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendProgressRequest {
    pub target: BookTarget,
    pub service: String,
    pub name: String,
}

impl ViewState {
    pub fn book_progress_items(&self, detail: &BookDetail) -> Vec<SendProgressItem> {
        let now = Timestamp::now();
        let percent = progress_percent(detail.row.percent_read.unwrap_or(0.0));
        self.sync
            .services
            .iter()
            .filter(|s| s.connected)
            .map(|service| {
                let progress = detail
                    .service_progress
                    .iter()
                    .find(|p| p.service == service.id);
                let enabled = progress.is_some_and(|p| p.currently_reading);
                let last_sent = progress.and_then(|p| p.last_sent);
                let line = match (enabled, last_sent) {
                    (false, _) => ryn_text::text!(
                        "book-send-progress-sync-first",
                        service = service.name.as_str()
                    ),
                    (true, Some(sent)) => ryn_text::text!(
                        "book-send-progress-line",
                        percent = percent,
                        last = sent.percent,
                        date = day_and_month(sent.at, now)
                    ),
                    (true, None) => {
                        ryn_text::text!("book-send-progress-never", percent = percent)
                    }
                };
                SendProgressItem {
                    service: service.id.clone(),
                    label: ryn_text::text!("book-send-progress", service = service.name.as_str()),
                    line,
                    enabled,
                }
            })
            .collect()
    }

    pub fn ask_send_progress(&mut self, service: &str) -> bool {
        let Some(detail) = self.book.detail.as_ref() else {
            return false;
        };
        let Some(target) = self.book_target() else {
            return false;
        };
        let Some(info) = self
            .sync
            .services
            .iter()
            .find(|s| s.id == service && s.connected)
        else {
            return false;
        };
        let progress = detail
            .service_progress
            .iter()
            .find(|p| p.service == service);
        if !progress.is_some_and(|p| p.currently_reading) {
            return false;
        }
        self.book.send_progress = Some(SendProgressAsk {
            target,
            service: service.to_owned(),
            name: info.name.clone(),
            title: detail.row.title.clone(),
            percent: progress_percent(detail.row.percent_read.unwrap_or(0.0)),
            last_sent: progress.and_then(|p| p.last_sent),
        });
        true
    }

    pub fn cancel_send_progress(&mut self) {
        self.book.send_progress = None;
    }

    pub fn send_progress_alert(&self) -> Option<(String, String, String)> {
        let ask = self.book.send_progress.as_ref()?;
        let title = ryn_text::text!("book-send-progress-title", service = ask.name.as_str());
        let text = match ask.last_sent {
            Some(sent) => ryn_text::text!(
                "book-send-progress-text",
                percent = ask.percent,
                title = ask.title.as_str(),
                last = sent.percent,
                date = day_and_month(sent.at, Timestamp::now()),
                service = ask.name.as_str()
            ),
            None => ryn_text::text!(
                "book-send-progress-text-first",
                percent = ask.percent,
                title = ask.title.as_str(),
                service = ask.name.as_str()
            ),
        };
        let button = ryn_text::text!("book-send-progress-button", percent = ask.percent);
        Some((title, text, button))
    }

    pub fn send_progress_request(&mut self) -> Option<SendProgressRequest> {
        let ask = self.book.send_progress.take()?;
        Some(SendProgressRequest {
            target: ask.target,
            service: ask.service,
            name: ask.name,
        })
    }

    pub fn apply_progress_sent(
        &mut self,
        request: &SendProgressRequest,
        sent: ServiceProgressSent,
    ) {
        self.notices.info(ryn_text::text!(
            "book-progress-sent",
            percent = sent.percent,
            service = request.name.as_str()
        ));
        if self.book_target().as_ref() != Some(&request.target) {
            return;
        }
        if let Some(detail) = self.book.detail.as_mut()
            && let Some(progress) = detail
                .service_progress
                .iter_mut()
                .find(|p| p.service == request.service)
        {
            progress.last_sent = Some(sent);
        }
    }
}

#[cfg(test)]
#[path = "send_progress_tests.rs"]
mod tests;
