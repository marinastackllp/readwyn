//! A Kobo stores a highlight of an EPUB as `<chapter path>#point(/1/4/2/4/38/1:6)`, with steps as
//! in EPUB CFI: `/1` is the root element, `2k` the `k`-th child element, and `2k + 1` the text
//! after it.
//! The offset counts UTF-16 units of that text with entities decoded. A CR LF of the file is one
//! unit.

use std::collections::HashMap;

use crate::booktext::{WalkEvent, walk};

struct Frame {
    children: usize,
    units: usize,
}

/// The character, its canonical position, the steps to its text chunk without the leading `/1`, and
/// its UTF-16 offset in the chunk.
type CharVisitor<'a> = &'a mut dyn FnMut(char, usize, &[usize], usize);

fn chars(html: &str, visit: CharVisitor<'_>) {
    let mut stack = vec![Frame {
        children: 0,
        units: 0,
    }];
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

/// If `end` is true, `position` is the position after the last character.
pub fn point_for(html: &str, position: usize, end: bool) -> Option<String> {
    points_for(html, &[(position, end)]).pop().flatten()
}

pub fn points_for(html: &str, positions: &[(usize, bool)]) -> Vec<Option<String>> {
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
    steps.next()??;
    let steps = steps.collect::<Option<Vec<usize>>>()?;
    Some((steps, offset))
}

#[derive(Default)]
struct StepNode {
    children: HashMap<usize, usize>,
    offsets: HashMap<usize, Vec<usize>>,
}

pub fn position_for_point(html: &str, point: &str) -> Option<usize> {
    positions_for_points(html, &[point]).pop().flatten()
}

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
            // The canonical text can have no space for a blank at the end of the chapter.
            let end = if c.is_whitespace() {
                position
            } else {
                position + 1
            };
            for &i in offsets.get(&(units + c.len_utf16())).into_iter().flatten() {
                if exact[i].is_none() {
                    after[i] = Some(end);
                }
            }
        }
        WalkEvent::Style(_) => {}
    });
    exact.into_iter().zip(after).map(|(e, a)| e.or(a)).collect()
}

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
