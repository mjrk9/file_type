use crate::data::{AxisKey, AxisKeys, DataType};
use crate::index::{FrameIndex, FrameIndexEntry};
use bytemuck;
use pyo3::prelude::*;
use pyo3::types::{PyFloat, PyInt, PyList, PyString, PyType};
use pyo3::{pyclass, pymethods};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, Write};
use std::iter::zip;
use std::time::{SystemTime, UNIX_EPOCH};

static _START_BYTES: &[u8; 6] =  b"...MAX";

#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct FrameHeader {
    // Timestamp for identification
    pub timestamp: u64,
    // Human-readable identifier for each frame
    pub key: String,
    // Number of axes in the frame
    pub num_axis: u8,
    // Length of each axis in the frame
    pub axis_lengths: Vec<u32>,
    // Data type of the frame elements
    pub data_type_code: u8,
    // Size in bytes
    pub frame_data_size: u32,
}

impl FrameHeader {
    pub fn new(
        key: String,
        num_axis: u8,
        axis_lengths: Vec<u32>,
        data_type: DataType,
        frame_data_size: u32,
    ) -> Self {
        FrameHeader {
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            key: key,
            num_axis: num_axis,
            axis_lengths: axis_lengths,
            data_type_code: data_type.value(),
            frame_data_size: frame_data_size,
        }
    }

    pub fn write_to_file(&self, mut file: File) {
        let buffer = bincode::serialize(self).unwrap();
        file.write(&buffer).unwrap();
    }
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[pyclass]
pub struct Frame {
    pub header: FrameHeader,
    // Vec of the keys of each axis
    pub axis_keys: Vec<AxisKeys>,
    // Flattened data
    pub data: Vec<u8>,
}

#[pymethods]
impl Frame {
    #[new]
    pub fn new2() -> Self {
        let axis_keys = vec![AxisKeys::Strings(vec!["x".into(), "y".into()])];
        let data = vec!["one".to_string(), "two".to_string()];

        Frame::new(axis_keys.clone(), DataType::STRING, data.clone())
    }

    #[getter]
    fn axis_keys(&self) -> Vec<String> {
        // for demo, just flatten into strings
        self.axis_keys
            .iter()
            .map(|ak| format!("{:?}", ak))
            .collect()
    }

    // pub fn axis_keys_at<'py>(&self, py: Python<'py>, axis_index: usize) -> PyResult<Vec<PyObject>> {
    //     if axis_index >= self.axis_keys.len() {
    //         return Err(pyo3::exceptions::PyIndexError::new_err(
    //             "Axis index out of range",
    //         ));
    //     }

        // let py_list = match &self.axis_keys[axis_index] {
        //     AxisKeys::Strings(keys) => PyList::new(py, keys).unwrap(),
        //     AxisKeys::U32(keys) => PyList::new(py, keys).unwrap(),
        //     AxisKeys::F64(keys) => PyList::new(py, keys).unwrap(),
        //     AxisKeys::None => PyList::empty(py),
        // };

        // let keys: Vec<PyObject> = match &self.axis_keys[axis_index] {
        //     AxisKeys::Strings(keys) => keys
        //         .iter()
        //         .map(|s| PyString::new(py, s).into_pyobject(py))
        //         .collect(),
        //     AxisKeys::U32(keys) => keys
        //         .iter()
        //         .map(|s| PyInt::new(py, *s).into_pyobject(py).unwrap())
        //         .collect(),
        //     AxisKeys::F64(keys) => keys
        //         .iter()
        //         .map(|s| PyFloat::new(py, *s).into_pyobject(py).unwrap())
        //         .collect(),
        //     AxisKeys::None => vec![],
        // };

        // let py_keys: Vec<Py<PyAny>> = match &self.axis_keys[idx] {
        //     AxisKeys::Strings(keys) => keys.iter().map(|s| s.into_py(py)).collect(),
        //     AxisKeys::U32(keys) => keys.iter().map(|v| v.into_py(py)).collect(),
        //     AxisKeys::F64(keys) => keys.iter().map(|v| v.into_py(py)).collect(),
        //     AxisKeys::None => vec![],
        // };
        
        // let py_list = PyList::new(py, py_keys);
        // Ok(py_list)

    // }

    #[classmethod]
    fn from_data(_cls: &Bound<'_, PyType>, keys: Vec<String>, data: Vec<String>) -> Self {
        let axis_keys = vec![AxisKeys::Strings(keys)];
        Frame::new(axis_keys, DataType::STRING, data)
    }
}

impl Frame {
    pub fn new<T: Serialize>(keys: Vec<AxisKeys>, data_type: DataType, data: Vec<T>) -> Self {
        // Get dimensionality of the frame axes in a vec i.e. [M, N] for M x N frame
        let axis_lengths: Vec<u32> = keys.iter().map(|axis| axis.len()).collect();

        // Get the total number of elements in the frame. This should equal
        // M * N for an M x N frame
        let total_elements: usize = axis_lengths.iter().product::<u32>() as usize;

        // Check the number of axis we have equal the amount of flattened data we have
        assert_eq!(data.len(), total_elements, "Data shape mismatch");

        // Serialize our data to bytes
        let serialized_data = bincode::serialize(&data).expect("Failed to serialize frame data");

        // Generate a header for the frame
        let header = FrameHeader::new(
            String::from("frame"),
            keys.len() as u8,
            axis_lengths,
            data_type,
            (serialized_data.len() * size_of::<u8>()) as u32,
        );
        Frame {
            header: header,
            axis_keys: keys,
            data: bytemuck::cast_vec(serialized_data),
        }
    }

    pub fn into_data<T: DeserializeOwned>(&self) -> Result<Vec<T>, bincode::Error> {
        // Optional: check that the data_type_code matches T (if you want type safety)
        bincode::deserialize(&self.data)
    }

    pub fn load_frame_from_file(path: &str) -> anyhow::Result<Frame> {
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);
        let mut buf: [u8; 6] = [0, 0, 0, 0, 0, 0];
        reader.read_exact(&mut buf)?;
        if buf != *_START_BYTES {
            panic!("Invalid starting bytes {:?}", buf);
        }
        let frame: Frame = bincode::deserialize_from(reader)?;
        Ok(frame)
    }

    pub fn load_from_file_bytes(path: &str, entry: &FrameIndexEntry) -> anyhow::Result<Frame> {
        let offset = entry.offset;
        let length = entry.length;
        let mut buf = vec![0 as u8; length as usize];
        let mut file = File::open(path).unwrap();

        file.seek(std::io::SeekFrom::Start(offset)).unwrap();
        file.read_exact(&mut buf).unwrap();

        let res: Frame = bincode::deserialize(&mut buf)?;
        Ok(res)
    }

    pub fn get_index_from_keys(&self, keys: &[AxisKey]) -> Option<usize> {
        if !(keys.len() == self.axis_keys.len()) {
            panic!("Missing values for all axes")
        }
        assert_eq!(keys.len(), self.axis_keys.len());
        let axis_lengths = &self.header.axis_lengths;
        let mut index: usize = 0;
        let mut prev_value: usize = 1;

        for (idx, (key, frame_keys)) in zip(keys, &self.axis_keys).enumerate() {
            match &frame_keys {
                AxisKeys::None => return None,
                AxisKeys::F64(keys) => {
                    assert!(matches!(key, AxisKey::F64(_)));
                    let idx = keys.iter().position(|x| AxisKey::F64(*x) == *key);
                    if idx.is_none() {
                        return None;
                    }
                    index += prev_value * idx.unwrap();
                    prev_value = frame_keys.len() as usize * prev_value;
                }
                AxisKeys::U32(keys) => {
                    assert!(matches!(key, AxisKey::U32(_)));
                    let idx = keys.iter().position(|x| AxisKey::U32(*x) == *key);
                    if idx.is_none() {
                        return None;
                    }
                    index += prev_value * idx.unwrap();
                    prev_value = frame_keys.len() as usize * prev_value;
                }
                AxisKeys::Strings(keys) => {
                    assert!(matches!(key, AxisKey::Str(_)));
                    let idx = keys.iter().position(|x| AxisKey::Str(x.clone()) == *key);
                    if idx.is_none() {
                        return None;
                    }
                    index += prev_value * idx.unwrap();
                    prev_value = frame_keys.len() as usize * prev_value;
                }
            }
        }
        Some(index)
    }
}

impl std::fmt::Display for Frame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut res = vec![String::from("----- Frame Info -----")];
        res.push(format!("Key: {}", self.header.key));
        res.push(format!("Timestamp: {}", self.header.timestamp));
        res.push(format!("Axes: {}", self.header.num_axis));
        res.push(format!("Axis lengths: {:?}", self.header.axis_lengths));
        res.push(format!(
            "Data type: {:?}",
            DataType::from_code(self.header.data_type_code)
        ));
        res.push(format!(
            "Data size (bytes): {}",
            self.header.frame_data_size
        ));
        for (i, axis) in self.axis_keys.iter().enumerate() {
            res.push(format!("Axis {} keys: {:?}", i, axis));
        }
        match DataType::from_code(self.header.data_type_code) {
            DataType::STRING => {
                let strings: Vec<String> = self.into_data().unwrap_or_default();
                res.push(format!(
                    "Sample Data: {:?}",
                    &strings[..strings.len().min(5)]
                ));
            }
            DataType::F32 => {
                let floats: Vec<f32> = self.into_data().unwrap_or_default();
                res.push(format!("Sample Data: {:?}", &floats[..floats.len().min(5)]));
            }
            DataType::I16 => {
                let floats: Vec<i16> = self.into_data().unwrap_or_default();
                res.push(format!("Sample Data: {:?}", &floats[..floats.len().min(5)]));
            }
            DataType::U8 => {
                let floats: Vec<u8> = self.into_data().unwrap_or_default();
                res.push(format!("Sample Data: {:?}", &floats[..floats.len().min(5)]));
            }
            _ => {
                res.push(format!("Cannot display data: unhandled or unknown type"));
            }
        };
        write!(f, "{}", res.join("\n"))
    }
}

pub fn write_file_update_index(file: &mut File, frame: &Frame, index: &mut FrameIndex) {
    let offset = file.seek(std::io::SeekFrom::End(0)).unwrap();
    let encoded = bincode::serialize(frame).unwrap();
    let length = encoded.len() as u32;
    file.write_all(&encoded).unwrap();
    index.entries.push(FrameIndexEntry {
        offset: offset,
        length: length,
        key: frame.header.key.clone(),
        timestamp: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs(),
        data_type: frame.header.data_type_code,
    });
}

#[cfg(test)]
mod test {

    use crate::frame::_START_BYTES;

    use super::write_file_update_index;
    use super::{AxisKey, AxisKeys, DataType, Frame, FrameIndex, FrameIndexEntry};
    use std::fs::File;
    use std::io::{Read, Write};

    #[test]
    fn test_frame() {
        // Load string frame
        let axis_keys = vec![AxisKeys::Strings(vec!["x".into(), "y".into()])];
        let data = vec!["one".to_string(), "two".to_string()];

        let frame = Frame::new(axis_keys.clone(), DataType::STRING, data.clone());
        let decoded: Vec<String> = frame.into_data().unwrap();
        assert_eq!(decoded, data);

        // Checking loading a f32 frame from a file
        let axis_keys = vec![AxisKeys::Strings(vec!["x".into(), "y".into()])];
        let data: Vec<f32> = vec![1.0, 2.0];
        let frame = Frame::new(axis_keys.clone(), DataType::F32, data.clone());

        let dir = env::temp_dir();
        let path = format!("{}/test5.max", dir.display());

        let mut file2 = File::create(path.clone()).unwrap();
        let buffer = bincode::serialize(&frame).unwrap();
        file2.write(_START_BYTES).unwrap();
        file2.write(&buffer).unwrap();

        assert_eq!(
            Frame::load_frame_from_file(&path)
                .unwrap()
                .into_data::<f32>()
                .unwrap(),
            data
        );

        // Test writing a FrameIndex to track multiple frames
        let mut index = FrameIndex { entries: vec![] };
        let mut idxfile = File::create(format!("{}/test5.max.i", dir.display())).unwrap();
        write_file_update_index(&mut idxfile, &frame, &mut index);

        // One element in, which corresponds to the newly added frame
        assert_eq!(index.entries.len(), 1);
        assert_eq!(index.entries[0].offset, 0);
        assert_eq!(index.entries[0].length, 101);

        // Add a new frame (multi-dim)
        let axis_keys = vec![
            AxisKeys::Strings(vec!["x".into(), "y".into()]),
            AxisKeys::U32(vec![14, 30]),
        ];
        let data: Vec<f32> = vec![1.0, 2.0, -1.0, 2.5];
        let frame = Frame::new(axis_keys.clone(), DataType::F32, data.clone());

        let dir = env::temp_dir();
        let path = format!("{}/test6.max", dir.display());

        let mut file3 = File::create(path.clone()).unwrap();
        let buffer = bincode::serialize(&frame).unwrap();
        file3.write(_START_BYTES).unwrap();
        file3.write(&buffer).unwrap();

        assert_eq!(
            Frame::load_frame_from_file(&path)
                .unwrap()
                .into_data::<f32>()
                .unwrap(),
            data
        );

        write_file_update_index(&mut idxfile, &frame, &mut index);

        // Check entries are the same
        assert_eq!(index.entries[0].offset, 0);
        assert_eq!(index.entries[0].length, 101);

        // Check newly added frame
        assert_eq!(index.entries.len(), 2);
        assert_eq!(index.entries[1].offset, 101);
        assert_eq!(index.entries[1].length, 133);

        let path = format!("{}/test6.max.i", dir.display());

        index.save_index(path.as_str()).unwrap();
        let new = FrameIndex::read_from_file(path.as_str());

        assert_eq!(new.entries.len(), 2);
        assert_eq!(new.entries[1].offset, 101);
        assert_eq!(new.entries[1].length, 133);
    }

    #[test]
    fn test_keys_from_frame() {
        let axis_keys = vec![
            AxisKeys::Strings(vec![
                "x".into(),
                "y".into(),
                "z".into(),
                "a".into(),
                "c".into(),
            ]),
            AxisKeys::U32(vec![1, 2]),
        ];
        let data = vec![
            1.0,
            2.0,
            5.32432,
            3451.12321312,
            9345.0,
            234.234,
            65.23,
            543.2,
            54.2,
            065.7456,
        ];

        let frame = Frame::new(axis_keys.clone(), DataType::F32, data.clone());

        assert_eq!(
            frame.get_index_from_keys(&[AxisKey::Str("a".into()), AxisKey::U32(2)]),
            Some(8),
        );
        assert_eq!(
            frame.get_index_from_keys(&[AxisKey::Str("y".into()), AxisKey::U32(1)]),
            Some(1),
        );
    }
}
