pub mod gossnab;

use std::fs;
use std::path::Path;

/// Sincroniza schema de origem para o caminho de destino em docs/external/
pub fn sync_external_schema(source: &Path, destination: &Path) -> std::io::Result<()> {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(source, destination)?;
    Ok(())
}
