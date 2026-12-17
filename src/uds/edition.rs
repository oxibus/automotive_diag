/// An edition of ISO 14229-1, to choose the matching module at runtime, e.g. [`iso2020`](crate::uds::iso2020).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Edition {
    /// ISO 14229-1:2006
    Iso2006,
    /// ISO 14229-1:2013
    Iso2013,
    /// ISO 14229-1:2020
    Iso2020,
}

impl Edition {
    /// Decodes the value of DID `0xFF00` ([`DataIdentifier::UdsVersion`](crate::uds::DataIdentifier::UdsVersion))
    /// by its major byte: `1` to `3` are the 2006, 2013 and 2020 editions, and newer ones are `None`.
    ///
    /// ISO 14229-1:2013 and :2020 (Annex C.5, Tables C.11 and C.12) define the bytes as major, minor,
    /// revision and `0`, and give their own versions as `2.0.0.0` and `3.0.0.0`, with `1.0.0.0` for
    /// the first edition. The 2006 edition does not define this DID, so a server that rejects the
    /// read is likely a 2006 one.
    ///
    /// ```
    /// use automotive_diag::uds::Edition;
    ///
    /// assert_eq!(Edition::from_uds_version([3, 0, 0, 0]), Some(Edition::Iso2020));
    /// ```
    #[must_use]
    pub const fn from_uds_version(value: [u8; 4]) -> Option<Self> {
        match value[0] {
            1 => Some(Self::Iso2006),
            2 => Some(Self::Iso2013),
            3 => Some(Self::Iso2020),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Edition;

    #[test]
    fn from_uds_version() {
        let expected = [
            None,
            Some(Edition::Iso2006),
            Some(Edition::Iso2013),
            Some(Edition::Iso2020),
            None,
        ];
        for (major, ed) in (0..).zip(expected) {
            assert_eq!(Edition::from_uds_version([major, 1, 0, 0]), ed, "{major}");
        }
    }
}
