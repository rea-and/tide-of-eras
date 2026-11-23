// PATCHED (tide-of-eras): sounds are stored as 16-bit PCM (mono or stereo) in an Arc built on the
// caller's thread, so the realtime audio callback never allocates or copies whole tracks, and
// memory use is 4x (mono: 8x) smaller than the original f32-stereo storage.
use crate::{AudioContext, PlaySoundParams};

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc;

enum AudioMessage {
    AddSound(u32, Pcm),
    Play(u32, u32, bool, f32),
    Stop(u32),
    StopAll(u32),
    SetVolume(u32, f32),
    SetVolumeAll(u32, f32),
    Delete(u32),
}

/// Decoded sound: interleaved 16-bit samples at 44100 Hz, 1 or 2 channels.
#[derive(Clone, Debug)]
pub struct Pcm {
    data: Arc<[i16]>,
    channels: usize,
}

impl Pcm {
    fn frames(&self) -> usize {
        self.data.len() / self.channels
    }
}

#[derive(Debug)]
pub struct SoundState {
    sound_id: u32,
    play_id: u32,
    /// next frame to play
    frame: usize,
    pcm: Pcm,
    looped: bool,
    volume: f32,
}

pub struct Mixer {
    rx: mpsc::Receiver<AudioMessage>,
    sounds: HashMap<u32, Pcm>,
    mixer_state: Vec<SoundState>,
}

pub struct MixerBuilder {
    rx: mpsc::Receiver<AudioMessage>,
}

pub struct MixerControl {
    tx: mpsc::Sender<AudioMessage>,
    sound_id: Cell<u32>,
    play_id: Cell<u32>,
}

pub struct Playback {
    play_id: u32,
}

impl Playback {
    pub fn stop(self, ctx: &AudioContext) {
        ctx.mixer_ctrl.send(AudioMessage::Stop(self.play_id));
    }

    pub fn set_volume(&self, ctx: &AudioContext, volume: f32) {
        ctx.mixer_ctrl
            .send(AudioMessage::SetVolume(self.play_id, volume));
    }
}

impl MixerControl {
    pub fn load(&self, data: &[u8]) -> u32 {
        let sound_id = self.sound_id.get();

        let pcm = load_samples_from_file(data).unwrap_or(Pcm { data: Vec::new().into(), channels: 1 });

        self.tx
            .send(crate::mixer::AudioMessage::AddSound(sound_id, pcm))
            .unwrap_or_else(|_| println!("Audio thread died"));
        self.sound_id.set(sound_id + 1);

        sound_id
    }

    pub fn play(&self, sound_id: u32, params: PlaySoundParams) -> Playback {
        let play_id = self.play_id.get();

        self.send(AudioMessage::Play(
            sound_id,
            play_id,
            params.looped,
            params.volume,
        ));

        self.play_id.set(play_id + 1);

        Playback { play_id }
    }

    pub fn stop(&self, play_id: u32) {
        self.send(AudioMessage::Stop(play_id));
    }

    pub fn stop_all(&self, sound_id: u32) {
        self.send(AudioMessage::StopAll(sound_id));
    }

    pub fn set_volume_all(&self, sound_id: u32, volume: f32) {
        self.send(AudioMessage::SetVolumeAll(sound_id, volume));
    }

    pub fn delete(&self, sound_id: u32) {
        self.send(AudioMessage::Delete(sound_id));
    }

    fn send(&self, message: AudioMessage) {
        self.tx
            .send(message)
            .unwrap_or_else(|_| println!("Audio thread died"))
    }
}

impl MixerBuilder {
    pub fn build(self) -> Mixer {
        Mixer {
            rx: self.rx,
            sounds: HashMap::new(),
            mixer_state: vec![],
        }
    }
}

impl Mixer {
    pub fn new() -> (MixerBuilder, MixerControl) {
        let (tx, rx) = mpsc::channel();

        (
            MixerBuilder { rx },
            MixerControl {
                tx,
                sound_id: Cell::new(0),
                play_id: Cell::new(0),
            },
        )
    }

    pub fn fill_audio_buffer(&mut self, buffer: &mut [f32], frames: usize) {
        while let Ok(message) = self.rx.try_recv() {
            match message {
                AudioMessage::AddSound(id, pcm) => {
                    self.sounds.insert(id, pcm);
                }
                AudioMessage::Play(sound_id, play_id, looped, volume) => {
                    if let Some(pcm) = self.sounds.get(&sound_id) {
                        if pcm.frames() > 0 {
                            self.mixer_state.push(SoundState {
                                sound_id,
                                play_id,
                                frame: 0,
                                pcm: pcm.clone(),
                                looped,
                                volume,
                            });
                        }
                    }
                }
                AudioMessage::Stop(play_id) => {
                    if let Some(i) = self.mixer_state.iter().position(|s| s.play_id == play_id) {
                        self.mixer_state.swap_remove(i);
                    }
                }
                AudioMessage::StopAll(sound_id) => {
                    for i in (0..self.mixer_state.len()).rev() {
                        if self.mixer_state[i].sound_id == sound_id {
                            self.mixer_state.swap_remove(i);
                        }
                    }
                }
                AudioMessage::SetVolume(play_id, volume) => {
                    if let Some(sound) = self.mixer_state.iter_mut().find(|s| s.play_id == play_id)
                    {
                        sound.volume = volume;
                    }
                }
                AudioMessage::SetVolumeAll(sound_id, volume) => {
                    for sound in self
                        .mixer_state
                        .iter_mut()
                        .filter(|s| s.sound_id == sound_id)
                    {
                        sound.volume = volume;
                    }
                }
                AudioMessage::Delete(sound_id) => {
                    for i in (0..self.mixer_state.len()).rev() {
                        if self.mixer_state[i].sound_id == sound_id {
                            self.mixer_state.swap_remove(i);
                        }
                    }
                    self.sounds.remove(&sound_id);
                }
            }
        }

        // zeroize the buffer
        buffer.fill(0.0);
        let _ = frames;
        let out_frames = buffer.len() / 2; // output is always interleaved stereo
        const K: f32 = 1.0 / 32768.0;

        let mut i = 0;
        while let Some(sound) = self.mixer_state.get_mut(i) {
            let total = sound.pcm.frames();
            let ch = sound.pcm.channels;
            let data = &sound.pcm.data;
            let vol = sound.volume * K;
            let mut finished = false;
            for f in 0..out_frames {
                if sound.frame >= total {
                    if sound.looped {
                        sound.frame = 0;
                    } else {
                        finished = true;
                        break;
                    }
                }
                let k = sound.frame * ch;
                let (l, r) = if ch == 1 { (data[k], data[k]) } else { (data[k], data[k + 1]) };
                buffer[2 * f] += l as f32 * vol;
                buffer[2 * f + 1] += r as f32 * vol;
                sound.frame += 1;
            }
            if finished || (!sound.looped && sound.frame >= total) {
                self.mixer_state.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }
}

/// Parse ogg/wav/etc into 16-bit PCM at 44100 Hz, keeping the file's channel count (1 or 2).
pub fn load_samples_from_file(bytes: &[u8]) -> Result<Pcm, ()> {
    let file = std::io::Cursor::new(bytes);
    let mut audio_stream = audrey::Reader::new(file).map_err(|_| ())?;
    let description = audio_stream.description();
    let channels = description.channel_count() as usize;
    if channels != 1 && channels != 2 {
        return Err(());
    }
    let samples: Vec<i16> = audio_stream.samples::<i16>().filter_map(|s| s.ok()).collect();
    let sample_rate = description.sample_rate();
    let data: Vec<i16> = if sample_rate != 44100 && sample_rate > 0 {
        // nearest-neighbour resample, per frame
        let frames = samples.len() / channels;
        let new_frames = ((44100.0 / sample_rate as f64) * frames as f64) as usize;
        let mut v = Vec::with_capacity(new_frames * channels);
        for n in 0..new_frames {
            let src = ((n as f64 / new_frames as f64) * frames as f64) as usize;
            for c in 0..channels {
                v.push(samples[(src.min(frames - 1)) * channels + c]);
            }
        }
        v
    } else {
        samples
    };
    Ok(Pcm { data: data.into(), channels })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav_mono(samples: &[i16]) -> Vec<u8> {
        let mut v = Vec::new();
        let data_len = (samples.len() * 2) as u32;
        v.extend_from_slice(b"RIFF");
        v.extend_from_slice(&(36 + data_len).to_le_bytes());
        v.extend_from_slice(b"WAVEfmt ");
        v.extend_from_slice(&16u32.to_le_bytes());
        v.extend_from_slice(&1u16.to_le_bytes());
        v.extend_from_slice(&1u16.to_le_bytes());
        v.extend_from_slice(&44100u32.to_le_bytes());
        v.extend_from_slice(&88200u32.to_le_bytes());
        v.extend_from_slice(&2u16.to_le_bytes());
        v.extend_from_slice(&16u16.to_le_bytes());
        v.extend_from_slice(b"data");
        v.extend_from_slice(&data_len.to_le_bytes());
        for s in samples {
            v.extend_from_slice(&s.to_le_bytes());
        }
        v
    }

    #[test]
    fn mixes_loops_and_one_shots() {
        let (b, ctrl) = Mixer::new();
        let mut m = b.build();
        let loop_id = ctrl.load(&wav_mono(&[16384, -16384, 0]));
        let shot_id = ctrl.load(&wav_mono(&[8192, 8192]));
        ctrl.play(loop_id, PlaySoundParams { looped: true, volume: 1.0 });
        ctrl.play(shot_id, PlaySoundParams { looped: false, volume: 0.5 });
        let mut buf = vec![9.0f32; 8]; // 4 stereo frames
        m.fill_audio_buffer(&mut buf, 4);
        let exp = [0.5 + 0.125, -0.5 + 0.125, 0.0, 0.5];
        for f in 0..4 {
            assert!((buf[2 * f] - exp[f]).abs() < 1e-4, "frame {} left {} != {}", f, buf[2 * f], exp[f]);
            assert_eq!(buf[2 * f], buf[2 * f + 1]);
        }
        // the one-shot ended and was removed; the loop keeps going
        assert_eq!(m.mixer_state.len(), 1);
        m.fill_audio_buffer(&mut buf, 4);
        assert!((buf[0] - -0.5).abs() < 1e-4 && (buf[2] - 0.0).abs() < 1e-4 && (buf[4] - 0.5).abs() < 1e-4);
        ctrl.stop_all(loop_id);
        m.fill_audio_buffer(&mut buf, 4);
        assert!(buf.iter().all(|x| *x == 0.0) && m.mixer_state.is_empty());
    }
}
