#![allow(unsafe_op_in_unsafe_fn)]
#![allow(stable_features)] // optimize_attribute is stable since 1.102 nightly
#![cfg_attr(feature = "nightly", feature(optimize_attribute))]

// TODO: remove `pub` keywords to see unused things
pub mod internal;

pub mod matching;
pub mod treedom;

pub mod python_repr;

mod python;

/// Register nested `#[pymodule]` exports in `sys.modules`.
///
/// https://github.com/PyO3/pyo3/issues/759#issuecomment-4041245073
#[cold]
#[inline(never)]
fn register_submodules(
    module: &pyo3::Bound<'_, pyo3::types::PyModule>,
    path: &str,
) -> pyo3::PyResult<()> {
    use pyo3::types::PyAnyMethods;
    use pyo3::types::PyModuleMethods;

    let py = module.py();
    let sys_modules = py.import("sys")?.getattr("modules")?;
    for submod_name in module.index()? {
        let submod_name = submod_name.extract::<String>()?;
        let submod = module.getattr(&submod_name)?;
        let modpath = format!("{path}.{submod_name}");

        if let Ok(submod) = submod.cast::<pyo3::types::PyModule>() {
            submod.setattr("__name__", &modpath)?;
            if let Some((package, _)) = modpath.rsplit_once('.') {
                submod.setattr("__package__", package)?;
            }

            register_submodules(submod, &modpath)?;
            sys_modules.set_item(&modpath, submod)?;
        }
    }

    Ok(())
}

#[pyo3::pymodule(gil_used = false)]
mod _rustlib {
    #[pymodule_export]
    use super::python::dom_module;

    #[pymodule_export]
    use super::python::iterators_module;

    #[pymodule_export]
    use super::python::matching_module;

    #[pymodule_init]
    #[cold]
    fn init(m: &pyo3::Bound<'_, pyo3::types::PyModule>) -> pyo3::PyResult<()> {
        use pyo3::types::PyAnyMethods;
        use pyo3::types::PyModuleMethods;

        let mod_path = m.name()?.extract::<String>()?;
        super::register_submodules(m, &mod_path)
    }
}
