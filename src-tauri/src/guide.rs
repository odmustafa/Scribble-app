use crate::storage::{Guide, Step};
use std::fs;
use std::path::Path;

pub async fn export_html(
    guide: &Guide,
    steps: &[Step],
    output_path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let html = generate_html_template(guide, steps)?;
    
    // Write HTML file
    fs::write(output_path, html)?;
    
    Ok(())
}

pub async fn export_pdf(
    guide: &Guide,
    steps: &[Step],
    output_path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // Generate HTML first
    let html = generate_html_template(guide, steps)?;
    
    // In a full implementation, you would:
    // 1. Use headless_chrome or similar to render HTML to PDF
    // 2. Or use a library like printpdf for programmatic PDF generation
    
    // For now, we'll create a temporary HTML file and inform the user
    // they need to print to PDF from their browser
    let temp_html = format!("{}.html", output_path.trim_end_matches(".pdf"));
    fs::write(&temp_html, html)?;
    
    // TODO: Implement actual PDF generation using headless Chrome or similar
    eprintln!("HTML generated at: {}", temp_html);
    eprintln!("Note: PDF generation requires additional setup. Open the HTML file and print to PDF.");
    
    Ok(())
}

fn generate_html_template(guide: &Guide, steps: &[Step]) -> Result<String, Box<dyn std::error::Error>> {
    let mut html = String::new();
    
    // HTML header
    html.push_str(&format!(r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{}</title>
    <style>
        * {{
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }}
        
        body {{
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif;
            line-height: 1.6;
            color: #333;
            background-color: #f5f5f5;
            padding: 2rem;
        }}
        
        .container {{
            max-width: 900px;
            margin: 0 auto;
            background-color: white;
            padding: 2rem;
            border-radius: 8px;
            box-shadow: 0 2px 4px rgba(0,0,0,0.1);
        }}
        
        h1 {{
            color: #2c3e50;
            margin-bottom: 0.5rem;
            font-size: 2rem;
        }}
        
        .metadata {{
            color: #7f8c8d;
            margin-bottom: 2rem;
            padding-bottom: 1rem;
            border-bottom: 2px solid #ecf0f1;
        }}
        
        .step {{
            margin-bottom: 2rem;
            padding: 1.5rem;
            background-color: #fafafa;
            border-radius: 6px;
            border-left: 4px solid #3498db;
            page-break-inside: avoid;
        }}
        
        .step-header {{
            display: flex;
            align-items: center;
            margin-bottom: 1rem;
        }}
        
        .step-number {{
            background-color: #3498db;
            color: white;
            width: 32px;
            height: 32px;
            border-radius: 50%;
            display: flex;
            align-items: center;
            justify-content: center;
            font-weight: bold;
            margin-right: 1rem;
            flex-shrink: 0;
        }}
        
        .step-description {{
            font-size: 1.1rem;
            color: #2c3e50;
            font-weight: 500;
        }}
        
        .step-meta {{
            font-size: 0.85rem;
            color: #95a5a6;
            margin-top: 0.5rem;
        }}
        
        .screenshot {{
            margin-top: 1rem;
            border-radius: 4px;
            overflow: hidden;
            box-shadow: 0 2px 8px rgba(0,0,0,0.15);
        }}
        
        .screenshot img {{
            width: 100%;
            height: auto;
            display: block;
        }}
        
        @media print {{
            body {{
                background-color: white;
                padding: 0;
            }}
            
            .container {{
                box-shadow: none;
                padding: 0;
            }}
            
            .step {{
                page-break-inside: avoid;
                break-inside: avoid;
            }}
        }}
    </style>
</head>
<body>
    <div class="container">
        <h1>{}</h1>
        <div class="metadata">
            <p>Created: {}</p>
            <p>Total Steps: {}</p>
        </div>
"#, guide.title, guide.title, guide.created_at, steps.len()));
    
    // Steps
    for step in steps {
        html.push_str(&format!(r#"
        <div class="step">
            <div class="step-header">
                <div class="step-number">{}</div>
                <div class="step-description">{}</div>
            </div>
            <div class="step-meta">
                {}
            </div>
"#, 
            step.step_number,
            html_escape(&step.description),
            format_step_metadata(step)
        ));
        
        // Add screenshot if available
        if let Some(ref screenshot_path) = step.annotated_path.as_ref().or(step.screenshot_path.as_ref()) {
            // Read and embed as base64
            if let Ok(img_data) = fs::read(screenshot_path) {
                let base64 = base64_encode(&img_data);
                let ext = Path::new(screenshot_path)
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("png");
                let mime_type = match ext {
                    "webp" => "image/webp",
                    "jpg" | "jpeg" => "image/jpeg",
                    _ => "image/png",
                };
                
                html.push_str(&format!(r#"
            <div class="screenshot">
                <img src="data:{};base64,{}" alt="Step {} screenshot" />
            </div>
"#, mime_type, base64, step.step_number));
            }
        }
        
        html.push_str("        </div>\n");
    }
    
    // HTML footer
    html.push_str(r#"
    </div>
</body>
</html>"#);
    
    Ok(html)
}

fn format_step_metadata(step: &Step) -> String {
    let mut parts = Vec::new();
    
    if let Some(ref app) = step.app_name {
        parts.push(format!("App: {}", app));
    }
    
    if let Some(ref window) = step.window_title {
        parts.push(format!("Window: {}", window));
    }
    
    if let Some(ref role) = step.element_role {
        parts.push(format!("Type: {}", role));
    }
    
    parts.join(" • ")
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn base64_encode(data: &[u8]) -> String {
    use std::io::Write;
    let mut encoded = String::new();
    let mut encoder = base64::write::EncoderStringWriter::new(&mut encoded, base64::STANDARD);
    encoder.write_all(data).unwrap();
    drop(encoder);
    encoded
}

// Simple base64 implementation
mod base64 {
    pub const STANDARD: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    
    pub mod write {
        pub struct EncoderStringWriter<'a> {
            output: &'a mut String,
            _alphabet: &'static str,
        }
        
        impl<'a> EncoderStringWriter<'a> {
            pub fn new(output: &'a mut String, alphabet: &'static str) -> Self {
                Self { output, _alphabet: alphabet }
            }
        }
        
        impl<'a> std::io::Write for EncoderStringWriter<'a> {
            fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
                // Simple base64 encoding
                let alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
                let bytes = alphabet.as_bytes();
                
                for chunk in buf.chunks(3) {
                    let b1 = chunk[0];
                    let b2 = chunk.get(1).copied().unwrap_or(0);
                    let b3 = chunk.get(2).copied().unwrap_or(0);
                    
                    self.output.push(bytes[(b1 >> 2) as usize] as char);
                    self.output.push(bytes[(((b1 & 0x03) << 4) | (b2 >> 4)) as usize] as char);
                    
                    if chunk.len() > 1 {
                        self.output.push(bytes[(((b2 & 0x0f) << 2) | (b3 >> 6)) as usize] as char);
                    } else {
                        self.output.push('=');
                    }
                    
                    if chunk.len() > 2 {
                        self.output.push(bytes[(b3 & 0x3f) as usize] as char);
                    } else {
                        self.output.push('=');
                    }
                }
                
                Ok(buf.len())
            }
            
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
    }
}
