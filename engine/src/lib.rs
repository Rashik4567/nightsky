mod engine_backend;

use pyo3::prelude::*;

/// A Python module implemented in Rust.
#[pymodule]
mod engine {
    use pyo3::prelude::*;
    use crate::engine_backend::main;

    #[pyfunction]
    fn run() -> PyResult<i32> {
        main();
        Ok(0)
    }
}
