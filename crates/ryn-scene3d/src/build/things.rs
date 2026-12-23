use std::ops::Range;

use ryn_library3d::layout;
use ryn_render3d::{BookInstance, Material, Mesh};

use super::{Builder, build};
use crate::Light;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rest {
    Stands,
    Hangs,
}

#[derive(Clone, Debug)]
pub struct Thing {
    pub name: String,
    pub rest: Rest,
    pub parts: Vec<(usize, Range<usize>)>,
}

pub struct Traced {
    pub meshes: Vec<Mesh>,
    pub materials: Vec<Material>,
    pub names: Vec<String>,
    pub things: Vec<Thing>,
}

impl Traced {
    pub fn triangles(&self, thing: &Thing) -> Vec<[[f32; 3]; 3]> {
        let mut out = Vec::new();
        for (mesh, range) in &thing.parts {
            let m = &self.meshes[*mesh];
            for t in m.indices[range.clone()].chunks_exact(3) {
                out.push([0, 1, 2].map(|k| m.positions[t[k] as usize]));
            }
        }
        out
    }
}

pub fn traced(l: &layout::Library3d, books: Vec<BookInstance>, light: Light) -> Traced {
    let b = build(l, books, light, true);
    Traced {
        meshes: b.meshes.list,
        materials: b.mats.list,
        names: b.mats.names,
        things: b.trace.map(|t| t.things).unwrap_or_default(),
    }
}

#[derive(Default)]
pub(super) struct Trace {
    open: Vec<usize>,
    seen: Vec<usize>,
    things: Vec<Thing>,
}

impl Builder<'_> {
    pub(super) fn thing<R>(
        &mut self,
        name: &str,
        rest: Option<Rest>,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        if self.trace.is_none() {
            return f(self);
        }
        self.take_triangles();
        let t = self
            .trace
            .as_mut()
            .expect("this function returned above without a trace");
        let rest = rest
            .or_else(|| t.open.last().map(|&k| t.things[k].rest))
            .unwrap_or(Rest::Stands);
        t.things.push(Thing {
            name: name.to_string(),
            rest,
            parts: Vec::new(),
        });
        t.open.push(t.things.len() - 1);
        let r = f(self);
        self.take_triangles();
        self.trace
            .as_mut()
            .expect("only the end of the build takes the trace away")
            .open
            .pop();
        r
    }

    fn take_triangles(&mut self) {
        let Builder { trace, meshes, .. } = self;
        let Some(t) = trace else {
            return;
        };
        let top = t.open.last().copied();
        for (i, m) in meshes.list.iter().enumerate() {
            if i == t.seen.len() {
                t.seen.push(0);
            }
            let (from, to) = (t.seen[i], m.indices.len());
            if to > from
                && let Some(k) = top
            {
                let parts = &mut t.things[k].parts;
                match parts.last_mut() {
                    Some((mesh, range)) if *mesh == i && range.end == from => range.end = to,
                    _ => parts.push((i, from..to)),
                }
            }
            t.seen[i] = to;
        }
    }
}
