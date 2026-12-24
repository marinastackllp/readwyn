use gpui::ClipboardEntry;
use ryn_api::{CoverSource, SpineSource};
use ryn_text::text;

use crate::start_folder::{Chooser, chooser_start_folder, folder_of};
use crate::window::prelude::*;

impl LibraryWindow {
    pub fn choose_cover(&mut self, cx: &mut Context<Self>) {
        self.choose_image(cx, |view, file, cx| {
            view.load_cover(CoverSource::File(file), None, cx)
        });
    }

    pub fn paste_cover(&mut self, cx: &mut Context<Self>) {
        if let Some(bytes) = self.pasted_image(cx) {
            self.load_cover(CoverSource::Pasted(bytes), None, cx);
        }
    }

    pub fn choose_spine(&mut self, cx: &mut Context<Self>) {
        self.choose_image(cx, |view, file, cx| {
            view.load_spine(SpineSource::File(file), cx)
        });
    }

    pub fn paste_spine(&mut self, cx: &mut Context<Self>) {
        if let Some(bytes) = self.pasted_image(cx) {
            self.load_spine(SpineSource::Pasted(bytes), cx);
        }
    }

    fn choose_image(
        &mut self,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, PathBuf, &mut Context<Self>) + 'static,
    ) {
        let Some(sheet) = self.edit.as_ref().map(|edit| edit.focus.clone()) else {
            return;
        };
        self.desk.menu = None;
        let folder = chooser_start_folder(Chooser::Images, self.desk.images_folder.as_deref());
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(text!("edit-choose-prompt").into()),
            directory: Some(folder),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut files))) = paths.await else {
                return;
            };
            let folder = folder_of(&files);
            let Some(file) = files.pop() else { return };
            let _ = this.update(cx, |view, cx| {
                view.desk.images_folder = folder;
                if view.edit_that_asked(&sheet).is_some() {
                    then(view, file, cx);
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn pasted_image(&mut self, cx: &mut Context<Self>) -> Option<Vec<u8>> {
        let image = cx.read_from_clipboard().and_then(|item| {
            item.entries().iter().find_map(|entry| match entry {
                ClipboardEntry::Image(image) => Some(image.bytes().to_vec()),
                _ => None,
            })
        });
        if image.is_none() {
            self.desk.menu = None;
            self.info(text!("edit-clipboard-no-image"), cx);
        }
        image
    }
}
