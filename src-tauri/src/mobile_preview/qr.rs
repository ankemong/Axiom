use qrcode::QrCode;

/// Generate a QR code from a URL and return as base64 PNG
pub fn generate_qr_base64(url: &str, size: u32) -> Result<String, String> {
    let code = QrCode::new(url.as_bytes())
        .map_err(|e| format!("Failed to generate QR code: {}", e))?;

    let image = code
        .render::<image::Luma<u8>>()
        .min_dimensions(size, size)
        .build();

    let mut buffer = Vec::new();
    image
        .write_to(
            &mut std::io::Cursor::new(&mut buffer),
            image::ImageFormat::Png,
        )
        .map_err(|e| format!("Failed to encode QR image: {}", e))?;

    // Use base64 engine
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    Ok(format!("data:image/png;base64,{}", STANDARD.encode(&buffer)))
}

/// Generate a QR code as text (unicode dense)
pub fn generate_qr_text(url: &str) -> Result<String, String> {
    let code = QrCode::new(url.as_bytes())
        .map_err(|e| format!("Failed to generate QR code: {}", e))?;

    let text = code
        .render::<qrcode::render::unicode::Dense1x2>()
        .dark_color(qrcode::render::unicode::Dense1x2::Dark)
        .light_color(qrcode::render::unicode::Dense1x2::Light)
        .build();

    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_qr_text() {
        let result = generate_qr_text("http://localhost:19000");
        assert!(result.is_ok());
        assert!(!result.unwrap().is_empty());
    }

    #[test]
    fn test_generate_qr_base64_valid_url() {
        let result = generate_qr_base64("http://localhost:19000", 200);
        assert!(result.is_ok());
        let encoded = result.unwrap();
        assert!(encoded.starts_with("data:image/png;base64,"));
        // Base64 string should be non-empty after prefix
        assert!(encoded.len() > "data:image/png;base64,".len());
    }

    #[test]
    fn test_generate_qr_base64_different_sizes() {
        let small = generate_qr_base64("http://localhost:19000", 100).unwrap();
        let large = generate_qr_base64("http://localhost:19000", 400).unwrap();
        // Larger size should produce a bigger image (more base64 data)
        assert!(large.len() > small.len());
    }

    #[test]
    fn test_generate_qr_text_complex_url() {
        let result = generate_qr_text("http://192.168.1.100:8081?platform=ios");
        assert!(result.is_ok());
        let text = result.unwrap();
        assert!(!text.is_empty());
    }

    #[test]
    fn test_generate_qr_base64_starts_with_data_uri() {
        let result = generate_qr_base64("exp://192.168.1.100:8081", 200).unwrap();
        assert!(result.starts_with("data:image/png;base64,"));
    }
}
