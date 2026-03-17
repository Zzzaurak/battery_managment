# battery_managment

笔记本断电后高耗电进程监控项目，提供两个实现版本：

- `python/`：Python 版（开发/调试友好）
- `rust/`：Rust 版（更低常驻开销，适合长期运行）

## 仓库结构

- `python/`：Python 实现与文档
- `rust/`：Rust 实现与文档

## 快速开始

### Python 版

```powershell
cd python
python -m venv .venv
.\.venv\Scripts\Activate.ps1
pip install -r requirements.txt
python -m src.main --config .\config\config.yaml
```

### Rust 版

```powershell
cd rust
cargo check
cargo run
```

运行时按 `q` 退出，程序结束后会保存可视化图到各自的 `logs/` 目录。

## 详细文档

- Python 文档：`python/README_python.md`
- Rust 文档：`rust/README_rust.md`

## Profile 用途

两个版本都统一支持：

- `conservative`：长时间后台耗电观察
- `balanced`：适中模式（默认）
- `aggressive`：短时间耗电测试
