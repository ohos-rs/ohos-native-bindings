#[cfg(feature = "api-13")]
mod array_buffer;
#[cfg(feature = "api-13")]
mod file_uri;
mod html;
mod hyperlink;
#[cfg(feature = "api-13")]
mod pixel_map;
mod plain_text;

#[cfg(feature = "api-13")]
pub use array_buffer::UdsArrayBuffer;
#[cfg(feature = "api-13")]
pub use file_uri::UdsFileUri;
pub use html::UdsHtml;
pub use hyperlink::UdsHyperlink;
#[cfg(feature = "api-13")]
pub use pixel_map::UdsPixelMap;
pub use plain_text::UdsPlainText;

use crate::{UdmfError, UdmfMeta};

pub trait UdsValue {
    /// Get the type of the UdsValue
    fn get_type(&self) -> Result<UdmfMeta, UdmfError>;
}

pub enum Uds {
    PlainText(UdsPlainText),
    Html(UdsHtml),
    #[cfg(feature = "api-13")]
    PixelMap(UdsPixelMap),
}
