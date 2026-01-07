use pyo3::{pyfunction, wrap_pyfunction, Bound, PyResult};
use pyo3::prelude::PyModuleMethods;
use pyo3::types::{PyMapping, PyModule};

#[pyfunction]

fn add(a: i32, b: i32) -> PyResult<i32> {
    Ok(a+b)
}

fn rust_core(m:&Bound<'_,PyModule>)->PyResult<()>{
    m.add_function(wrap_pyfunction!(add, m)?)?;
    Ok(())
}