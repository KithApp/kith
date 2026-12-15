use std::{
    sync::{Mutex, PoisonError, mpsc},
    thread,
    time::{Duration, Instant},
};

use cpal::{
    StreamConfig,
    traits::{DeviceTrait, StreamTrait},
};

use super::{CHANNELS, SAMPLE_RATE, settings};
use crate::{
    calls::devices::{self, Direction},
    soundboard::decode::decode,
};

const RINGTONE: &[u8] = include_bytes!("../../../../../assets/sounds/raw/ringtone.ogg");
const MESSAGE: &[u8] = include_bytes!("../../../../../assets/sounds/raw/message.ogg");
const INVITE: &[u8] = include_bytes!("../../../../../assets/sounds/raw/invite.ogg");
const LONGEST_SECONDS: usize = 20;
const VOLUME: f32 = 0.5;
const QUIET_AFTER_A_SOUND: Duration = Duration::from_secs(3);
const OUTPUT_DELAY: Duration = Duration::from_millis(300);

static LAST: Mutex<Option<Instant>> = Mutex::new(None);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chime {
    Message,
    Invite,
}

impl Chime {
    pub fn play(self) {
        let now = Instant::now();
        let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
        if !is_due(*last, now) {
            return;
        }
        *last = Some(now);
        drop(last);
        let bytes = match self {
            Self::Message => MESSAGE,
            Self::Invite => INVITE,
        };
        thread::spawn(move || {
            let sound = samples(bytes);
            let length = sound.len() / CHANNELS;
            if let Ok(_stream) = play(sound, false) {
                let seconds = length as f64 / f64::from(SAMPLE_RATE);
                thread::sleep(Duration::from_secs_f64(seconds) + OUTPUT_DELAY);
            }
        });
    }
}

fn is_due(last: Option<Instant>, now: Instant) -> bool {
    last.is_none_or(|last| now.duration_since(last) >= QUIET_AFTER_A_SOUND)
}

pub struct Ringtone {
    _playing: mpsc::Sender<()>,
}

impl Ringtone {
    pub fn start() -> Self {
        let (playing, stopped) = mpsc::channel();
        thread::spawn(move || {
            if let Ok(_stream) = play(samples(RINGTONE), true) {
                let _ = stopped.recv();
            }
        });
        Self { _playing: playing }
    }
}

fn play(sound: Vec<i16>, repeats: bool) -> Result<cpal::Stream, cpal::Error> {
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
                if position >= length {
                    frame.fill(0.0);
                    continue;
                }
                let heard = frame_at(&sound, position);
                for (channel, sample) in frame.iter_mut().enumerate() {
                    *sample = heard[channel % CHANNELS] * gain;
                }
                position += step;
                if repeats {
                    position %= length;
                }
            }
        },
        |_| {},
        None,
    )?;
    stream.play()?;
    Ok(stream)
}

fn samples(sound: &[u8]) -> Vec<i16> {
    decode(sound.to_vec(), LONGEST_SECONDS).expect("the bundled sounds are playable")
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
        let sound = samples(RINGTONE);
        let seconds = sound.len() / CHANNELS / SAMPLE_RATE as usize;
        assert!((10..LONGEST_SECONDS).contains(&seconds));
        assert!(sound.iter().any(|sample| sample.unsigned_abs() > 10_000));
        let end = sound.last_chunk::<CHANNELS>().unwrap();
        assert!(end.iter().all(|sample| sample.abs() < SILENCE));
    }

    #[test]
    fn sounds_for_messages_are_short_and_not_played_back_to_back() {
        for sound in [MESSAGE, INVITE] {
            let length = samples(sound).len() / CHANNELS;
            assert!((SAMPLE_RATE as usize..2 * SAMPLE_RATE as usize).contains(&length));
        }
        let now = Instant::now();
        assert!(is_due(None, now));
        assert!(!is_due(Some(now), now + QUIET_AFTER_A_SOUND / 2));
        assert!(is_due(Some(now), now + QUIET_AFTER_A_SOUND));
    }

    #[test]
    fn a_position_between_two_frames_mixes_them_and_wraps_around() {
        let sound = [0, i16::MAX, i16::MAX, 0];
        assert_eq!(frame_at(&sound, 0.5), [0.5, 0.5]);
        assert_eq!(frame_at(&sound, 1.5), [0.5, 0.5]);
        assert_eq!(frame_at(&sound, 1.0), [1.0, 0.0]);
    }
}
