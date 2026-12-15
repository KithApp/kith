use std::{sync::mpsc, thread};

use cpal::{
    StreamConfig,
    traits::{DeviceTrait, StreamTrait},
};

use super::{CHANNELS, SAMPLE_RATE, settings};
use crate::{
    calls::devices::{self, Direction},
    soundboard::decode::decode,
};

const SOUND: &[u8] = include_bytes!("../../../../../assets/sounds/raw/ringtone.ogg");
const LONGEST_SECONDS: usize = 20;
const VOLUME: f32 = 0.5;

pub struct Ringtone {
    _playing: mpsc::Sender<()>,
}

impl Ringtone {
    pub fn start() -> Self {
        let (playing, stopped) = mpsc::channel();
        thread::spawn(move || {
            if let Ok(_stream) = play() {
                let _ = stopped.recv();
            }
        });
        Self { _playing: playing }
    }
}

fn play() -> Result<cpal::Stream, cpal::Error> {
    let sound = sound();
    let device = devices::find(
        Direction::Output,
        devices::chosen(Direction::Output).as_deref(),
    )
    .ok_or(cpal::ErrorKind::DeviceNotAvailable)?;
    let config: StreamConfig = device.default_output_config()?.into();
    let channels = usize::from(config.channels);
    let step = f64::from(SAMPLE_RATE) / f64::from(config.sample_rate);
    let length = (sound.len() / CHANNELS) as f64;
    let mut position = 0.0;
    let stream = device.build_output_stream(
        config,
        move |samples: &mut [f32], _| {
            let gain = VOLUME * settings::output_gain();
            for frame in samples.chunks_mut(channels) {
                let heard = frame_at(&sound, position);
                for (channel, sample) in frame.iter_mut().enumerate() {
                    *sample = heard[channel % CHANNELS] * gain;
                }
                position = (position + step) % length;
            }
        },
        |_| {},
        None,
    )?;
    stream.play()?;
    Ok(stream)
}

fn sound() -> Vec<i16> {
    decode(SOUND.to_vec(), LONGEST_SECONDS).expect("the bundled ringtone is a playable sound")
}

fn frame_at(sound: &[i16], position: f64) -> [f32; CHANNELS] {
    let (frames, _) = sound.as_chunks::<CHANNELS>();
    let before = frames[position as usize % frames.len()];
    let after = frames[(position as usize + 1) % frames.len()];
    let share = position.fract() as f32;
    std::array::from_fn(|channel| {
        let (from, to) = (f32::from(before[channel]), f32::from(after[channel]));
        (from + (to - from) * share) / f32::from(i16::MAX)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SILENCE: i16 = 300;

    #[test]
    fn the_ringtone_is_heard_and_fades_out_before_it_repeats() {
        let sound = sound();
        let seconds = sound.len() / CHANNELS / SAMPLE_RATE as usize;
        assert!((10..LONGEST_SECONDS).contains(&seconds));
        assert!(sound.iter().any(|sample| sample.unsigned_abs() > 10_000));
        let end = sound.last_chunk::<CHANNELS>().unwrap();
        assert!(end.iter().all(|sample| sample.abs() < SILENCE));
    }

    #[test]
    fn a_position_between_two_frames_mixes_them_and_wraps_around() {
        let sound = [0, i16::MAX, i16::MAX, 0];
        assert_eq!(frame_at(&sound, 0.5), [0.5, 0.5]);
        assert_eq!(frame_at(&sound, 1.5), [0.5, 0.5]);
        assert_eq!(frame_at(&sound, 1.0), [1.0, 0.0]);
    }
}
