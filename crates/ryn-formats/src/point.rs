//! Kobo positions in EPUB (not KEPUB) chapters.
//!
//! For an EPUB, a Kobo stores a highlight's start and end as
//! `<chapter path>#point(<steps>:<offset>)`, for example
//! `epub/text/endnotes-2.xhtml#point(/1/4/2/4/38/1:6)` (Adobe's reading system writes
//! this form). The steps go down the document as in EPUB CFI: the first step `/1` is the
//! root element (`html`); after it, an even step `2k` is the `k`-th child element, and an
//! odd step `2k + 1` is the text after the `k`-th child element (`/1` is the text before
//! the first child element). The offset counts UTF-16 units in that text, as the file
//! has it with entities decoded. A CR LF of the file counts as one UTF-16 unit, as for a
//! KEPUB (the walk of `crate::booktext`); a CR from a character reference (`&#13;`) stays.
//!
//! The functions here convert between such a point and a position in the chapter's
//! canonical text (see [`crate::ChapterText`]). A book names one chapter in many
//! highlights, so [`points_for`] and [`positions_for_points`] convert all the points of
//! one chapter in one walk: the work stays linear in the size of the chapter and the
//! number of points (docs/security.md).

use std::collections::HashMap;

use crate::booktext::{WalkEvent, walk};

struct Frame {
    children: usize,
    /// The UTF-16 units of the current text chunk so far.
    units: usize,
}

/// What [`chars`] reports for each character: the character, its canonical position, the
/// steps to its text chunk (without the leading `/1`; they end with the odd step of the
/// chunk), and its UTF-16 offset in the chunk.
type CharVisitor<'a> = &'a mut dyn FnMut(char, usize, &[usize], usize);

/// Calls `visit` for every character of the body (see [`CharVisitor`]).
///
/// The steps follow the elements as they open and close. A character then costs the
/// same at any depth: a copy of the whole path for each character takes the depth times
/// the characters, and a chapter of deep nesting and much text then never ends
/// (docs/security.md).
fn chars(html: &str, visit: CharVisitor<'_>) {
    // The document frame holds the root element.
    let mut stack = vec![Frame {
        children: 0,
        units: 0,
    }];
    // The steps of the open elements below the root element: the step of each frame
    // after the first two. The root element is the document's first child; its own step
    // is the leading `/1`, so the path starts below it.
    let mut steps: Vec<usize> = Vec::new();
    walk(html, &mut |event| match event {
        WalkEvent::Open { .. } => {
            let parent = stack.last_mut().expect("the document frame stays");
            parent.children += 1;
            parent.units = 0;
            let step = 2 * parent.children;
            stack.push(Frame {
                children: 0,
                units: 0,
            });
            if stack.len() > 2 {
                steps.push(step);
            }
        }
        WalkEvent::Close { .. } => {
            if stack.len() > 1 {
                if stack.len() > 2 {
                    steps.pop();
                }
                stack.pop();
            }
            if let Some(parent) = stack.last_mut() {
                parent.units = 0;
            }
        }
        WalkEvent::Char { c, position } => {
            let Some(frame) = stack.last() else { return };
            let (units, chunk) = (frame.units, 2 * frame.children + 1);
            steps.push(chunk);
            visit(c, position, &steps, units);
            steps.pop();
            if let Some(frame) = stack.last_mut() {
                frame.units += c.len_utf16();
            }
        }
        WalkEvent::Style(_) => {}
    });
}

fn format_point(steps: &[usize], units: usize) -> String {
    let mut out = String::from("/1");
    for step in steps {
        out.push_str(&format!("/{step}"));
    }
    out.push_str(&format!(":{units}"));
    out
}

/// The point (`/1/4/...:offset`) of a canonical-text position of a chapter. For a start,
/// `position` is the first character; for an end (`end` true), the position after the
/// last character.
pub fn point_for(html: &str, position: usize, end: bool) -> Option<String> {
    points_for(html, &[(position, end)]).pop().flatten()
}

/// The point of each of `positions` in a chapter, in one walk of the chapter: for each
/// pair of a canonical-text position and `end`, what [`point_for`] gives.
pub fn points_for(html: &str, positions: &[(usize, bool)]) -> Vec<Option<String>> {
    // The positions of the characters that give a point, with the requests of each.
    let mut wanted: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, &(position, end)) in positions.iter().enumerate() {
        let target = if end {
            position.checked_sub(1)
        } else {
            Some(position)
        };
        if let Some(target) = target {
            wanted.entry(target).or_default().push(i);
        }
    }
    let mut found = vec![None; positions.len()];
    chars(html, &mut |c, at, steps, units| {
        if c.is_whitespace() {
            return;
        }
        // The first character at the position gives the point.
        let Some(requests) = wanted.remove(&at) else {
            return;
        };
        for i in requests {
            let end = positions.get(i).is_some_and(|&(_, end)| end);
            let units = if end { units + c.len_utf16() } else { units };
            if let Some(slot) = found.get_mut(i) {
                *slot = Some(format_point(steps, units));
            }
        }
    });
    found
}

/// Reads `/1/4/2:10` into its steps after `/1`, and the offset.
fn parse_point(point: &str) -> Option<(Vec<usize>, usize)> {
    let point = point.trim();
    let point = point
        .strip_prefix("point(")
        .and_then(|p| p.strip_suffix(')'))
        .unwrap_or(point);
    let (path, offset) = point.rsplit_once(':')?;
    let offset = offset.trim().parse().ok()?;
    let mut steps = path
        .split('/')
        .filter(|s| !s.is_empty())
        .map(|s| s.split('[').next().unwrap_or(s).parse::<usize>().ok());
    // The leading step names the root element.
    steps.next()??;
    let steps = steps.collect::<Option<Vec<usize>>>()?;
    Some((steps, offset))
}

/// A node of the tree of the steps of the points that [`positions_for_points`] looks for.
/// Node 0 is the root element.
#[derive(Default)]
struct StepNode {
    /// The node of each step below this one.
    children: HashMap<usize, usize>,
    /// For a text chunk: the requests of each offset in it.
    offsets: HashMap<usize, Vec<usize>>,
}

/// The canonical-text position of a point in a chapter, or `None` if the chapter has no
/// such text position. A point after the last character of a text chunk gives the
/// position after that character.
pub fn position_for_point(html: &str, point: &str) -> Option<usize> {
    positions_for_points(html, &[point]).pop().flatten()
}

/// The canonical-text position of each of `points` in a chapter (see
/// [`position_for_point`]), in one walk of the chapter.
///
/// The steps of the points make a tree. Each open element finds its node from the node of
/// its parent, and each character looks up its offset in the node of its text chunk, so
/// a character costs the same at any depth and for any number of points.
pub fn positions_for_points(html: &str, points: &[&str]) -> Vec<Option<usize>> {
    let mut nodes = vec![StepNode::default()];
    for (i, point) in points.iter().enumerate() {
        let Some((steps, offset)) = parse_point(point) else {
            continue;
        };
        let mut node = 0;
        for step in steps {
            let next = nodes.len();
            node = *nodes[node].children.entry(step).or_insert(next);
            if node == next {
                nodes.push(StepNode::default());
            }
        }
        nodes[node].offsets.entry(offset).or_default().push(i);
    }
    let mut exact: Vec<Option<usize>> = vec![None; points.len()];
    let mut after: Vec<Option<usize>> = vec![None; points.len()];
    // The children and the units of each open element, as in `chars`, with the node of
    // the element in the tree: `None` if no point goes through it. The document frame and
    // the root element are node 0: the steps start below the root element.
    let mut stack: Vec<(Frame, Option<usize>)> = vec![(
        Frame {
            children: 0,
            units: 0,
        },
        Some(0),
    )];
    walk(html, &mut |event| match event {
        WalkEvent::Open { .. } => {
            let depth = stack.len();
            let Some((parent, parent_node)) = stack.last_mut() else {
                return;
            };
            parent.children += 1;
            parent.units = 0;
            let step = 2 * parent.children;
            let node = if depth == 1 {
                Some(0)
            } else {
                parent_node.and_then(|n| nodes[n].children.get(&step).copied())
            };
            stack.push((
                Frame {
                    children: 0,
                    units: 0,
                },
                node,
            ));
        }
        WalkEvent::Close { .. } => {
            if stack.len() > 1 {
                stack.pop();
            }
            if let Some((parent, _)) = stack.last_mut() {
                parent.units = 0;
            }
        }
        WalkEvent::Char { c, position } => {
            let Some((frame, node)) = stack.last_mut() else {
                return;
            };
            let units = frame.units;
            frame.units += c.len_utf16();
            let chunk = 2 * frame.children + 1;
            let Some(chunk) = node.and_then(|n| nodes[n].children.get(&chunk).copied()) else {
                return;
            };
            let offsets = &nodes[chunk].offsets;
            for &i in offsets.get(&units).into_iter().flatten() {
                if exact[i].is_none() {
                    exact[i] = Some(position);
                }
            }
            if !c.is_whitespace() {
                for &i in offsets.get(&(units + c.len_utf16())).into_iter().flatten() {
                    if exact[i].is_none() {
                        after[i] = Some(position + 1);
                    }
                }
            }
        }
        WalkEvent::Style(_) => {}
    });
    exact.into_iter().zip(after).map(|(e, a)| e.or(a)).collect()
}

/// The chapter path and the point of a Kobo EPUB container path, for example
/// `OEBPS/ch1.xhtml#point(/1/4/2:3)`.
pub fn split_container_path(path: &str) -> Option<(&str, &str)> {
    let (file, point) = path.split_once("#point(")?;
    Some((file, point.strip_suffix(')').unwrap_or(point)))
}

#[cfg(test)]
#[path = "point_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "point_many_points_in_one_walk_tests.rs"]
mod many_points_in_one_walk_tests;
