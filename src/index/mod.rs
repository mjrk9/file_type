use std::{fs::File, io::BufReader};

#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct FrameIndexEntry {
    pub offset: u64,    // byte offset in file
    pub length: u32,    // total size of frame in bytes
    pub key: String,    // frame name or ID
    pub timestamp: u64, // optional: for sorting/queries
    pub data_type: u8,  // mirror DataType
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct FrameIndex {
    pub entries: Vec<FrameIndexEntry>,
}

impl FrameIndex {
    pub fn save_index(self, index_path: &str) -> anyhow::Result<()> {
        let index_file = File::create(index_path)?;
        bincode::serialize_into(index_file, &self.entries)?;
        Ok(())
    }

    pub fn read_from_file(path: &str) -> Self {
        let file = File::open(path).unwrap();
        let reader = BufReader::new(file);
        bincode::deserialize_from(reader).unwrap()
    }
}
