use super::*;
use gpui::VisualTestContext;
use gpui::accesskit::Role;

pub fn click(vcx: &mut VisualTestContext, role: Role, name: &str) {
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let nodes = tree(vcx);
    let mut found: Vec<_> = nodes
        .iter()
        .filter(|(_, node)| node.role() == role)
        .collect();
    found.retain(|(_, node)| super::name(&nodes, node).starts_with(name));
    found.sort_by_key(|(_, node)| super::name(&nodes, node) != name);
    let found = found.first().map(|(id, _)| **id);
    let id = found.unwrap_or_else(|| panic!("{name}: {:?}", names_of_role(vcx, role)));
    a11y_click(vcx, id);
}
