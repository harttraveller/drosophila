//! Little-endian reading and writing of a fly's state as bytes.

use super::KernelError;
use super::real::Real;

/// Appends values to a byte buffer.
#[derive(Default)]
pub(crate) struct Writer(pub(crate) Vec<u8>);

impl Writer {
    pub(crate) fn bytes(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }

    pub(crate) fn u32(&mut self, value: u32) {
        self.bytes(&value.to_le_bytes());
    }

    pub(crate) fn u64(&mut self, value: u64) {
        self.bytes(&value.to_le_bytes());
    }

    pub(crate) fn f64(&mut self, value: f64) {
        self.u64(value.to_bits());
    }

    /// A list of 32-bit values, preceded by its length.
    pub(crate) fn u32s(&mut self, values: &[u32]) {
        self.u64(values.len() as u64);
        self.0.reserve(values.len() * 4);
        for &value in values {
            self.u32(value);
        }
    }

    /// A list of floating-point values by bit pattern, preceded by its length.
    pub(crate) fn reals<R: Real>(&mut self, values: &[R]) {
        self.u64(values.len() as u64);
        self.0.reserve(values.len() * R::BYTES);
        for value in values {
            self.bytes(&value.bits().to_le_bytes()[..R::BYTES]);
        }
    }
}

/// Reads values back in the order they were written.
pub(crate) struct Reader<'a> {
    bytes: &'a [u8],
}

fn short() -> KernelError {
    KernelError::Checkpoint("it ends too early".to_owned())
}

impl<'a> Reader<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    pub(crate) fn take(&mut self, length: usize) -> Result<&'a [u8], KernelError> {
        if length > self.bytes.len() {
            return Err(short());
        }
        let (head, rest) = self.bytes.split_at(length);
        self.bytes = rest;
        Ok(head)
    }

    pub(crate) fn u32(&mut self) -> Result<u32, KernelError> {
        let bytes = self.take(4)?;
        Ok(u32::from_le_bytes(bytes.try_into().expect("four bytes")))
    }

    pub(crate) fn u64(&mut self) -> Result<u64, KernelError> {
        let bytes = self.take(8)?;
        Ok(u64::from_le_bytes(bytes.try_into().expect("eight bytes")))
    }

    pub(crate) fn f64(&mut self) -> Result<f64, KernelError> {
        self.u64().map(f64::from_bits)
    }

    /// The length that precedes a list whose items take `width` bytes each.
    fn length(&mut self, width: usize) -> Result<usize, KernelError> {
        let length = usize::try_from(self.u64()?).map_err(|_| short())?;
        match length.checked_mul(width) {
            Some(bytes) if bytes <= self.bytes.len() => Ok(length),
            _ => Err(short()),
        }
    }

    pub(crate) fn u32s(&mut self) -> Result<Vec<u32>, KernelError> {
        let length = self.length(4)?;
        let bytes = self.take(length * 4)?;
        Ok(bytes
            .chunks_exact(4)
            .map(|chunk| u32::from_le_bytes(chunk.try_into().expect("four bytes")))
            .collect())
    }

    pub(crate) fn reals<R: Real>(&mut self) -> Result<Vec<R>, KernelError> {
        let length = self.length(R::BYTES)?;
        let bytes = self.take(length * R::BYTES)?;
        Ok(bytes
            .chunks_exact(R::BYTES)
            .map(|chunk| {
                let mut wide = [0u8; 8];
                wide[..R::BYTES].copy_from_slice(chunk);
                R::from_bits(u64::from_le_bytes(wide))
            })
            .collect())
    }

    /// Whether every byte has been read.
    pub(crate) fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Fails unless every byte has been read.
    pub(crate) fn finish(&self) -> Result<(), KernelError> {
        if self.bytes.is_empty() {
            Ok(())
        } else {
            Err(KernelError::Checkpoint(format!(
                "{} bytes are left over",
                self.bytes.len()
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_come_back_in_order() {
        let mut writer = Writer::default();
        writer.u32(7);
        writer.u64(1 << 40);
        writer.f64(-0.0);
        writer.u32s(&[1, 2, 3]);
        writer.reals(&[1.5f32, -2.25]);
        writer.reals(&[1e-300f64]);
        let bytes = writer.0;

        let mut reader = Reader::new(&bytes);
        assert_eq!(reader.u32().unwrap(), 7);
        assert_eq!(reader.u64().unwrap(), 1 << 40);
        assert_eq!(reader.f64().unwrap().to_bits(), (-0.0f64).to_bits());
        assert_eq!(reader.u32s().unwrap(), [1, 2, 3]);
        assert_eq!(reader.reals::<f32>().unwrap(), [1.5, -2.25]);
        assert_eq!(reader.reals::<f64>().unwrap(), [1e-300]);
        reader.finish().unwrap();

        // Every truncation is refused, and so is a length that promises too much.
        for length in 0..bytes.len() {
            let mut reader = Reader::new(&bytes[..length]);
            let all = (|| {
                reader.u32()?;
                reader.u64()?;
                reader.f64()?;
                reader.u32s()?;
                reader.reals::<f32>()?;
                reader.reals::<f64>()?;
                reader.finish()
            })();
            assert!(all.is_err(), "a file cut to {length} bytes was accepted");
        }
        let mut huge = Writer::default();
        huge.u64(u64::MAX);
        assert!(Reader::new(&huge.0).u32s().is_err());
        assert!(Reader::new(&[1, 2, 3, 4, 5]).finish().is_err());
    }
}
