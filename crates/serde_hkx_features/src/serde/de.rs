//! Deserialize ClassMap

/// Serialize Error
#[allow(clippy::enum_variant_names)]
#[derive(Debug, snafu::Snafu)]
#[snafu(visibility(pub(crate)))]
pub enum DeError {
    /// {location}: hkx Serialize Error: {source}
    Hkx {
        source: serde_hkx::errors::de::Error,
        #[snafu(implicit)]
        location: snafu::Location,
    },
    /// {location}: XML Deserialize Error: {source}
    Xml {
        source: serde_hkx::errors::de::Error,
        #[snafu(implicit)]
        location: snafu::Location,
    },
}
