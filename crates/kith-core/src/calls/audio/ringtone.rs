use std::{f32::consts::TAU, sync::mpsc, thread};

use cpal::{
    StreamConfig,
    traits::{DeviceTrait, StreamTrait},
};

use super::settings;
use crate::calls::devices::{self, Direction};

const NOTES: [Note; 4] = [
    Note::new(0.0, 523.25),
    Note::new(0.18, 659.25),
    Note::new(0.36, 783.99),
    Note::new(0.72, 659.25),
];
const PERIOD_SECONDS: f32 = 2.8;
const ATTACK_SECONDS: f32 = 0.008;
const DECAY_PER_SECOND: f32 = 5.0;
const OVERTONE: f32 = 0.25;
const VOLUME: f32 = 0.16;

struct Note {
    start: f32,
    frequency: f32,
}

impl Note {
    const fn new(start: f32, frequency: f32) -> Self {
        Self { start, frequency }
    }

    fn at(&self, seconds: f32) -> f32 {
        let elapsed = seconds - self.start;
        if elapsed < 0.0 {
            return 0.0;
        }
        let envelope = (elapsed / ATTACK_SECONDS).min(1.0) * (-elapsed * DECAY_PER_SECOND).exp();
        let phase = TAU * self.frequency * elapsed;
        envelope * (phase.sin() + OVERTONE * (phase * 2.0).sin())
    }
}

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
    let device = devices::find(
        Direction::Output,
        devices::chosen(Direction::Output).as_deref(),
    )
    .ok_or(cpal::ErrorKind::DeviceNotAvailable)?;
    let config: StreamConfig = device.default_output_config()?.into();
    let channels = usize::from(config.channels);
    let period = (config.sample_rate as f32 * PERIOD_SECONDS) as u32;
    let sample_rate = config.sample_rate as f32;
    let mut position = 0;
    let stream = device.build_output_stream(
        config,
        move |samples: &mut [f32], _| {
            let gain = settings::output_gain();
            for frame in samples.chunks_mut(channels) {
                frame.fill(sample(position as f32 / sample_rate) * gain);
                position = (position + 1) % period;
            }
        },
        |_| {},
        None,
    )?;
    stream.play()?;
    Ok(stream)
}

fn sample(seconds: f32) -> f32 {
    VOLUME * NOTES.iter().map(|note| note.at(seconds)).sum::<f32>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    #[test]
    fn the_ringtone_is_heard_and_fades_out_before_it_repeats() {
        let samples: Vec<f32> = (0..(RATE * PERIOD_SECONDS) as u32)
            .map(|position| sample(position as f32 / RATE))
            .collect();
        let peak = samples
            .iter()
            .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
        assert!((0.1..0.5).contains(&peak));
        assert!(samples[0].abs() < 0.001);
        assert!(samples.last().unwrap().abs() < 0.001);
    }
}
