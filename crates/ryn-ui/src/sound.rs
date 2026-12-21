//! The output device of the sounds of the app: the cues of the 3D library
//! (`library3d::cues`) and the music of year in review (`stats::music`).

/// Opens the default output device, and plays what `fill` writes: frames of `channels`
/// samples. Gives the stream and the rate of the device. `None` if no device opens (a VM
/// without a sound card): the sound is then silent. The stream plays until it drops.
pub(crate) fn output(
    mut fill: impl FnMut(&mut [f32], usize) + Send + 'static,
) -> Option<(cpal::Stream, u32)> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let device = cpal::default_host().default_output_device()?;
    let supported = device.default_output_config().ok()?;
    let rate = supported.sample_rate();
    let config: cpal::StreamConfig = supported.into();
    let channels = config.channels as usize;
    let stream = device
        .build_output_stream(
            config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| fill(data, channels),
            |_err| {},
            None,
        )
        .ok()?;
    stream.play().ok()?;
    Some((stream, rate))
}
