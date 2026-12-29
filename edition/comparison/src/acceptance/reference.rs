//! The formal OMG Commons 1.3 specification that the edition is compared
//! with, recognised by its content.
use {
    anyhow::{Context, Result, ensure},
    sha2::{Digest, Sha256},
    std::path::Path,
};

/// OMG's formal/26-06-05 PDF.
pub struct OmgReference;

impl OmgReference {
    /// OMG's file is 5.5 MiB; anything far larger is not the specification.
    const BYTE_LIMIT: u64 = 32 * 1024 * 1024;
    /// SHA-256 of the PDF retrieved on 2026-11-11.
    const SHA256: &str = "ec807419ea2163d259371f931c06eac3413afb562fadb47017941970658171df";

    /// The bytes of the PDF at `path`, when it is that specification.
    pub fn read(path: &Path) -> Result<Vec<u8>> {
        let shown = path.display();
        let length = std::fs::metadata(path)
            .with_context(|| format!("cannot read {shown}"))?
            .len();
        ensure!(
            length <= Self::BYTE_LIMIT,
            "{shown} is too large to be formal/26-06-05"
        );
        let bytes = std::fs::read(path).with_context(|| format!("cannot read {shown}"))?;
        let digest = hex::encode(Sha256::digest(&bytes));
        ensure!(
            digest == Self::SHA256,
            "{shown} is not formal/26-06-05: its SHA-256 digest is {digest}, \
             not {}",
            Self::SHA256
        );
        Ok(bytes)
    }
}
