
// ==========================================
// RGIT - COMMON PRELUDE
// ==========================================

// Standard library
pub use std::{
    collections::{HashMap, HashSet, VecDeque},
    env,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write, BufRead, BufReader, BufWriter},
    path::{Path, PathBuf},
    process,
    time::{SystemTime, UNIX_EPOCH},
};

// Error handling
pub use anyhow::{anyhow, bail, Context, Result};
pub use thiserror::Error;

// Hashing
pub use sha1::{Digest, Sha1};

// Compression
pub use flate2::{
    read::ZlibDecoder,
    write::ZlibEncoder,
    Compression,
};

// Encoding
pub use hex;

// CLI
pub use clap::{Parser, Subcommand, Args};

// Date and time
pub use chrono::{DateTime, Local, Utc};

// Filesystem traversal
pub use walkdir::WalkDir;

// Logging
pub use tracing::{debug, error, info, trace, warn};
