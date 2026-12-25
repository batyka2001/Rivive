//! Teeworlds signed integers use a sign bit and the one's complement of negatives.
use anyhow::{Context, Result, ensure};

pub struct Reader<'a>(pub &'a [u8]);

impl<'a> Reader<'a> {
    pub fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (part, rest) = self.0.split_at_checked(n).context("truncated message")?;
        self.0 = rest;
        Ok(part)
    }

    pub fn int(&mut self) -> Result<i32> {
        let mut b = self.take(1)?[0];
        let sign = -i32::from(b & 64 != 0);
        let mut v = i32::from(b & 63);
        for shift in [6, 13, 20, 27] {
            if b & 128 == 0 {
                break;
            }
            b = self.take(1)?[0];
            ensure!(shift != 27 || b < 16, "integer overflow");
            v |= i32::from(b & 127) << shift;
        }
        Ok(v ^ sign)
    }

    pub fn size(&mut self, max: usize) -> Result<usize> {
        let n = usize::try_from(self.int()?)?;
        ensure!(n <= max, "size exceeds limit");
        Ok(n)
    }

    pub fn string(&mut self) -> Result<&'a str> {
        let n = self
            .0
            .iter()
            .position(|&b| b == 0)
            .context("unterminated string")?;
        Ok(std::str::from_utf8(&self.take(n + 1)?[..n])?)
    }
}

#[derive(Default)]
pub struct Message(pub Vec<u8>);

impl Message {
    pub fn system(id: i32) -> Self {
        Self::default().int(id * 2 + 1)
    }
    pub fn game(id: i32) -> Self {
        Self::default().int(id * 2)
    }

    pub fn int(mut self, v: i32) -> Self {
        let mut n = v ^ (v >> 31);
        let mut first = (n & 63) as u8 | if v < 0 { 64 } else { 0 };
        n >>= 6;
        while n != 0 {
            self.0.push(first | 128);
            first = (n & 127) as u8;
            n >>= 7;
        }
        self.0.push(first);
        self
    }

    pub fn bytes(mut self, data: &[u8]) -> Self {
        self.0.extend_from_slice(data);
        self
    }
    pub fn string(mut self, s: &str) -> Self {
        self.0.extend_from_slice(s.as_bytes());
        self.0.push(0);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wire_values() {
        let values = [0, -1, 63, -64, 64, -65, i32::MAX, i32::MIN];
        let msg = values
            .into_iter()
            .fold(Message::default(), Message::int)
            .string("Привет");
        assert_eq!(
            &msg.0[..18],
            &[
                0, 64, 63, 127, 128, 1, 192, 1, 191, 255, 255, 255, 15, 255, 255, 255, 255, 15
            ]
        );
        let mut r = Reader(&msg.0);
        for v in values {
            assert_eq!(r.int().unwrap(), v);
        }
        assert_eq!(r.string().unwrap(), "Привет");
        assert!(r.int().is_err());
        assert!(Reader(&[128]).int().is_err());
        assert!(Reader(&[255; 5]).int().is_err());
        assert!(Reader(b"abc").string().is_err());
    }
}
