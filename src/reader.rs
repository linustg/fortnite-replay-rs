//! Bit-level reader for Unreal's little-endian, LSB-first archives.

use crate::error::{Error, Result};
use crate::types::{Quat, Rotator, Vector};
use crate::version::engine;

/// Reads values from a byte slice at bit granularity.
///
/// Used for both the byte-aligned parts of a replay and the bit-packed network
/// packets. Every read is bounds checked and a failed read returns
/// [`Error::UnexpectedEof`]. Cloning is cheap.
#[derive(Debug, Clone)]
pub struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    end: usize,
    engine_version: u32,
}

impl<'a> BitReader<'a> {
    /// Creates a reader over all of `data`. `engine_version` is the
    /// [engine network version](crate::version::engine) that selects between
    /// layouts for vectors and names.
    pub fn new(data: &'a [u8], engine_version: u32) -> Self {
        Self { data, pos: 0, end: data.len() * 8, engine_version }
    }

    /// Creates a reader over the first `bits` bits of `data`.
    pub fn with_bit_len(data: &'a [u8], bits: usize, engine_version: u32) -> Self {
        Self { data, pos: 0, end: bits.min(data.len() * 8), engine_version }
    }

    /// The [engine network version](crate::version::engine) of the data.
    pub fn engine_version(&self) -> u32 {
        self.engine_version
    }

    /// Current position, in bits from the start of the underlying slice.
    pub fn position(&self) -> usize {
        self.pos
    }

    /// Number of bits that are left.
    pub fn remaining_bits(&self) -> usize {
        self.end - self.pos
    }

    /// True if everything was read.
    pub fn is_empty(&self) -> bool {
        self.pos >= self.end
    }

    #[inline]
    fn take(&mut self, bits: usize) -> Result<usize> {
        if bits > self.end - self.pos {
            return Err(Error::UnexpectedEof { needed_bits: bits, remaining_bits: self.end - self.pos });
        }
        let start = self.pos;
        self.pos += bits;
        Ok(start)
    }

    /// Moves on by a number of bits.
    pub fn skip_bits(&mut self, bits: usize) -> Result<()> {
        self.take(bits).map(|_| ())
    }

    /// Moves on by a number of bytes.
    pub fn skip_bytes(&mut self, bytes: usize) -> Result<()> {
        self.skip_bits(bytes.checked_mul(8).ok_or(Error::Malformed("length overflow"))?)
    }

    /// Splits off a reader over the next `bits` bits and advances past them.
    pub fn sub(&mut self, bits: usize) -> Result<BitReader<'a>> {
        let start = self.take(bits)?;
        Ok(BitReader { data: self.data, pos: start, end: self.pos, engine_version: self.engine_version })
    }

    /// A reader over an absolute bit range of the same data, clamped to its size.
    pub(crate) fn at(&self, bits: std::ops::Range<usize>) -> BitReader<'a> {
        let end = bits.end.min(self.data.len() * 8);
        BitReader { data: self.data, pos: bits.start.min(end), end, engine_version: self.engine_version }
    }

    /// Reads one bit.
    #[inline]
    pub fn bit(&mut self) -> Result<bool> {
        let p = self.take(1)?;
        Ok(self.data[p >> 3] >> (p & 7) & 1 != 0)
    }

    /// Reads up to 64 bits as an unsigned integer.
    #[inline]
    pub fn bits(&mut self, count: u32) -> Result<u64> {
        if count > 64 {
            return Err(Error::Malformed("more than 64 bits requested for an integer"));
        }
        if count == 0 {
            return Ok(0);
        }
        let start = self.take(count as usize)?;
        let (byte, shift) = (start >> 3, start & 7);
        // 64 bits at an arbitrary offset span at most nine bytes.
        let avail = &self.data[byte..self.data.len().min(byte + 9)];
        let mut buf = [0u8; 16];
        buf[..avail.len()].copy_from_slice(avail);
        let value = (u128::from_le_bytes(buf) >> shift) as u64;
        Ok(if count == 64 { value } else { value & ((1 << count) - 1) })
    }

    /// Reads an unsigned 8-bit integer.
    pub fn u8(&mut self) -> Result<u8> {
        Ok(self.bits(8)? as u8)
    }
    /// Reads an unsigned 16-bit integer.
    pub fn u16(&mut self) -> Result<u16> {
        Ok(self.bits(16)? as u16)
    }
    /// Reads an unsigned 32-bit integer.
    pub fn u32(&mut self) -> Result<u32> {
        Ok(self.bits(32)? as u32)
    }
    /// Reads a signed 32-bit integer.
    pub fn i32(&mut self) -> Result<i32> {
        Ok(self.u32()? as i32)
    }
    /// Reads an unsigned 64-bit integer.
    pub fn u64(&mut self) -> Result<u64> {
        self.bits(64)
    }
    /// Reads a signed 64-bit integer.
    pub fn i64(&mut self) -> Result<i64> {
        Ok(self.u64()? as i64)
    }
    /// Reads a 32-bit float.
    pub fn f32(&mut self) -> Result<f32> {
        Ok(f32::from_bits(self.u32()?))
    }
    /// Reads a 64-bit float.
    pub fn f64(&mut self) -> Result<f64> {
        Ok(f64::from_bits(self.u64()?))
    }

    /// Reads a 32-bit boolean, as used in the byte-aligned parts of the file.
    pub fn bool32(&mut self) -> Result<bool> {
        Ok(self.u32()? != 0)
    }

    /// Reads `len` bytes into a new vector.
    pub fn bytes(&mut self, len: usize) -> Result<Vec<u8>> {
        let mut r = self.sub(len.checked_mul(8).ok_or(Error::Malformed("length overflow"))?)?;
        if r.pos & 7 == 0 {
            return Ok(r.data[r.pos >> 3..r.end >> 3].to_vec());
        }
        r.remaining_to_vec()
    }

    /// Borrows `len` bytes. Fails if the reader is not at a byte boundary.
    pub fn byte_slice(&mut self, len: usize) -> Result<&'a [u8]> {
        if self.pos & 7 != 0 {
            return Err(Error::Malformed("unaligned byte slice"));
        }
        let r = self.sub(len.checked_mul(8).ok_or(Error::Malformed("length overflow"))?)?;
        Ok(&r.data[r.pos >> 3..r.end >> 3])
    }

    /// Copies all remaining bits, zero-padding the last byte.
    pub fn remaining_to_vec(&mut self) -> Result<Vec<u8>> {
        let mut out = Vec::with_capacity(self.remaining_bits().div_ceil(8));
        while !self.is_empty() {
            let n = self.remaining_bits().min(8) as u32;
            out.push(self.bits(n)? as u8);
        }
        Ok(out)
    }

    /// Reads a variable length integer: seven bits per byte, continuation flag
    /// in the lowest bit (`SerializeIntPacked`).
    #[inline]
    pub fn int_packed(&mut self) -> Result<u32> {
        let mut value = 0u32;
        for shift in (0..35).step_by(7) {
            let b = self.u8()?;
            value |= ((b >> 1) as u32) << shift;
            if b & 1 == 0 {
                return Ok(value);
            }
        }
        Err(Error::Malformed("packed integer too long"))
    }

    /// Reads an integer in `0..max` using only as many bits as needed (`SerializeInt`).
    #[inline]
    pub fn int_max(&mut self, max: u32) -> Result<u32> {
        let mut value = 0u32;
        let mut mask = 1u32;
        while mask != 0 && value.checked_add(mask).is_some_and(|v| v < max) {
            if self.bit()? {
                value |= mask;
            }
            mask <<= 1;
        }
        Ok(value)
    }

    /// Reads a length-prefixed string. Negative lengths denote UTF-16.
    pub fn string(&mut self) -> Result<String> {
        let len = self.i32()?;
        if len >= 0 {
            let mut bytes = self.bytes(len as usize)?;
            if bytes.last() == Some(&0) {
                bytes.pop();
            }
            Ok(String::from_utf8(bytes).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()))
        } else {
            let bytes = self.bytes((len.unsigned_abs() as usize).saturating_mul(2))?;
            let mut units: Vec<u16> = bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            if units.last() == Some(&0) {
                units.pop();
            }
            Ok(String::from_utf16_lossy(&units))
        }
    }

    fn name_tail(&mut self, hardcoded: bool) -> Result<String> {
        if hardcoded {
            let index = if self.engine_version < engine::CHANNEL_NAMES { self.u32()? } else { self.int_packed()? };
            return Ok(crate::names::hardcoded_name(index).map_or_else(|| format!("#{index}"), str::to_owned));
        }
        let name = self.string()?;
        let number = self.i32()?;
        // Unreal stores the numeric suffix off by one; zero means "no suffix".
        Ok(if number > 0 { format!("{name}_{}", number - 1) } else { name })
    }

    /// Reads an `FName` from a bit-packed archive.
    pub fn name(&mut self) -> Result<String> {
        let hardcoded = self.bit()?;
        self.name_tail(hardcoded)
    }

    /// Reads an `FName` from a byte-aligned archive.
    pub(crate) fn name_aligned(&mut self) -> Result<String> {
        let hardcoded = self.u8()? != 0;
        self.name_tail(hardcoded)
    }

    /// True if vectors are serialised with 64-bit components.
    fn large_world(&self) -> bool {
        self.engine_version >= engine::PACKED_VECTOR_LWC_SUPPORT
            && self.engine_version != engine::V21_AND_VIEWPITCH_ONLY
    }

    /// Reads one floating point component: `f64` in newer versions, else `f32`.
    fn real(&mut self) -> Result<f64> {
        if self.large_world() { self.f64() } else { Ok(self.f32()? as f64) }
    }

    /// Reads an uncompressed vector.
    pub fn vector(&mut self) -> Result<Vector> {
        Ok(Vector { x: self.real()?, y: self.real()?, z: self.real()? })
    }

    /// Reads an uncompressed quaternion.
    pub fn quat(&mut self) -> Result<Quat> {
        Ok(Quat { x: self.real()?, y: self.real()?, z: self.real()?, w: self.real()? })
    }

    /// Reads a quantized vector (`FVector_NetQuantize*`). `scale` is 1, 10 or
    /// 100; `max_bits` only matters for older replays.
    pub fn packed_vector(&mut self, scale: u32, max_bits: u32) -> Result<Vector> {
        let scale = scale as f64;
        if !self.large_world() {
            let bits = self.int_max(max_bits)?;
            let bias = 1i64 << (bits + 1);
            let max = 1u32 << (bits + 2).min(31);
            let mut c = [0.0; 3];
            for v in &mut c {
                *v = (self.int_max(max)? as i64 - bias) as f64 / scale;
            }
            return Ok(Vector { x: c[0], y: c[1], z: c[2] });
        }
        let info = self.int_max(1 << 7)?;
        let (bits, scaled) = (info & 63, info >> 6 != 0);
        if bits == 0 {
            // Values too large to quantize are sent in full; the flag selects the width.
            return if scaled {
                Ok(Vector { x: self.f64()?, y: self.f64()?, z: self.f64()? })
            } else {
                Ok(Vector { x: self.f32()? as f64, y: self.f32()? as f64, z: self.f32()? as f64 })
            };
        }
        let mut c = [0.0; 3];
        for v in &mut c {
            let raw = self.bits(bits)?;
            let signed = ((raw << (64 - bits)) as i64) >> (64 - bits);
            *v = if scaled { signed as f64 / scale } else { signed as f64 };
        }
        Ok(Vector { x: c[0], y: c[1], z: c[2] })
    }

    /// Reads a rotator with one byte per non-zero component.
    pub fn rotator_byte(&mut self) -> Result<Rotator> {
        let mut c = [0.0f32; 3];
        for v in &mut c {
            if self.bit()? {
                *v = self.u8()? as f32 * 360.0 / 256.0;
            }
        }
        Ok(Rotator { pitch: c[0], yaw: c[1], roll: c[2] })
    }

    /// Reads a rotator with two bytes per non-zero component.
    pub fn rotator_short(&mut self) -> Result<Rotator> {
        let mut c = [0.0f32; 3];
        for v in &mut c {
            if self.bit()? {
                *v = self.u16()? as f32 * 360.0 / 65536.0;
            }
        }
        Ok(Rotator { pitch: c[0], yaw: c[1], roll: c[2] })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_bits_least_significant_first() {
        let mut r = BitReader::new(&[0b1010_0101, 0xff], 0);
        assert_eq!(r.bit(), Ok(true));
        assert_eq!(r.bits(3), Ok(0b010));
        assert_eq!(r.u8(), Ok(0b1111_1010));
        assert_eq!(r.remaining_bits(), 4);
        assert!(r.u8().is_err());
        assert_eq!(r.remaining_bits(), 4, "a failed read must not consume anything");
    }

    #[test]
    fn int_packed() {
        assert_eq!(BitReader::new(&[0x02], 0).int_packed(), Ok(1));
        assert_eq!(BitReader::new(&[0x01, 0x02], 0).int_packed(), Ok(128));
        assert!(BitReader::new(&[0x01], 0).int_packed().is_err());
    }

    #[test]
    fn int_max_reads_only_the_needed_bits() {
        let mut r = BitReader::new(&[0xff], 0);
        assert_eq!(r.int_max(8), Ok(7));
        assert_eq!(r.remaining_bits(), 5);
    }

    #[test]
    fn strings() {
        assert_eq!(BitReader::new(b"\x03\0\0\0hi\0", 0).string().as_deref(), Ok("hi"));
        assert_eq!(BitReader::new(b"\xfe\xff\xff\xff\xe9\0\0\0", 0).string().as_deref(), Ok("\u{e9}"));
        assert_eq!(BitReader::new(&[0; 4], 0).string().as_deref(), Ok(""));
        assert!(BitReader::new(&[0xff, 0xff, 0xff, 0x7f], 0).string().is_err());
        assert!(BitReader::new(&[0, 0, 0, 0x80], 0).string().is_err());
    }

    #[test]
    fn sub_reader_is_limited() {
        let mut r = BitReader::new(&[0xff; 4], 0);
        let mut sub = r.sub(12).unwrap();
        assert!(sub.u16().is_err());
        assert_eq!(sub.bits(12), Ok(0xfff));
        assert_eq!(r.remaining_bits(), 20);
        assert!(r.sub(21).is_err());
    }
}
