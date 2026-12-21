//! The element that draws the turning sheet of a curl turn.
//!
//! It draws each [`Piece`] of a [`SheetFrame`] as the page picture, scaled so that the
//! piece's columns land where the frame puts them, and clipped to the piece. Light and
//! shade go over each piece; shadows go over what lies under the sheet.

use std::sync::Arc;

use gpui::{
    App, Bounds, ContentMask, Corners, Element, ElementId, GlobalElementId, IntoElement, LayoutId,
    Pixels, RenderImage, Style, Window, fill, linear_color_stop, linear_gradient, point, px,
    relative, size,
};

use ryn_view::reader::curl::{Piece, Shadow, SheetFrame};

pub struct SheetCanvas {
    pub front: Arc<RenderImage>,
    /// The back of the sheet, as it shows when the sheet lies flat left of the hinge.
    pub back: Arc<RenderImage>,
    pub frame: SheetFrame,
    pub hinge: f32,
    pub page_width: f32,
    pub page_height: f32,
    /// True to keep the sheet inside one page (a one-page reader has nothing left of
    /// the hinge).
    pub clip_to_page: bool,
}

impl IntoElement for SheetCanvas {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

enum Item<'a> {
    Shadow(&'a Shadow),
    Piece(&'a Piece),
}

impl SheetCanvas {
    fn paint_shadow(&self, shadow: &Shadow, origin: gpui::Point<Pixels>, window: &mut Window) {
        let hinge = origin.x + px(self.hinge);
        let (left, width) = if shadow.width >= 0.0 {
            (shadow.x, shadow.width)
        } else {
            (shadow.x + shadow.width, -shadow.width)
        };
        if width < 0.5 || shadow.alpha <= 0.0 {
            return;
        }
        let dark = gpui::hsla(0.0, 0.0, 0.0, shadow.alpha);
        let clear = gpui::hsla(0.0, 0.0, 0.0, 0.0);
        let (from, to) = if shadow.width >= 0.0 {
            (dark, clear)
        } else {
            (clear, dark)
        };
        let bounds = Bounds::new(
            point(hinge + px(left), origin.y + px(shadow.y0)),
            size(px(width), px(shadow.y1 - shadow.y0)),
        );
        window.paint_quad(fill(
            bounds,
            linear_gradient(90., linear_color_stop(from, 0.), linear_color_stop(to, 1.)),
        ));
    }

    fn paint_piece(&self, piece: &Piece, origin: gpui::Point<Pixels>, window: &mut Window) {
        let w = self.page_width;
        // The picture column `c` of a sheet column `u`: the back picture is the left page
        // as it lies flat, so its columns run the other way.
        let (image, (ca, xa), (cb, xb)) = if piece.back {
            (
                &self.back,
                (w - piece.u1, piece.x1),
                (w - piece.u0, piece.x0),
            )
        } else {
            (&self.front, (piece.u0, piece.x0), (piece.u1, piece.x1))
        };
        if xb - xa < 0.05 || cb - ca <= 0.0 {
            return;
        }
        let k = (xb - xa) / (cb - ca);
        let hinge = origin.x + px(self.hinge);
        let s = piece.scale;
        let top = origin.y + px(self.page_height / 2.0 * (1.0 - s));
        let picture = Bounds::new(
            point(hinge + px(xa - ca * k), top),
            size(px(w * k), px(self.page_height * s)),
        );
        let band = Bounds::new(
            point(hinge + px(xa), top + px(piece.y0 * s)),
            size(px(xb - xa), px((piece.y1 - piece.y0) * s)),
        );
        window.with_content_mask(Some(ContentMask { bounds: band }), |window| {
            window
                .paint_image(picture, Corners::default(), image.clone(), 0, false)
                .ok();
            if piece.shade > 0.002 {
                window.paint_quad(fill(band, gpui::hsla(0.0, 0.0, 0.0, piece.shade)));
            }
            if piece.gloss > 0.002 {
                window.paint_quad(fill(band, gpui::hsla(0.0, 0.0, 1.0, piece.gloss)));
            }
        });
    }
}

impl Element for SheetCanvas {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = relative(1.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        _cx: &mut App,
    ) {
        let origin = bounds.origin;
        // Lower things first: a shadow goes before the pieces above it.
        let mut items: Vec<(f32, u8, Item)> = self
            .frame
            .shadows
            .iter()
            .map(|s| (s.z, 0, Item::Shadow(s)))
            .chain(self.frame.pieces.iter().map(|p| (p.z, 1, Item::Piece(p))))
            .collect();
        items.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mask = self.clip_to_page.then(|| ContentMask {
            bounds: Bounds::new(
                point(origin.x + px(self.hinge), origin.y - px(self.page_height)),
                size(px(self.page_width), px(self.page_height * 3.0)),
            ),
        });
        window.with_content_mask(mask, |window| {
            for (_, _, item) in &items {
                match item {
                    Item::Shadow(shadow) => self.paint_shadow(shadow, origin, window),
                    Item::Piece(piece) => self.paint_piece(piece, origin, window),
                }
            }
        });
    }
}
