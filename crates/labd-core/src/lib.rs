//! Core domain boundary for Santo Andre Lab Runtime.
//!
//! This crate defines structural names only. It must not implement canon,
//! Engine walk, Constitutional admission, or authoritative hashing.

/// Mandatory LogLine tuple slot names.
pub const NINE_SLOTS: [&str; 9] = [
    "who",
    "did",
    "this",
    "when",
    "confirmed_by",
    "if_ok",
    "if_doubt",
    "if_not",
    "status",
];

/// Address of a content-addressed LogLine Act.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ActAddress(String);

impl ActAddress {
    /// Builds an address from a sha256 content hash string.
    pub fn from_content_hash(content_hash: impl Into<String>) -> Self {
        Self(format!("act:{}", content_hash.into()))
    }

    /// Returns the address string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Hash triple required on every stored Act.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActHashes {
    /// Hash of the 9-slot tuple.
    pub tuple_hash: String,
    /// Hash of the complete canonical Act content, excluding self references.
    pub content_hash: String,
    /// Hash of the transport/reception envelope.
    pub envelope_hash: String,
}

/// Opaque JSON bytes kept deliberately opaque at this skeleton stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonicalBytes(pub Vec<u8>);

/// Stored Act handle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredActHandle {
    /// Content hash primary key.
    pub content_hash: String,
    /// Tuple hash.
    pub tuple_hash: String,
    /// Envelope hash.
    pub envelope_hash: String,
}
