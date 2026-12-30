//! Creates the updates for `Replay.play`. Their classes are in `_play.py`, and in `_updates.py` and
//! `classes.py`, which are generated.

use std::collections::VecDeque;

use fortnite_replay::Replay;
use fortnite_replay_play::{Event, Fields, Item, TextId, Type, Updates, Value, struct_types, types};
use pyo3::intern;
use pyo3::prelude::*;
use pyo3::pybacked::PyBackedBytes;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyBytes, PyDict, PyList, PyString, PyType};
use self_cell::self_cell;

use crate::{Object, ToPython, dataclass, run};

/// A Python class, and the names of its fields in the order of the Rust table.
struct Class {
    class: Py<PyType>,
    fields: Vec<Py<PyString>>,
}

struct Classes {
    types: Vec<Class>,
    structs: Vec<Class>,
    object_ref: Py<PyAny>,
    movement: Py<PyType>,
    /// `object.__new__`, because the classes do not need to run any code of their own.
    new: Py<PyAny>,
}

impl Classes {
    fn get(py: Python<'_>) -> PyResult<&Self> {
        static CLASSES: PyOnceLock<Classes> = PyOnceLock::new();
        CLASSES.get_or_try_init(py, || {
            let modules = ["_play", "_updates", "classes"].map(|name| py.import(format!("fortnite_replay.{name}")));
            let [play, updates, classes] = modules;
            let modules = [play?, updates?, classes?];
            let find = |t: &Type| {
                let found = modules.iter().find_map(|m| m.getattr(t.name).ok());
                let class = found.ok_or_else(|| missing(t.name))?.cast_into::<PyType>()?.unbind();
                Ok(Class { class, fields: t.fields.iter().map(|f| PyString::intern(py, f.name).unbind()).collect() })
            };
            Ok(Self {
                types: types().iter().map(|t| find(t)).collect::<PyResult<_>>()?,
                structs: struct_types().iter().map(find).collect::<PyResult<_>>()?,
                object_ref: modules[0].getattr("ObjectRef")?.unbind(),
                movement: dataclass(
                    &modules[0],
                    "Movement",
                    &["location", "rotation", "velocity", "angular_velocity", "acceleration"],
                )?,
                new: py.import("builtins")?.getattr("object")?.getattr("__new__")?.unbind(),
            })
        })
    }

    fn create<'py>(&self, py: Python<'py>, class: &Class, attributes: Bound<'py, PyDict>) -> PyResult<Object<'py>> {
        let object = self.new.bind(py).call1((&class.class,))?;
        object.setattr(intern!(py, "__dict__"), attributes)?;
        Ok(object)
    }
}

fn missing(name: &str) -> PyErr {
    pyo3::exceptions::PyImportError::new_err(format!("the class {name} is missing"))
}

/// The classes in the order of their ids.
#[pyfunction]
pub fn update_types(py: Python<'_>) -> PyResult<Vec<&Py<PyType>>> {
    Ok(Classes::get(py)?.types.iter().map(|c| &c.class).collect())
}

self_cell!(
    /// The updates borrow the content of the file.
    struct Source {
        owner: PyBackedBytes,
        #[covariant]
        dependent: Updates,
    }
);

/// An iterator over the updates.
#[pyclass(module = "fortnite_replay")]
pub struct Playback {
    source: Source,
    /// Read already, but not returned yet.
    batch: VecDeque<Event>,
    /// Python strings for the texts in `Updates`.
    texts: Vec<Py<PyString>>,
    done: bool,
}

#[pyfunction]
pub fn play(py: Python<'_>, data: PyBackedBytes, types: Option<Vec<u16>>) -> PyResult<Playback> {
    let source = run(py, || Source::try_new(data, |data| Ok(Updates::new(Replay::parse(data)?, types.as_deref()))))?;
    Ok(Playback { source, batch: VecDeque::new(), texts: Vec::new(), done: false })
}

#[pymethods]
impl Playback {
    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __next__<'py>(&mut self, py: Python<'py>) -> PyResult<Option<Object<'py>>> {
        if self.batch.is_empty() && !self.done {
            let source = &mut self.source;
            // If this fails, the state is not usable any more.
            self.done = true;
            self.batch = run(py, || Ok(source.with_dependent_mut(|_, updates| updates.next_batch())))?;
            self.done = self.batch.is_empty();
            let texts = &self.source.borrow_dependent().texts()[self.texts.len()..];
            self.texts.extend(texts.iter().map(|text| PyString::intern(py, text).unbind()));
        }
        let Some(event) = self.batch.pop_front() else { return Ok(None) };
        self.create(py, event).map(Some)
    }

    #[getter]
    fn stats<'py>(&self, py: Python<'py>) -> PyResult<Object<'py>> {
        self.source.borrow_dependent().stats().to_python(py)
    }

    /// For annotations such as `Playback[Inventory]`.
    #[classmethod]
    fn __class_getitem__<'py>(cls: &Bound<'py, PyType>, _item: Object<'py>) -> Bound<'py, PyType> {
        cls.clone()
    }
}

impl Playback {
    fn text<'py>(&self, py: Python<'py>, id: TextId) -> &Bound<'py, PyString> {
        self.texts[id as usize].bind(py)
    }

    fn create<'py>(&self, py: Python<'py>, event: Event) -> PyResult<Object<'py>> {
        let classes = Classes::get(py)?;
        let attributes = PyDict::new(py);
        attributes.set_item(intern!(py, "time"), event.time)?;
        attributes.set_item(intern!(py, "actor"), event.actor)?;
        if let Some(class) = event.class {
            attributes.set_item(intern!(py, "class_name"), self.text(py, class))?;
        }
        if let Some(function) = event.function {
            attributes.set_item(intern!(py, "function_name"), self.text(py, function))?;
        }
        let class = &classes.types[event.type_id as usize];
        // The built-in types have no unknown fields.
        self.add_fields(py, classes, class, &attributes, event.fields, event.type_id > 2)?;
        classes.create(py, class, attributes)
    }

    fn add_fields<'py>(
        &self,
        py: Python<'py>,
        classes: &Classes,
        class: &Class,
        attributes: &Bound<'py, PyDict>,
        fields: Fields,
        with_unknown: bool,
    ) -> PyResult<()> {
        for (index, value) in fields.known {
            attributes.set_item(&class.fields[index as usize], self.value(py, classes, value)?)?;
        }
        if with_unknown {
            let unknown = PyDict::new(py);
            for (name, bytes) in fields.unknown {
                unknown.set_item(self.text(py, name), PyBytes::new(py, &bytes))?;
            }
            attributes.set_item(intern!(py, "unknown"), unknown)?;
        }
        Ok(())
    }

    fn value<'py>(&self, py: Python<'py>, classes: &Classes, value: Value) -> PyResult<Object<'py>> {
        match value {
            Value::Bool(v) => v.to_python(py),
            Value::Int(v) => v.to_python(py),
            Value::Float(v) => v.to_python(py),
            Value::String(v) => v.to_python(py),
            Value::Text(id) => Ok(self.text(py, id).clone().into_any()),
            Value::Ref(id, name) => classes.object_ref.bind(py).call1((id, name.map(|n| self.text(py, n)))),
            Value::Vector(v) => v.to_python(py),
            Value::Rotator(v) => v.to_python(py),
            Value::Movement(m) => classes.movement.bind(py).call1((
                m.location.to_python(py)?,
                m.rotation.to_python(py)?,
                m.velocity.to_python(py)?,
                m.angular_velocity.to_python(py)?,
                m.acceleration.to_python(py)?,
            )),
            Value::Texts(ids) => Ok(PyList::new(py, ids.iter().map(|id| self.text(py, *id)))?.into_any()),
            Value::Items(index, items) => {
                let class = &classes.structs[index as usize];
                let items = items.into_iter().map(|item| self.item(py, classes, class, item));
                Ok(PyList::new(py, items.collect::<PyResult<Vec<_>>>()?)?.into_any())
            }
            Value::Ids(ids) => ids.to_python(py),
            Value::Bytes(bytes) => Ok(PyBytes::new(py, &bytes).into_any()),
        }
    }

    fn item<'py>(&self, py: Python<'py>, classes: &Classes, class: &Class, item: Item) -> PyResult<Object<'py>> {
        let attributes = PyDict::new(py);
        attributes.set_item(intern!(py, "id"), item.id)?;
        self.add_fields(py, classes, class, &attributes, item.fields, true)?;
        classes.create(py, class, attributes)
    }
}
