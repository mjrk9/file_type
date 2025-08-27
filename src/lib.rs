pub mod data;
pub mod frame;
pub mod index;
use frame::Frame;

use pyo3::prelude::*;

// Example Rust function
#[pyfunction]
fn hello(name: &str) -> PyResult<String> {
    Ok(format!("Hello, {}!", name))
}

// Python module
#[pymodule(name = "file_type")]
fn file_type(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(hello, m)?)?;
    m.add_class::<Frame>()?;
    Ok(())
}
