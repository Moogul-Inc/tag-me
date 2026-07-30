use std::fmt::{self, Display};
use std::str::FromStr;

use crate::error::Error;

#[derive(Clone, Copy)]
pub enum IncrementType {
    Major,
    Minor,
    Patch,
}

impl FromStr for IncrementType {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "major" => Ok(Self::Major),
            "minor" => Ok(Self::Minor),
            "patch" => Ok(Self::Patch),
            _ => Err(Error::usage(format!(
                "invalid increment type {value:?}; expected major, minor, or patch"
            ))),
        }
    }
}

impl Display for IncrementType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = match self {
            Self::Major => "major",
            Self::Minor => "minor",
            Self::Patch => "patch",
        };
        formatter.write_str(value)
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Version {
    major: u64,
    minor: u64,
    patch: u64,
}

impl Version {
    pub const ZERO: Self = Self {
        major: 0,
        minor: 0,
        patch: 0,
    };

    pub fn from_tag(tag: &str) -> Option<Self> {
        let version = tag.strip_prefix('v')?;
        let mut segments = version.split('.');
        let parsed = Self {
            major: parse_segment(segments.next()?)?,
            minor: parse_segment(segments.next()?)?,
            patch: parse_segment(segments.next()?)?,
        };
        segments.next().is_none().then_some(parsed)
    }

    pub fn increment(self, increment_type: IncrementType) -> Result<Self, Error> {
        let overflow = || Error::new("semantic version segment overflowed");
        match increment_type {
            IncrementType::Major => Ok(Self {
                major: self.major.checked_add(1).ok_or_else(overflow)?,
                minor: 0,
                patch: 0,
            }),
            IncrementType::Minor => Ok(Self {
                major: self.major,
                minor: self.minor.checked_add(1).ok_or_else(overflow)?,
                patch: 0,
            }),
            IncrementType::Patch => Ok(Self {
                major: self.major,
                minor: self.minor,
                patch: self.patch.checked_add(1).ok_or_else(overflow)?,
            }),
        }
    }
}

impl Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

fn parse_segment(segment: &str) -> Option<u64> {
    if segment.is_empty() || (segment.len() > 1 && segment.starts_with('0')) {
        return None;
    }
    segment.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::{IncrementType, Version};

    #[test]
    fn parses_only_complete_stable_semver_tags() {
        assert_eq!(
            Version::from_tag("v12.3.40"),
            Some(Version {
                major: 12,
                minor: 3,
                patch: 40
            })
        );
        assert_eq!(Version::from_tag("1.2.3"), None);
        assert_eq!(Version::from_tag("v1.2"), None);
        assert_eq!(Version::from_tag("v1.2.3-rc.1"), None);
        assert_eq!(Version::from_tag("v01.2.3"), None);
    }

    #[test]
    fn increments_each_semantic_version_segment() {
        let version = Version {
            major: 1,
            minor: 2,
            patch: 3,
        };

        assert_eq!(
            version.increment(IncrementType::Major).unwrap(),
            Version {
                major: 2,
                minor: 0,
                patch: 0
            }
        );
        assert_eq!(
            version.increment(IncrementType::Minor).unwrap(),
            Version {
                major: 1,
                minor: 3,
                patch: 0
            }
        );
        assert_eq!(
            version.increment(IncrementType::Patch).unwrap(),
            Version {
                major: 1,
                minor: 2,
                patch: 4
            }
        );
    }
}
