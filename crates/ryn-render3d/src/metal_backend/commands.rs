//! The command buffers of one frame (docs/engine/render3d.md, "The command buffers of a frame").

use std::ops::Deref;

use metal::{CommandBuffer, CommandBufferRef, CommandQueueRef};
use objc::{msg_send, sel, sel_impl};

/// Where the passes of a frame up to the scene pass write.
///
/// On most GPUs that is the command buffer of the caller, and [`FrameCommands::cut`] does
/// nothing. With `split`, these passes write to command buffers of their own on the same
/// queue, and the caller's command buffer gets only what comes after
/// [`FrameCommands::finish`]. The caller commits it last, so the order on the queue stays
/// the order of the passes. The fences between the passes stay as they are: a fence works
/// across the command buffers of one queue.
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

    /// Call it after `end_encoding` of each pass whose number of commands grows with the
    /// scene: it commits the command buffer and starts the next one on the same queue.
    /// Without `split` (another GPU) it does nothing. A new pass of this kind must call it. A
    /// pass with a fixed number of commands must not call it: it stays under 1 KB and cannot
    /// reach the end of a chunk from the start of one.
    pub(crate) fn cut(&mut self) {
        if let Some(own) = &self.own {
            own.commit();
            self.own = Some(next_on_queue(own));
        }
    }

    /// Ends the command buffers of their own. After it, the passes write to the caller's.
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
    /// A frame that ends early keeps the order of what it encoded.
    fn drop(&mut self) {
        self.finish();
    }
}

fn next_on_queue(command_buffer: &CommandBufferRef) -> CommandBuffer {
    let queue: &CommandQueueRef = unsafe { msg_send![command_buffer, commandQueue] };
    queue.new_command_buffer().to_owned()
}

/// The command buffers of their own of a frame that [`crate::Renderer::frame_span`] gives.
#[derive(Clone)]
pub struct FrameSpan {
    first: CommandBuffer,
    scene: CommandBuffer,
}

impl FrameSpan {
    /// The GPU time of the whole frame, from its first command buffer to `last`, the
    /// command buffer that the caller gave to [`crate::Renderer::encode_frame`]. Call it
    /// when `last` is complete. `last` can be empty: its end then does not count.
    pub fn gpu_ms(&self, last: &CommandBufferRef) -> f64 {
        let start: f64 = unsafe { msg_send![&*self.first, GPUStartTime] };
        let scene_end: f64 = unsafe { msg_send![&*self.scene, GPUEndTime] };
        let last_end: f64 = unsafe { msg_send![last, GPUEndTime] };
        (scene_end.max(last_end) - start) * 1000.0
    }
}
