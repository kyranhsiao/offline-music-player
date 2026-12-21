use crate::models::PlaybackErrorKind::{self, *};
use std::io::{self, ErrorKind};
use symphonia::core::errors::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorStep {
    Open,
    Probe,
    Seek,
    Read,
    Decode,
    Output,
    DirectoryCheck,
    Scan,
    Config,
}

#[derive(Clone, Debug)]
pub struct ClassifiedError {
    pub kind: PlaybackErrorKind,
    pub step: ErrorStep,
    pub io_kind: Option<ErrorKind>,
    pub os_code: Option<i32>,
    pub explicit_disconnect: bool,
    pub retryable: bool,
    pub message: String,
}

impl ClassifiedError {
    pub fn new(kind: PlaybackErrorKind, step: ErrorStep) -> Self {
        Self {
            kind,
            step,
            io_kind: None,
            os_code: None,
            explicit_disconnect: false,
            retryable: matches!(kind, StorageUnavailable | OutputUnavailable | Internal),
            message: match kind {
                Content => "无法解码此曲，已跳过。",
                FileMissing => "找不到音频文件，请刷新或重新选择目录。",
                PermissionDenied => "没有权限读取该音频文件，请检查权限后重试。",
                StorageUnavailable => "读取无响应，请检查存储设备连接后重试。",
                OutputUnavailable => "音频输出中断，请检查播放设备。",
                Internal => "播放会话异常中断，请重试。",
            }
            .into(),
        }
    }
    pub fn io(err: io::Error, step: ErrorStep) -> Self {
        let code = err.raw_os_error();
        #[cfg(windows)]
        let device = matches!(
            code,
            Some(21 | 31 | 55 | 67 | 121 | 433 | 1005 | 1110 | 1112 | 1117 | 1167 | 1393)
        );
        #[cfg(not(windows))]
        let device = matches!(code, Some(5 | 6 | 19 | 60 | 110 | 70 | 116));
        let kind = match err.kind() {
            _ if step == ErrorStep::Output => OutputUnavailable,
            _ if device || step == ErrorStep::DirectoryCheck => StorageUnavailable,
            ErrorKind::TimedOut
            | ErrorKind::BrokenPipe
            | ErrorKind::ConnectionAborted
            | ErrorKind::ConnectionReset
            | ErrorKind::NotConnected => StorageUnavailable,
            ErrorKind::NotFound => FileMissing,
            ErrorKind::PermissionDenied => PermissionDenied,
            ErrorKind::UnexpectedEof | ErrorKind::InvalidData
                if matches!(step, ErrorStep::Probe | ErrorStep::Read | ErrorStep::Decode) =>
            {
                Content
            }
            _ => Internal,
        };
        let mut error = Self::new(kind, step);
        error.io_kind = Some(err.kind());
        error.os_code = code;
        error.explicit_disconnect =
            device && kind == StorageUnavailable && !matches!(code, Some(60 | 110 | 121));
        if error.explicit_disconnect {
            error.message = "存储设备读取超时或已断开，请检查连接后重试。".into();
        }
        error
    }
    pub fn media(err: Error, step: ErrorStep) -> Self {
        match err {
            Error::IoError(e) => Self::io(e, step),
            Error::DecodeError(_) | Error::Unsupported(_) | Error::LimitError(_) => {
                Self::new(Content, step)
            }
            _ => Self::new(Internal, step),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn io_classification_keeps_origin() {
        for (io, kind) in [
            (ErrorKind::NotFound, FileMissing),
            (ErrorKind::PermissionDenied, PermissionDenied),
            (ErrorKind::UnexpectedEof, Content),
            (ErrorKind::TimedOut, StorageUnavailable),
            (ErrorKind::BrokenPipe, StorageUnavailable),
            (ErrorKind::Other, Internal),
        ] {
            let e = ClassifiedError::io(io.into(), ErrorStep::Read);
            assert_eq!(
                (e.kind, e.step, e.io_kind, e.explicit_disconnect),
                (kind, ErrorStep::Read, Some(io), false)
            );
        }
        let code = if cfg!(windows) { 1167 } else { 19 };
        let e = ClassifiedError::io(io::Error::from_raw_os_error(code), ErrorStep::Probe);
        assert!(e.explicit_disconnect && e.retryable);
        assert_eq!(e.os_code, Some(code));
        assert_eq!(
            ClassifiedError::io(ErrorKind::NotFound.into(), ErrorStep::DirectoryCheck).kind,
            StorageUnavailable
        );
        assert_eq!(
            ClassifiedError::io(ErrorKind::NotFound.into(), ErrorStep::Output).kind,
            OutputUnavailable
        );
    }
}
