use std::ops::Range;

use ryn_api::LinkTarget;

use super::layout::{Page, PlacedImage, Rect};
use super::picture::LargePicture;

#[derive(Debug, Clone, PartialEq)]
pub struct PageLink {
    pub target: LinkTarget,
    pub text: String,
    pub range: Range<u32>,
    pub rects: Vec<Rect>,
    /// The index in [`Page::images`]. The link of a picture has an empty `range`.
    pub picture: Option<usize>,
    /// If set, `target` is empty.
    pub large: Option<LargePicture>,
}

fn picture_link((index, image): (usize, &PlacedImage)) -> Option<PageLink> {
    let large = image.large();
    let target = match (&image.link, &large) {
        (Some(link), _) => LinkTarget::clone(link),
        (None, Some(_)) => LinkTarget::default(),
        (None, None) => return None,
    };
    Some(PageLink {
        target,
        text: image.link_text(),
        range: image.offset..image.offset,
        rects: vec![image.rect],
        picture: Some(index),
        large,
    })
}

pub fn page_links(page: &Page) -> Vec<PageLink> {
    let mut links: Vec<PageLink> = Vec::new();
    let mut open: Option<(PageLink, usize)> = None;
    let mut images = page.images.iter().enumerate().peekable();
    for (index, line) in page.lines.iter().enumerate() {
        while let Some(image) = images.next_if(|(_, image)| image.rect.y <= line.top) {
            if let Some(picture) = picture_link(image) {
                links.extend(open.take().map(|(link, _)| link));
                links.push(picture);
            }
        }
        for fragment in &line.fragments {
            let Some(target) = &fragment.link else {
                links.extend(open.take().map(|(link, _)| link));
                continue;
            };
            let rect = Rect {
                x: fragment.x,
                y: line.top,
                width: fragment.width,
                height: line.height,
            };
            // A line break takes the space between two words, so the next fragment can start one
            // character later.
            let goes_on = open.as_ref().is_some_and(|(link, _)| {
                link.target == **target
                    && fragment.start >= link.range.end
                    && fragment.start <= link.range.end + 1
            });
            match &mut open {
                Some((link, last)) if goes_on => {
                    if fragment.start > link.range.end {
                        link.text.push(' ');
                    }
                    link.text.push_str(&fragment.text);
                    link.range.end = fragment.end();
                    match link.rects.last_mut() {
                        Some(same) if *last == index => {
                            same.width = fragment.x + fragment.width - same.x;
                        }
                        _ => link.rects.push(rect),
                    }
                    *last = index;
                }
                _ => {
                    links.extend(open.take().map(|(link, _)| link));
                    open = Some((
                        PageLink {
                            target: LinkTarget::clone(target),
                            text: fragment.text.clone(),
                            range: fragment.start..fragment.end(),
                            rects: vec![rect],
                            picture: None,
                            large: None,
                        },
                        index,
                    ));
                }
            }
        }
    }
    links.extend(open.map(|(link, _)| link));
    links.extend(images.filter_map(picture_link));
    links
}

#[cfg(test)]
#[path = "links_tests.rs"]
mod tests;
