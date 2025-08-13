use pyo3::prelude::*;

/// Returns a greeting to the given name.
#[pyfunction]
fn say_hello(name: &str) -> PyResult<String> {
    Ok(format!("hello {}", name))
}

/// Formats the sum of two numbers as string.
#[pyfunction]
fn sum_as_string(a: usize, b: usize) -> PyResult<String> {
    Ok((a + b).to_string())
}

/// A Python module implemented in Rust.
/// The name of this function must match the `lib.name` in `Cargo.toml`.
#[pymodule]
fn code_cafe_fns(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(say_hello, m)?)?;
    m.add_function(wrap_pyfunction!(sum_as_string, m)?)?;
    Ok(())
}