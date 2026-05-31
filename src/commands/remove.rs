use std::io::{self, Write};

use crate::{
    config::{self, instance_dir},
    error::Result,
};

pub async fn remove(name: String, force: bool) -> Result<()> {
    config::load_instance(&name).await?;

    if !force {
        print!("Remove instance '{}' and all its data? [y/N] ", name);
        io::stdout().flush()?;
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        if !matches!(input.trim().to_lowercase().as_str(), "y" | "yes") {
            println!("Aborted.");
            return Ok(());
        }
    }

    tokio::fs::remove_dir_all(instance_dir(&name)).await?;
    println!("Removed instance '{}'.", name);

    Ok(())
}
