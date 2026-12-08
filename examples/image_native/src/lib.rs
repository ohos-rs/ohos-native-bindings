use napi_derive_ohos::napi;
use napi_ohos::{Error, Result};
use ohos_image_native_binding::{
    ImagePacker, ImageSource, ImageString, PackingOptions, PixelFormat, PixelMap,
    PixelMapAlphaType, PixelMapInitializationOptions,
};

fn to_err(e: ohos_image_native_binding::ImageNativeError) -> Error {
    Error::from_reason(e.to_string())
}

fn make_pixel_map() -> Result<PixelMap> {
    let mut options = PixelMapInitializationOptions::new().map_err(to_err)?;
    options.set_width(8).map_err(to_err)?;
    options.set_height(8).map_err(to_err)?;
    options
        .set_pixel_format(PixelFormat::Rgba8888)
        .map_err(to_err)?;
    options
        .set_alpha_type(PixelMapAlphaType::Opaque)
        .map_err(to_err)?;
    options.set_editable(true).map_err(to_err)?;
    let mut data = vec![0u8; 8 * 8 * 4];
    for (i, chunk) in data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        chunk[0] = (i * 3) as u8;
        chunk[1] = 80;
        chunk[2] = 160;
        chunk[3] = 255;
    }
    PixelMap::create(&mut data, &mut options).map_err(to_err)
}

#[napi]
pub fn create_and_info() -> Result<String> {
    let pixel_map = make_pixel_map()?;
    let info = pixel_map.image_info().map_err(to_err)?;
    Ok(format!(
        "w={} h={} stride={} format={:?} alpha={:?} editable_opt_w={}",
        info.width().map_err(to_err)?,
        info.height().map_err(to_err)?,
        info.row_stride().map_err(to_err)?,
        info.pixel_format().map_err(to_err)?,
        info.alpha_type().map_err(to_err)?,
        PixelMapInitializationOptions::new()
            .map_err(to_err)?
            .width()
            .map_err(to_err)?
    ))
}

#[napi]
pub fn transform() -> Result<String> {
    let mut pixel_map = make_pixel_map()?;
    pixel_map.set_opacity(0.5).map_err(to_err)?;
    pixel_map.scale(2.0, 2.0).map_err(to_err)?;
    pixel_map.rotate(90.0).map_err(to_err)?;
    pixel_map.translate(1.0, 1.0).map_err(to_err)?;
    let cloned = pixel_map.clone_pixelmap().map_err(to_err)?;
    let alpha = pixel_map.create_alpha_pixelmap().map_err(to_err)?;
    let info = pixel_map.image_info().map_err(to_err)?;
    let cloned_info = cloned.image_info().map_err(to_err)?;
    let alpha_info = alpha.image_info().map_err(to_err)?;
    Ok(format!(
        "scaled={}x{} cloned={}x{} alpha={}x{}",
        info.width().map_err(to_err)?,
        info.height().map_err(to_err)?,
        cloned_info.width().map_err(to_err)?,
        cloned_info.height().map_err(to_err)?,
        alpha_info.width().map_err(to_err)?,
        alpha_info.height().map_err(to_err)?,
    ))
}

#[napi]
pub fn read_write_pixels() -> Result<String> {
    let mut pixel_map = make_pixel_map()?;
    let info = pixel_map.image_info().map_err(to_err)?;
    let stride = info.row_stride().map_err(to_err)? as usize;
    let height = info.height().map_err(to_err)? as usize;
    let mut buf = vec![0u8; stride * height];
    let n = pixel_map.read_pixels(&mut buf).map_err(to_err)?;
    buf[0] = 1;
    pixel_map.write_pixels(&buf).map_err(to_err)?;
    Ok(format!("read={n} wrote={}", buf.len()))
}

#[napi]
pub fn source_and_packer_metadata() -> Result<String> {
    let pixel_map = make_pixel_map()?;
    let mut pack_opts = PackingOptions::new().map_err(to_err)?;
    let mut mime = ImageString::from_str("image/png").map_err(to_err)?;
    pack_opts.set_mime_type(&mut mime).map_err(to_err)?;
    pack_opts.set_quality(90).map_err(to_err)?;
    let opt_mime = pack_opts.mime_type().map_err(to_err)?;
    let opt_mime_null = pack_opts.mime_type_with_null().map_err(to_err)?;

    let mut packer = ImagePacker::new().map_err(to_err)?;
    let mut encoded = vec![0u8; 64 * 1024];
    let written = packer
        .pack_to_data_from_pixelmap(&mut pack_opts, &pixel_map, &mut encoded)
        .map_err(to_err)?;
    encoded.truncate(written);

    let source = ImageSource::create_from_data(&encoded).map_err(to_err)?;
    let info_mime = {
        let info = source.image_info(0).map_err(to_err)?;
        info.mime_type().map_err(to_err)?
    };
    // Dropping `info` before reading `info_mime` ensures borrowed native
    // storage was copied rather than double-freed or left dangling.
    let info_mime_str = info_mime.to_string_lossy().unwrap_or_default();

    // Calling supported_formats twice verifies the process-wide ImageKit caches
    // are not freed or corrupted on the first call.
    let dec1 = ImageSource::supported_formats().map_err(to_err)?;
    let dec2 = ImageSource::supported_formats().map_err(to_err)?;
    let enc1 = ImagePacker::supported_formats().map_err(to_err)?;
    let enc2 = ImagePacker::supported_formats().map_err(to_err)?;

    Ok(format!(
        "opt={} opt_null={} info_mime={} dec={}/{} enc={}/{} png_bytes={}",
        opt_mime.to_string_lossy().unwrap_or_default(),
        opt_mime_null.to_string_lossy().unwrap_or_default(),
        info_mime_str,
        dec1.len(),
        dec2.len(),
        enc1.len(),
        enc2.len(),
        written,
    ))
}

#[napi]
pub fn smoke() -> Result<String> {
    Ok(format!(
        "{}\n{}\n{}\n{}",
        create_and_info()?,
        transform()?,
        read_write_pixels()?,
        source_and_packer_metadata()?
    ))
}
