//! MangaMeeya Rust 重写 —— 领域模型与核心 trait。
//!
//! 对应原版 6 个 DLL 的统一 Susie ABI 与 `arc.dll` 的归档契约，
//! 但用 Rust trait 重做；所有编解码/归档 crate 只依赖本 crate，互不依赖。
//! 设计依据：`research/03-主程序语义精读.md`、`research/04-DLL核心算法语义.md`、
//! `research/06-Rust方案重评估.md §4`。

use std::fmt;
use std::io::{Read, Seek};
use std::path::Path;

/// 解码后的图像：统一为 RGBA8，供 GPU 纹理上传。
/// 对应原版 PICINFO 的 24bit/32bit 输出约束（见 research/04 §4.5）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl DecodedImage {
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Result<Self, CoreError> {
        let expected = width as usize * height as usize * 4;
        if rgba.len() != expected {
            return Err(CoreError::InvalidImage {
                expected,
                actual: rgba.len(),
            });
        }
        Ok(Self { width, height, rgba })
    }

    pub fn byte_len(&self) -> usize {
        self.rgba.len()
    }
}

/// 图像来源：单一图片文件或归档内的条目。
/// 归档递归嵌套（"书库内书库"）时，reader 指向临时解压出的条目流。
pub struct ImageSource<R: Read + Seek> {
    pub reader: R,
    pub mime: Mime,
    pub name: String,
}

/// 格式类型。对应原版文件类型码 0/1/2/3/4/6/7 与插件类型码（research/03 §3.1、research/04 §1.1）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mime {
    Jpeg,
    Png,
    Gif,
    Webp,
    Bmp,
    Jpeg2000,
    Pdf,
    Archive,
    Unknown,
}

impl Mime {
    /// 按文件魔数嗅探。对应各 DLL 的 IsSupported / CheckPicture（research/04 §9.1）。
    pub fn sniff(bytes: &[u8]) -> Self {
        if bytes.starts_with(&[0xFF, 0xD8]) {
            Mime::Jpeg
        } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            Mime::Png
        } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
            Mime::Gif
        } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
            Mime::Webp
        } else if bytes.starts_with(b"BM") {
            Mime::Bmp
        } else if bytes.starts_with(b"\x00\x00\x00\x0cjP  \r\n\x87\n")
            || bytes.starts_with(b"\xff\x4f\xff\x51")
        {
            Mime::Jpeg2000
        } else if bytes.starts_with(b"%PDF-") {
            Mime::Pdf
        } else if bytes.starts_with(b"PK\x03\x04") || bytes.starts_with(b"Rar!") {
            Mime::Archive
        } else {
            Mime::Unknown
        }
    }
}

/// 每页解码器。所有 codec-* crate 实现此 trait（research/06 §4.2）。
pub trait PageDecoder: Send + Sync {
    fn mime(&self) -> Mime;
    fn decode(&self, src: &mut dyn ImageSourceDyn) -> Result<DecodedImage, CoreError>;
}

/// 对象安全版的 ImageSource，供 trait 方法使用。
pub trait ImageSourceDyn: Read + Seek {
    fn mime(&self) -> Mime;
    fn name(&self) -> &str;
}

impl<R: Read + Seek> Read for ImageSource<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.reader.read(buf)
    }
}

impl<R: Read + Seek> Seek for ImageSource<R> {
    fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
        self.reader.seek(pos)
    }
}

impl<R: Read + Seek> ImageSourceDyn for ImageSource<R> {
    fn mime(&self) -> Mime {
        self.mime
    }
    fn name(&self) -> &str {
        &self.name
    }
}

/// 归档读取器：对应 arc.dll 的 ArcOpen→ArcGetFileInfo→ArcExtractFile 契约（research/04 §5）。
pub trait ArchiveReader: Send + Sync {
    fn list(&mut self) -> Result<Vec<ArchiveEntry>, CoreError>;
    fn extract(&mut self, index: usize) -> Result<Vec<u8>, CoreError>;
    fn comment(&self) -> Option<&str> {
        None
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchiveEntry {
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
}

/// 滤镜链节点：对应 Avisynth 8 插件 + 缩放滤镜（research/04 §8、research/06 §3.5）。
pub trait ImageFilter: Send + Sync {
    fn name(&self) -> &str;
    fn apply(&self, input: &DecodedImage) -> Result<DecodedImage, CoreError>;
}

/// 滤镜档位。对应原版 20 组 Avisynth Profile（research/05 §2.3）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FilterProfile {
    pub name: String,
    pub crop: Option<(u32, u32, u32, u32)>,
    pub rotate_deg: i32,
    pub unsharpen: bool,
}

/// 视口状态：画布缩放/平移/双页/翻页语义（research/06 §4.3）。
#[derive(Clone, Debug, PartialEq)]
pub struct ViewportState {
    pub page_index: usize,
    pub zoom: f32,
    pub pan_x: f32,
    pub pan_y: f32,
    pub double_page: bool,
    pub right_to_left: bool,
}

impl Default for ViewportState {
    fn default() -> Self {
        Self {
            page_index: 0,
            zoom: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
            double_page: false,
            right_to_left: false,
        }
    }
}

/// 路径工具：统一路径字符串（Windows 原版路径兼容，research/05 §1）。
pub fn path_lossy(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    InvalidImage { expected: usize, actual: usize },
    Unsupported(Mime),
    Decode(String),
    Io(String),
    NotFound,
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoreError::InvalidImage { expected, actual } => {
                write!(f, "无效图像数据：期望 {expected} 字节，实际 {actual} 字节")
            }
            CoreError::Unsupported(m) => write!(f, "不支持的格式：{m:?}"),
            CoreError::Decode(s) => write!(f, "解码失败：{s}"),
            CoreError::Io(s) => write!(f, "I/O 错误：{s}"),
            CoreError::NotFound => write!(f, "未找到"),
        }
    }
}

impl std::error::Error for CoreError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniff_magic_numbers() {
        assert_eq!(Mime::sniff(&[0xFF, 0xD8, 0xFF]), Mime::Jpeg);
        assert_eq!(Mime::sniff(b"\x89PNG\r\n\x1a\nxxx"), Mime::Png);
        assert_eq!(Mime::sniff(b"GIF89a....."), Mime::Gif);
        assert_eq!(Mime::sniff(b"RIFFxxxxWEBP"), Mime::Webp);
        assert_eq!(Mime::sniff(b"%PDF-1.4"), Mime::Pdf);
        assert_eq!(Mime::sniff(b"PK\x03\x04rest"), Mime::Archive);
        assert_eq!(Mime::sniff(b"random"), Mime::Unknown);
    }

    #[test]
    fn decoded_image_size_check() {
        let ok = DecodedImage::new(2, 2, vec![0; 16]);
        assert!(ok.is_ok());
        assert_eq!(ok.unwrap().byte_len(), 16);
        let bad = DecodedImage::new(2, 2, vec![0; 15]);
        assert!(matches!(bad, Err(CoreError::InvalidImage { .. })));
    }

    #[test]
    fn viewport_defaults() {
        let v = ViewportState::default();
        assert_eq!(v.zoom, 1.0);
        assert_eq!(v.page_index, 0);
        assert!(!v.double_page);
    }
}
