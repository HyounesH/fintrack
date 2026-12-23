use std::{
    fs::{self, File},
    io::{self, prelude::*},
    path::Path,
};

use serde_json::Value;
use crate::models::error::CliError;

pub trait FilePath: AsRef<Path> {
    
   fn create_file_if_not_exists(&self) -> Result<(), CliError> {
        let path = self.as_ref();
       if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        if !path.exists() {
           File::options()
                .write(true)
                .create_new(true)
                .open(path)?;
        }
        Ok(())
    }

    fn read_file(&self) -> Result<Value, CliError> {
      File::options().read(true)
            .open(self.as_ref())
            .map_err(|e| CliError::from(e))
            .and_then(|file| {
                serde_json::from_reader(file).map_err(|e| CliError::from(e))
            })
    }

    fn open_read_write(&self) -> Result<File, CliError> {
        File::options()
            .read(true)
            .write(true)
            .open(self.as_ref())
            .map_err(|e| CliError::from(e))
    }

    fn open_read(&self) -> Result<File, CliError> {
        File::options()
            .read(true)
            .open(self.as_ref())
            .map_err(|e| CliError::from(e))
    }

    fn delete_if_exists(&self) -> Result<(), CliError> {
        let path = self.as_ref();
        if !path.exists() {
            return Ok(());
        }

        if path.is_dir() {
            fs::remove_dir_all(path)?;
        } else {
            fs::remove_file(path)?;
        }
        Ok(())
    }
}

impl<T: AsRef<Path>> FilePath for T {}

pub fn write_json_to_file(json: &Value, file: &mut File) -> Result<(), CliError> {
    let json_string = serde_json::to_string_pretty(json).map_err(|e| CliError::from(e))?;
    file.seek(io::SeekFrom::Start(0))?;
    file.set_len(0)?;
    file.write_all(json_string.as_bytes())?;
    Ok(())
}