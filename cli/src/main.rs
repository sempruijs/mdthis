use std::env;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 2 {
        eprintln!("Usage: {} <pdf_filename>", args[0]);
        std::process::exit(1);
    }
    
    let input = PathBuf::from(&args[1]);
    
    // Check if file exists and has .pdf extension
    if !input.exists() {
        eprintln!("Error: File '{}' not found", input.display());
        std::process::exit(1);
    }
    
    if input.extension().and_then(|e| e.to_str()) != Some("pdf") {
        eprintln!("Error: Input file must have .pdf extension");
        std::process::exit(1);
    }
    
    // Create output filename by replacing .pdf with .md
    let output = input.with_extension("md");

    // First try to extract text from PDF directly
    let text_result = pdf_extract::extract_text(&input);
    
    let markdown_content = match text_result {
        Ok(text) if !text.trim().is_empty() => {
            // First pass: remove empty lines and collect all lines
            let all_lines: Vec<&str> = text.lines()
                .map(|line| line.trim())
                .filter(|line| !line.is_empty())
                .collect();
            
            // Second pass: intelligently join lines
            let mut result = Vec::new();
            let mut current_paragraph = Vec::new();
            
            for (i, line) in all_lines.iter().enumerate() {
                // Check if this line is a special type that should start a new paragraph
                let is_bullet = line.starts_with('✔') || line.starts_with('-') || line.starts_with('*');
                let is_all_caps_heading = line.len() > 10 && line.chars().all(|c| c.is_uppercase() || c.is_whitespace() || c == '/' || c == ':');
                let is_time_schedule = line.contains("uur") && (line.contains(':') || line.contains(" - "));
                let looks_like_heading = line.ends_with(':') && line.len() < 50;
                let is_email = line.contains('@');
                let is_name_title = (i > 0 && all_lines[i-1].contains('@')) || 
                    (line.len() < 30 && line.split_whitespace().count() <= 3 && 
                     line.chars().next().map_or(false, |c| c.is_uppercase())); // Short lines with few words starting with uppercase
                
                // Decide if we should start a new paragraph
                let should_start_new = is_bullet || is_all_caps_heading || is_time_schedule || looks_like_heading || is_email || is_name_title;
                
                // If this is a special line and we have content, save the current paragraph
                if should_start_new && !current_paragraph.is_empty() {
                    result.push(current_paragraph.join(" "));
                    current_paragraph.clear();
                }
                
                // Add the current line
                current_paragraph.push(line.to_string());
                
                // Check if we should end the current paragraph
                let ends_with_punctuation = line.ends_with('.') || line.ends_with('!') || line.ends_with('?');
                let next_is_special = if i + 1 < all_lines.len() {
                    let next = all_lines[i + 1];
                    next.starts_with('✔') || 
                    next.starts_with('-') || 
                    next.starts_with('*') ||
                    (next.len() > 10 && next.chars().all(|c| c.is_uppercase() || c.is_whitespace() || c == '/' || c == ':')) ||
                    (next.contains("uur") && (next.contains(':') || next.contains(" - "))) ||
                    next.contains('@') ||
                    (next.ends_with(':') && next.len() < 50)
                } else {
                    false
                };
                
                // End paragraph if:
                // - This is a bullet/heading/special line
                // - This ends with punctuation AND the next line is special or starts uppercase
                let should_end = is_bullet || is_all_caps_heading || is_time_schedule || is_email || 
                    (ends_with_punctuation && (next_is_special || (i + 1 < all_lines.len() && all_lines[i + 1].chars().next().map_or(false, |c| c.is_uppercase()))));
                
                if should_end {
                    result.push(current_paragraph.join(" "));
                    current_paragraph.clear();
                }
            }
            
            // Don't forget the last paragraph
            if !current_paragraph.is_empty() {
                result.push(current_paragraph.join(" "));
            }
            
            let cleaned_text = result.join("\n\n");
            format!("# Text extracted from {}\n\n{}", input.display(), cleaned_text)
        }
        _ => {
            // If PDF text extraction failed or returned empty, we would need to:
            // 1. Convert PDF pages to images
            // 2. Run OCR on each image
            // For now, let's just indicate this would require additional PDF->image conversion
            format!("# OCR Output from {}\n\n*Note: This PDF requires image-based OCR. Please convert PDF pages to images first.*", input.display())
        }
    };
    
    // Write to output file
    fs::write(&output, markdown_content)?;

    println!("Successfully converted {} to {}", input.display(), output.display());

    Ok(())
}