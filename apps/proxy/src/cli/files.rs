use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

pub fn read_file(path: &str) -> Result<String> {
    let path = Path::new(path);
    
    // Validate path to prevent directory traversal
    if !path.is_file() {
        anyhow::bail!("Path is not a file: {}", path.display());
    }
    
    // Check for directory traversal attempts
    let path_str = path.to_string_lossy();
    if path_str.contains("..") {
        anyhow::bail!("Directory traversal not allowed: {}", path_str);
    }
    
    fs::read_to_string(path)
        .with_context(|| format!("Failed to read file: {}", path.display()))
}

pub fn write_file(path: &str, content: &str) -> Result<()> {
    let path = Path::new(path);
    
    // Validate path to prevent directory traversal
    let path_str = path.to_string_lossy();
    if path_str.contains("..") {
        anyhow::bail!("Directory traversal not allowed: {}", path_str);
    }
    
    // Create parent directories if they don't exist
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
        }
    }
    
    fs::write(path, content)
        .with_context(|| format!("Failed to write file: {}", path.display()))
}

pub fn validate_path(path: &str) -> Result<()> {
    let path = Path::new(path);
    let path_str = path.to_string_lossy();
    
    // Check for directory traversal
    if path_str.contains("..") {
        anyhow::bail!("Directory traversal not allowed: {}", path_str);
    }
    
    Ok(())
}
