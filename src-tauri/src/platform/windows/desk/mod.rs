mod input;
mod kinds;
mod pane;
mod tree;

use crate::platform::Platform;
use crate::ports::capture::TargetId;
use crate::ports::window::{HandPort, WindowPort};
use std::sync::Arc;

pub fn open(
    target: TargetId,
    platform: &Arc<Platform>,
) -> Result<(Box<dyn WindowPort>, Box<dyn HandPort>), String> {
    let tree = tree::Tree::of(target, platform.clone())?;
    let hand = input::Hand::new(tree.window());
    Ok((Box::new(tree), Box::new(hand)))
}
