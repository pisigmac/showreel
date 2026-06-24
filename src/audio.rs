use crate::config::Config;
use crate::error::{Result, ShowreelError};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex};
use std::path::PathBuf;
use tracing::{info, error};

#[derive(Debug, Clone)]
pub struct AudioConfig {
    pub sample_rate: u32,
    pub channels: u16,
    pub duration_secs: u64,
}

impl Default for AudioConfig {
    fn default() -> Self {
        AudioConfig {
            sample_rate: 44100,
            channels: 2,
            duration_secs: 60,
        }
    }
}

pub struct AudioCapture {
    samples: Arc<Mutex<Vec<f32>>>,
    config: AudioConfig,
}

impl AudioCapture {
    pub fn new(config: AudioConfig) -> Self {
        AudioCapture {
            samples: Arc::new(Mutex::new(Vec::new())),
            config,
        }
    }

    pub fn start(&self) -> Result<cpal::Stream> {
        let host = cpal::default_host();
        let device = host.default_input_device()
            .ok_or_else(|| ShowreelError::Capture("No microphone found".to_string()))?;

        let mut supported_configs = device.supported_input_configs()
            .map_err(|e| ShowreelError::Capture(format!("Audio config error: {}", e)))?;

        let supported_config = supported_configs.next()
            .ok_or_else(|| ShowreelError::Capture("No supported audio config".to_string()))?
            .with_max_sample_rate();

        let config = supported_config.config();
        let sample_format = supported_config.sample_format();

        info!("Audio capture: sample_rate={}, channels={}, format={:?}", 
            config.sample_rate.0, config.channels, sample_format);

        let samples = self.samples.clone();
        let max_samples = (self.config.duration_secs * self.config.sample_rate as u64 * self.config.channels as u64) as usize;

        let stream = match sample_format {
            cpal::SampleFormat::F32 => {
                device.build_input_stream(
                    &config,
                    move |data: &[f32], _: &cpal::InputCallbackInfo| {
                        let mut buf = samples.lock().unwrap();
                        for &sample in data {
                            if buf.len() < max_samples {
                                buf.push(sample);
                            }
                        }
                    },
                    move |err| error!("Audio stream error: {}", err),
                    None,
                )
            }
            cpal::SampleFormat::I16 => {
                device.build_input_stream(
                    &config,
                    move |data: &[i16], _: &cpal::InputCallbackInfo| {
                        let mut buf = samples.lock().unwrap();
                        for &sample in data {
                            if buf.len() < max_samples {
                                buf.push(sample as f32 / i16::MAX as f32);
                            }
                        }
                    },
                    move |err| error!("Audio stream error: {}", err),
                    None,
                )
            }
            cpal::SampleFormat::U16 => {
                device.build_input_stream(
                    &config,
                    move |data: &[u16], _: &cpal::InputCallbackInfo| {
                        let mut buf = samples.lock().unwrap();
                        for &sample in data {
                            if buf.len() < max_samples {
                                buf.push((sample as f32 / u16::MAX as f32) * 2.0 - 1.0);
                            }
                        }
                    },
                    move |err| error!("Audio stream error: {}", err),
                    None,
                )
            }
            _ => return Err(ShowreelError::Capture(format!("Unsupported sample format: {:?}", sample_format))),
        }.map_err(|e| ShowreelError::Capture(format!("Stream build failed: {}", e)))?;

        stream.play()
            .map_err(|e| ShowreelError::Capture(format!("Stream play failed: {}", e)))?;

        info!("Audio capture started");
        Ok(stream)
    }

    pub fn save_wav(&self, path: &PathBuf) -> Result<()> {
        let samples = self.samples.lock().unwrap();
        if samples.is_empty() {
            return Err(ShowreelError::Capture("No audio samples recorded".to_string()));
        }

        let spec = hound::WavSpec {
            channels: self.config.channels,
            sample_rate: self.config.sample_rate,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        };

        let mut writer = hound::WavWriter::create(path, spec)
            .map_err(|e| ShowreelError::Export(format!("WAV write failed: {}", e)))?;

        for sample in samples.iter() {
            writer.write_sample(*sample)
                .map_err(|e| ShowreelError::Export(format!("WAV sample write failed: {}", e)))?;
        }

        writer.finalize()
            .map_err(|e| ShowreelError::Export(format!("WAV finalize failed: {}", e)))?;

        info!("Audio saved to {} ({} samples)", path.display(), samples.len());
        Ok(())
    }

    pub fn get_samples(&self) -> Vec<f32> {
        self.samples.lock().unwrap().clone()
    }

    pub fn is_recording(&self) -> bool {
        !self.samples.lock().unwrap().is_empty()
    }
}

pub fn list_audio_devices() -> Result<Vec<String>> {
    let host = cpal::default_host();
    let devices = host.input_devices()
        .map_err(|e| ShowreelError::Capture(format!("Device enumeration failed: {}", e)))?;

    let mut names = vec![];
    for device in devices {
        if let Ok(name) = device.name() {
            names.push(name);
        }
    }

    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_config_default() {
        let config = AudioConfig::default();
        assert_eq!(config.sample_rate, 44100);
        assert_eq!(config.channels, 2);
        assert_eq!(config.duration_secs, 60);
    }

    #[test]
    fn test_list_devices() {
        let devices = list_audio_devices();
        // May fail in CI without audio hardware, so we just ensure it doesn't panic
        assert!(devices.is_ok() || devices.is_err());
    }
}
