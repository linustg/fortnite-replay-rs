use std::fmt;

/// Everything that can go wrong while parsing a replay.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// A read went past the end of the available data.
    UnexpectedEof {
        /// Size of the read.
        needed_bits: usize,
        /// What was left.
        remaining_bits: usize,
    },
    /// The file does not start with the replay magic number.
    NotAReplay(u32),
    /// The header chunk does not start with the network demo magic number.
    InvalidHeaderMagic(u32),
    /// The file contains no header chunk.
    MissingHeader,
    /// The replay uses a format older than this crate supports.
    UnsupportedVersion {
        /// Which version number it is.
        what: &'static str,
        /// The number in the file.
        version: u32,
    },
    /// The replay is marked encrypted, but has no usable key (it was probably never finalised).
    MissingEncryptionKey,
    /// Decryption failed: wrong length or invalid padding.
    Decryption,
    /// Oodle decompression failed.
    Decompression(String),
    /// The data is structurally invalid.
    Malformed(&'static str),
}

/// Result with the [`Error`] of this crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof { needed_bits, remaining_bits } => {
                write!(f, "unexpected end of data: needed {needed_bits} bits, {remaining_bits} left")
            }
            Self::NotAReplay(m) => write!(f, "not a replay file (magic {m:#010x})"),
            Self::InvalidHeaderMagic(m) => write!(f, "invalid header chunk magic {m:#010x}"),
            Self::MissingHeader => f.write_str("replay has no header chunk"),
            Self::UnsupportedVersion { what, version } => write!(f, "unsupported {what} version {version}"),
            Self::MissingEncryptionKey => f.write_str("replay is encrypted but has no usable key"),
            Self::Decryption => f.write_str("decryption failed"),
            Self::Decompression(e) => write!(f, "decompression failed: {e}"),
            Self::Malformed(what) => write!(f, "malformed data: {what}"),
        }
    }
}

impl std::error::Error for Error {}
