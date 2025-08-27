// use file_type::data::{AxisKeys, DataType};
// use file_type::frame::{Frame, write_file_update_index};
// use file_type::index::FrameIndex;
// use std::fs::OpenOptions;

// fn main() {
//     let axis_keys = vec![AxisKeys::Strings(vec!["x".into(), "y".into()])];
//     let data = vec!["four".to_string(), "three".to_string()];

//     // let axis_keys = vec![AxisKeys::Strings(vec!["x".into()])];
//     // let data = vec!["one".to_string()];

//     let frame = Frame::new(axis_keys.clone(), DataType::STRING, data.clone());
//     // let mut index = FrameIndex { entries: vec![] };

//     let mut file = OpenOptions::new()
//         .append(true)
//         .open("test5.max")
//         .expect("cannot open file");
//     let mut index = FrameIndex::read_from_file("test5.max.i");

//     // let mut index = FrameIndex{entries: vec![]};
//     // let mut file = File::create("test5.max").unwrap();

//     write_file_update_index(&mut file, &frame, &mut index);

//     index.save_index("test5.max.i").unwrap();

//     let new_index = FrameIndex::read_from_file("test5.max.i");
//     println!("LOADED {:?}", new_index.entries.len());

//     let new_frame = Frame::load_from_file_bytes("test5.max", &new_index.entries[2]).unwrap();

//     println!("NEW FRAME {}", new_frame);
// }
