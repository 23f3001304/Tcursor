pub struct WavWriter {
    inner: hound::WavWriter<std::io::BufWriter<std::fs::File>>,
}

impl WavWriter {
    pub fn create(path: &str, sample_rate: u32, channels: u16) -> std::io::Result<Self> {
        let spec = hound::WavSpec {
            channels,
            sample_rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let inner = hound::WavWriter::create(path, spec)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        Ok(Self { inner })
    }
    pub fn write(&mut self, samples: &[i16]) {
        let _ = self.append(samples);
    }
    pub fn append(&mut self, samples: &[i16]) -> std::io::Result<()> {
        for &s in samples {
            self.inner.write_sample(s).map_err(std::io::Error::other)?;
        }
        Ok(())
    }
    pub fn write_silence(&mut self, samples: u64) -> std::io::Result<()> {
        for _ in 0..samples {
            self.inner
                .write_sample(0i16)
                .map_err(std::io::Error::other)?;
        }
        Ok(())
    }
    pub fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush().map_err(std::io::Error::other)
    }
    pub fn finalize(self) -> std::io::Result<()> {
        self.inner
            .finalize()
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn writes_readable_wav() {
        let path = std::env::temp_dir().join("m1_wav_test.wav");
        let _ = std::fs::remove_file(&path);
        let mut w = WavWriter::create(path.to_str().unwrap(), 48000, 1).unwrap();
        w.append(&[0, 100, -100, 32767, -32768]).unwrap();
        w.finalize().unwrap();

        let reader = hound::WavReader::open(&path).unwrap();
        assert_eq!(reader.spec().sample_rate, 48000);
        assert_eq!(reader.spec().channels, 1);
        assert_eq!(reader.into_samples::<i16>().count(), 5);
    }
}
