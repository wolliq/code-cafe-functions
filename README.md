# Code Cafe Functions

High‑performance Python functions powered by Rust (via [PyO3](https://pyo3.rs) + [maturin](https://www.maturin.rs)). This README shows how to create an isolated environment, install maturin, build locally, and publish wheels to PyPI.

---

## Prerequisites

* **Python**: 3.9–3.12 (or higher if supported)
* **Rust**: stable toolchain (`rustup` recommended)
* **pip** and **virtualenv** (or **venv** module)

> macOS note: Xcode Command Line Tools are required (`xcode-select --install`).

---

## 1) Create and activate a virtual environment

### Using `venv` (recommended)

```bash
python3 -m venv .venv
source .venv/bin/activate  # Windows: .venv\\Scripts\\activate
python -m pip install --upgrade pip wheel
```

### Using Conda (optional)

```bash
conda create -n codecafe python=3.12 -y
conda activate codecafe
python -m pip install --upgrade pip wheel
```

---

## 2) Install maturin

```bash
pip install maturin
```

> maturin drives Cargo to build the Rust extension and produces Python wheels.

---

## 3) Project layout (example)

```
code-cafe-functions/
├─ pyproject.toml          # tells pip to use maturin
├─ Cargo.toml              # Rust crate config
├─ src/
│  └─ lib.rs               # Rust code exposed to Python
├─ README.md
└─ code_cafe/              # (optional) Python package wrapper
   └─ __init__.py
```

### Minimal `pyproject.toml`

```toml
[build-system]
requires = ["maturin>=1.6"]
build-backend = "maturin"

[project]
name = "code-cafe-functions"
version = "0.1.0"
description = "Fast Python functions built in Rust"
readme = "README.md"
license = { text = "MIT" }
authors = [{ name = "Code Cafe" }]
requires-python = ">=3.9"
classifiers = [
  "Programming Language :: Python :: 3",
  "Programming Language :: Rust",
  "Operating System :: OS Independent",
]

[tool.maturin]
# If you export to a subpackage, set module-name, e.g.:
# module-name = "code_cafe._native"
```

### Minimal `Cargo.toml`

```toml
[package]
name = "code-cafe-functions"       # Rust crate name (no dots)
version = "0.1.0"
edition = "2021"

[lib]
name = "code_cafe_functions"       # must match the #[pymodule] function name
crate-type = ["cdylib"]

[dependencies]
pyo3 = { version = "0.21", features = ["extension-module", "abi3-py39"] }
```

> **Tip (abi3)**: Using `abi3` allows a single wheel to work across multiple Python versions ≥ the chosen floor (here, 3.9), shrinking your release matrix.

---

## 4) Local build & install (dev loop)

From the project root (with the venv active):

```bash
# Full rebuild from scratch (optional)
cargo clean

# Build and install into the current environment
maturin develop --release
```

Test your module:

```bash
python -c "import code_cafe_functions as ccf; print(dir(ccf))"
```

---

## 5) Build distributable wheels

```bash
maturin build --release
```

This creates wheels under `target/wheels/` for your platform. On Linux, maturin can produce manylinux/musllinux-compliant wheels automatically; on macOS it builds `universal2` by default; on Windows it builds platform wheels.

If you also want a source distribution (sdist):

```bash
maturin build --release --sdist
```

> If you only ship wheels and skip sdist (`--no-sdist`), users without a matching wheel cannot install from source (which can be desirable for internal distribution).

---

## 6) Publish to TestPyPI, then PyPI

### 6.1 Create API tokens

* **TestPyPI**: [https://test.pypi.org/](https://test.pypi.org/) → create a token
* **PyPI**: [https://pypi.org/](https://pypi.org/) → create a token

### 6.2 Upload

```bash
# TestPyPI (dry run against the test index)
maturin publish --repository-url https://test.pypi.org/legacy/ \
  -u __token__ -p pypi-AgENdGVzdC5weXBpLm9yZw... 

# Real PyPI
maturin publish -u __token__ -p pypi-AgEIcHlwaS5vcmc...
```

Install from TestPyPI to verify:

```bash
pip install -i https://test.pypi.org/simple/ code-cafe-functions==0.1.0
```

Then publish to PyPI and install normally:

```bash
pip install code-cafe-functions==0.1.0
```

---

## 7) Versioning & tagging

* Bump versions in **both** `pyproject.toml` and `Cargo.toml` (keep them in sync).
* Create a Git tag for releases, e.g. `v0.1.0`.

---

## 8) (Optional) GitHub Actions CI for wheels

```yaml
name: Build Wheels
on:
  push:
    tags: ["v*"]

jobs:
  build:
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-python@v5
        with: { python-version: "3.11" }  # abi3 means we can build once per OS
      - name: Install maturin
        run: pip install maturin
      - name: Build wheels
        run: maturin build --release
      - uses: actions/upload-artifact@v4
        with:
          name: wheels-${{ matrix.os }}
          path: target/wheels/*.whl
```

> To auto-publish on tags, add a separate job that downloads artifacts and runs `twine upload`, using a `PYPI_TOKEN` secret; or directly use `maturin publish` in CI.

---

## 9) Troubleshooting

* **`module object is not callable` in Python**: import your module and call exported functions, e.g. `import code_cafe_functions as m; m.some_func()`.
* **ImportError: cannot import module**: ensure `[lib].name` in `Cargo.toml` matches the `#[pymodule] fn` name.
* **macOS linker errors**: ensure you’re using `crate-type = ["cdylib"]`; Xcode CLT installed.
* **Wheel not compatible**: verify Python version, platform tag, and whether you used `abi3`.
* **Build fails on Linux**: rely on maturin’s manylinux/musllinux images or set up `auditwheel`‑compatible builds.

---

## 10) Releasing checklist

* [ ] All tests pass locally (`pytest`, if applicable)
* [ ] Version bumped in `pyproject.toml` and `Cargo.toml`
* [ ] `CHANGELOG.md` updated
* [ ] `maturin build --release` succeeds
* [ ] Wheels verified in a clean env (`pip install ./target/wheels/<wheel>.whl`)
* [ ] Published to TestPyPI and verified
* [ ] Published to PyPI

---

**Happy brewing fast functions with Rust! ☕⚙️**
