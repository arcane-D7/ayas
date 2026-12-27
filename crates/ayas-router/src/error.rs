//! Errors returned by route scanning, matching and URL building.

use std::fmt;

/// Any failure from route scanning or URL generation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RouteError {
    /// Filesystem error while walking `app_dir`.
    Io(String),
    /// A path segment is not a valid static, dynamic, catch-all or group name.
    InvalidSegment {
        /// File or folder path involved.
        path: String,
        /// Offending segment.
        segment: String,
        /// Short explanation.
        reason: &'static str,
    },
    /// Two routes resolve to the same URL shape.
    Conflict {
        /// URL shape of the colliding routes.
        pattern: String,
        /// First route file.
        first: String,
        /// Second route file.
        second: String,
    },
    /// A required dynamic or catch-all parameter is missing from the params list.
    MissingParam {
        /// Route pattern, for example `/blog/[slug]`.
        pattern: String,
        /// Missing parameter name.
        param: String,
    },
    /// A parameter value cannot be used to build the URL.
    InvalidParam {
        /// Route pattern.
        pattern: String,
        /// Parameter name.
        param: String,
        /// Short explanation.
        reason: &'static str,
    },
}

impl fmt::Display for RouteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(message) => write!(f, "failed to scan routes: {message}"),
            Self::InvalidSegment {
                path,
                segment,
                reason,
            } => write!(f, "invalid route segment `{segment}` in `{path}`: {reason}"),
            Self::Conflict {
                pattern,
                first,
                second,
            } => write!(
                f,
                "route conflict: `{first}` and `{second}` both resolve to `{pattern}`"
            ),
            Self::MissingParam { pattern, param } => {
                write!(f, "route `{pattern}` needs the parameter `{param}`")
            }
            Self::InvalidParam {
                pattern,
                param,
                reason,
            } => write!(
                f,
                "route `{pattern}` cannot use parameter `{param}`: {reason}"
            ),
        }
    }
}

impl std::error::Error for RouteError {}
