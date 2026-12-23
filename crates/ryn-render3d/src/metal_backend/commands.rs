use std::ops::Deref;

use metal::{CommandBuffer, CommandBufferRef, CommandQueueRef};
use objc::{msg_send, sel, sel_impl};

/// With `split`, the passes before [`FrameCommands::finish`] write to command buffers of their own
/// on the same queue.
/// The caller commits its own buffer last, so the order of the passes stays.
pub(crate) struct FrameCommands<'a> {
    last: &'a CommandBufferRef,
    own: Option<CommandBuffer>,
    first: Option<CommandBuffer>,
}

impl<'a> FrameCommands<'a> {
    pub(crate) fn new(last: &'a CommandBufferRef, split: bool) -> Self {
        let own = split.then(|| next_on_queue(last));
        FrameCommands {
            last,
            first: own.clone(),
            own,
        }
    }

    /// Call it after `end_encoding` of each pass whose number of commands grows with the scene.
    /// A pass with a fixed number of commands must not call it: it stays under 1 KB.
    pub(crate) fn cut(&mut self) {
        if let Some(own) = &self.own {
            own.commit();
            self.own = Some(next_on_queue(own));
        }
    }

    pub(crate) fn finish(&mut self) -> Option<FrameSpan> {
        let scene = self.own.take()?;
        scene.commit();
        Some(FrameSpan {
            first: self.first.take()?,
            scene,
        })
    }
}

impl Deref for FrameCommands<'_> {
    type Target = CommandBufferRef;

    fn deref(&self) -> &CommandBufferRef {
        self.own.as_deref().unwrap_or(self.last)
    }
}

impl Drop for FrameCommands<'_> {
    fn drop(&mut self) {
        self.finish();
    }
}

fn next_on_queue(command_buffer: &CommandBufferRef) -> CommandBuffer {
    let queue: &CommandQueueRef = unsafe { msg_send![command_buffer, commandQueue] };
    queue.new_command_buffer().to_owned()
}

#[derive(Clone)]
pub struct FrameSpan {
    first: CommandBuffer,
    scene: CommandBuffer,
}

impl FrameSpan {
    /// Call it when `last` is complete. `last` can be empty.
    pub fn gpu_ms(&self, last: &CommandBufferRef) -> f64 {
        let start: f64 = unsafe { msg_send![&*self.first, GPUStartTime] };
        let scene_end: f64 = unsafe { msg_send![&*self.scene, GPUEndTime] };
        let last_end: f64 = unsafe { msg_send![last, GPUEndTime] };
        (scene_end.max(last_end) - start) * 1000.0
    }
}
