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
