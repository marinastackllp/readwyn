use futures::channel::oneshot;
use gpui::Context;
use ryn_text::text;

use crate::window::LibraryWindow;

pub(crate) fn when_answered<V: 'static, T: 'static>(
    answer: oneshot::Receiver<gpui::Result<Option<T>>>,
    cx: &mut Context<V>,
    done: impl FnOnce(&mut V, Result<T, &'static str>, &mut Context<V>) + 'static,
) {
    cx.spawn(async move |this, cx| {
        let chosen = match answer.await {
            Ok(Ok(Some(chosen))) => Ok(chosen),
            Ok(Ok(None)) | Err(oneshot::Canceled) => return,
            Ok(Err(_)) => Err(text!("window-chooser-failed")),
        };
        let _ = this.update(cx, |view, cx| done(view, chosen, cx));
    })
    .detach();
}

impl LibraryWindow {
    pub(crate) fn when_chosen<T: 'static>(
        &mut self,
        answer: oneshot::Receiver<gpui::Result<Option<T>>>,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        when_answered(answer, cx, |view, chosen, cx| match chosen {
            Ok(chosen) => then(view, chosen, cx),
            Err(message) => view.error(message, cx),
        });
    }
}
