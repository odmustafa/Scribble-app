use image::{ImageBuffer, Rgba, RgbaImage, DynamicImage};
use xcap::Monitor;

pub fn capture_screen() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    // Get the primary monitor
    let monitors = Monitor::all()?;
    let monitor = monitors.first().ok_or("No monitors found")?;
    
    // Capture the screen
    let image = monitor.capture_image()?;
    
    // Convert to PNG bytes
    let mut buffer = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut buffer);
    image.write_to(&mut cursor, image::ImageOutputFormat::Png)?;
    
    Ok(buffer)
}

pub fn capture_window(window_id: u32) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    // Platform-specific window capture would go here
    // For now, just capture the whole screen
    capture_screen()
}

pub fn annotate_screenshot(
    screenshot_data: &[u8],
    click_x: Option<i32>,
    click_y: Option<i32>,
    step_number: usize,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    // Load image from bytes
    let img = image::load_from_memory(screenshot_data)?;
    let mut rgba_img = img.to_rgba8();
    
    // Draw annotation if we have click coordinates
    if let (Some(x), Some(y)) = (click_x, click_y) {
        draw_click_marker(&mut rgba_img, x, y, step_number);
    }
    
    // Convert to WebP (lossless)
    let mut buffer = Vec::new();
    let encoder = webp::Encoder::from_rgba(&rgba_img, rgba_img.width(), rgba_img.height());
    let webp = encoder.encode_lossless();
    buffer.extend_from_slice(&webp);
    
    Ok(buffer)
}

fn draw_click_marker(img: &mut RgbaImage, x: i32, y: i32, step_num: usize) {
    let width = img.width() as i32;
    let height = img.height() as i32;
    
    let red = Rgba([255, 0, 0, 255]);
    let white = Rgba([255, 255, 255, 255]);
    
    // Draw outer circle (red)
    draw_circle(img, x, y, 24, red);
    
    // Draw inner circle (semi-transparent red)
    let inner_red = Rgba([255, 0, 0, 200]);
    draw_filled_circle(img, x, y, 16, inner_red);
    
    // Draw step number (simplified - in production, use a proper text rendering library)
    // For now, just draw a small white circle in the center
    draw_filled_circle(img, x, y, 8, white);
}

fn draw_circle(img: &mut RgbaImage, cx: i32, cy: i32, radius: i32, color: Rgba<u8>) {
    let width = img.width() as i32;
    let height = img.height() as i32;
    
    for angle in 0..360 {
        let rad = (angle as f32).to_radians();
        let x = cx + (radius as f32 * rad.cos()) as i32;
        let y = cy + (radius as f32 * rad.sin()) as i32;
        
        if x >= 0 && x < width && y >= 0 && y < height {
            img.put_pixel(x as u32, y as u32, color);
        }
    }
}

fn draw_filled_circle(img: &mut RgbaImage, cx: i32, cy: i32, radius: i32, color: Rgba<u8>) {
    let width = img.width() as i32;
    let height = img.height() as i32;
    
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            if dx * dx + dy * dy <= radius * radius {
                let x = cx + dx;
                let y = cy + dy;
                
                if x >= 0 && x < width && y >= 0 && y < height {
                    img.put_pixel(x as u32, y as u32, color);
                }
            }
        }
    }
}

pub fn compare_screenshots(img1: &[u8], img2: &[u8]) -> f32 {
    // Simple comparison - in production, use pixelmatch or similar
    // Returns similarity score 0.0 (completely different) to 1.0 (identical)
    
    if img1.len() != img2.len() {
        return 0.0;
    }
    
    let total_pixels = img1.len();
    let mut matching_pixels = 0;
    
    for i in 0..total_pixels {
        if img1[i] == img2[i] {
            matching_pixels += 1;
        }
    }
    
    matching_pixels as f32 / total_pixels as f32
}

pub fn create_thumbnail(screenshot_data: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let img = image::load_from_memory(screenshot_data)?;
    let thumbnail = img.thumbnail(200, 150);
    
    let mut buffer = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut buffer);
    thumbnail.write_to(&mut cursor, image::ImageOutputFormat::Png)?;
    
    Ok(buffer)
}
