use super::ErrorSpec;
use crate::common::casing;
use convert_case::Case::{UpperCamel, UpperSnake};

pub const IO_OTHER: &str = "OTHER";

const IO_ERRORS: [(usize, &str, &str); 39] = [
    (1, "Other", "other error"),
    (2, "NotFound", "entity not found"),
    (3, "PermissionDenied", "permission denied"),
    (4, "ConnectionRefused", "connection refused"),
    (5, "ConnectionReset", "connection reset"),
    (6, "HostUnreachable", "host unreachable"),
    (7, "NetworkUnreachable", "network unreachable"),
    (8, "ConnectionAborted", "connection aborted"),
    (9, "NotConnected", "not connected"),
    (10, "AddrInUse", "address in use"),
    (11, "AddrNotAvailable", "address not available"),
    (12, "NetworkDown", "network down"),
    (13, "BrokenPipe", "broken pipe"),
    (14, "AlreadyExists", "entity already exists"),
    (15, "WouldBlock", "operation would block"),
    (16, "NotADirectory", "not a directory"),
    (17, "IsADirectory", "is a directory"),
    (18, "DirectoryNotEmpty", "directory not empty"),
    (
        19,
        "ReadOnlyFilesystem",
        "read-only filesystem or storage medium",
    ),
    (20, "StaleNetworkFileHandle", "stale network file handle"),
    (21, "InvalidInput", "invalid input parameter"),
    (22, "InvalidData", "invalid data"),
    (23, "TimedOut", "timed out"),
    (24, "WriteZero", "write zero"),
    (25, "StorageFull", "no storage space"),
    (26, "NotSeekable", "seek on unseekable file"),
    (27, "QuotaExceeded", "quota exceeded"),
    (28, "FileTooLarge", "file too large"),
    (29, "ResourceBusy", "resource busy"),
    (30, "ExecutableFileBusy", "executable file busy"),
    (31, "Deadlock", "deadlock"),
    (32, "CrossesDevices", "cross-device link or rename"),
    (33, "TooManyLinks", "too many links"),
    (34, "InvalidFilename", "invalid filename"),
    (35, "ArgumentListTooLong", "argument list too long"),
    (36, "Interrupted", "operation interrupted"),
    (37, "Unsupported", "unsupported"),
    (38, "UnexpectedEof", "unexpected end of file"),
    (39, "OutOfMemory", "out of memory"),
];

pub fn io_errors() -> Vec<ErrorSpec> {
    IO_ERRORS
        .iter()
        .map(|&(number, variant, display)| {
            let name = casing::convert_case(variant, UpperCamel, UpperSnake);
            let doc = if name == IO_OTHER {
                "The [`std::io::ErrorKind::Other`] kind, and the kinds that have no constant of their own.".to_owned()
            } else {
                format!("The [`std::io::ErrorKind::{variant}`] kind.")
            };
            ErrorSpec {
                name,
                display: Some(display.to_owned()),
                doc: Some(doc),
                number: Some(number),
                ..Default::default()
            }
        })
        .collect()
}
