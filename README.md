# Rust AI 聊天客户端

一个使用 Rust 实现的简洁大模型聊天客户端，采用模块化设计，最小化外部依赖。

## 功能特性

- 🚀 纯 Rust 实现，性能优异
- 📦 模块化设计，代码结构清晰
- 🔧 最小化依赖，易于理解原理
- 💬 交互式命令行界面
- 📝 对话历史管理
- ⚙️ 可配置参数（环境变量 + TOML 配置文件）
- 🌊 流式响应支持
- 📋 CLI 参数解析
- 📊 日志功能
- 🔄 多模型切换
- ✅ 单元测试和集成测试

## 项目结构

```
rust-ai/
├── src/
│   ├── main.rs              # 程序入口
│   ├── config/              # 配置模块
│   ├── http/                # HTTP 客户端模块
│   ├── api/                 # API 客户端模块
│   ├── models/              # 数据模型模块
│   ├── chat/                # 聊天功能模块
│   └── ui/                  # 用户界面模块
└── Cargo.toml
```

## 快速开始

### 1. 安装 Rust

如果你还没有安装 Rust，请访问 [rustup.rs](https://rustup.rs/) 安装。

### 2. 配置

#### 方式一：环境变量

```bash
export OPENAI_API_KEY="your-api-key-here"
```

可选的环境变量：
```bash
export API_BASE_URL="https://api.openai.com/v1"  # 默认值
export MODEL="gpt-3.5-turbo"                     # 默认值
export TEMPERATURE="0.7"                          # 默认值
export MAX_TOKENS="1000"                         # 默认值
export LOG_LEVEL="info"                          # 默认值
```

#### 方式二：配置文件（TOML）

复制 `config.toml.example` 为 `config.toml` 或 `.rust-ai.toml`：

```bash
cp config.toml.example config.toml
# 编辑 config.toml 填入你的配置
```

配置文件示例：
```toml
api_key = "your-api-key-here"
base_url = "https://api.openai.com/v1"
model = "gpt-3.5-turbo"
temperature = 0.7
max_tokens = 1000
max_history = 20
log_level = "info"
```

**优先级**：CLI 参数 > 环境变量 > 配置文件 > 默认值

### 3. 运行项目

#### 基本使用

```bash
cargo run
```

#### CLI 参数

```bash
# 查看帮助
cargo run -- --help

# 指定 API Key
cargo run -- --api-key "your-key"

# 启用流式响应
cargo run -- --stream

# 指定模型
cargo run -- --model "gpt-4"

# 列出可用模型
cargo run -- --list-models

# 设置日志级别
cargo run -- --log-level "debug"
```

### 4. 使用命令

- 直接输入消息进行对话
- `quit` 或 `exit`: 退出程序
- `clear`: 清空对话历史
- `history`: 查看对话历史
- `model <name>`: 切换模型（例如：`model gpt-4`）

## 依赖说明

项目使用以下依赖：

### 核心依赖
- `tokio`: 异步运行时（Rust 标准库不包含异步运行时）
- `reqwest`: HTTP 客户端（标准库的 HTTP 实现较复杂，需要 TLS）
- `serde` + `serde_json`: JSON 序列化/反序列化（标准库不包含 JSON 支持）

### 功能依赖
- `clap`: CLI 参数解析
- `toml`: TOML 配置文件解析
- `log` + `env_logger`: 日志功能
- `tokio-stream`: 流式响应支持
- `dirs`: 用户配置目录查找（可选）

## 模块说明

### config 模块
负责加载和管理配置信息，支持：
- 从环境变量读取配置
- 从 TOML 配置文件加载
- CLI 参数解析和覆盖
- 配置优先级管理

### http 模块
提供 HTTP 客户端功能，包括请求构建和发送。

### api 模块
封装大模型 API 调用，处理请求和响应：
- 普通聊天请求
- 流式聊天请求（SSE 格式）
- 模型列表查询

### models 模块
定义所有数据模型，包括聊天消息、请求和响应结构。

### chat 模块
实现聊天会话管理和历史记录功能。

### ui 模块
提供用户交互界面和输出格式化。

## 测试

运行测试：

```bash
# 运行所有测试
cargo test

# 运行集成测试
cargo test --test integration_test

# 运行特定测试
cargo test test_normalize_base_url
```

## 学习 Rust 的建议

1. **错误处理**: 学习 `Result<T, E>` 和 `?` 操作符的使用
2. **所有权系统**: 理解 Rust 的所有权、借用和生命周期
3. **异步编程**: 掌握 `async/await` 和 `tokio` 运行时
4. **模式匹配**: 熟练使用 `match`、`if let` 等
5. **模块系统**: 理解 Rust 的模块组织和可见性
6. **流式处理**: 学习 `tokio-stream` 的使用
7. **配置管理**: 理解配置优先级和默认值处理

## 已完成功能

- [x] 添加流式响应支持
- [x] 实现配置文件支持（TOML）
- [x] 添加日志功能
- [x] 实现 CLI 参数解析
- [x] 添加单元测试和集成测试
- [x] 支持多模型切换

## 未来扩展建议

- [ ] 实现对话导出功能（JSON/Markdown）
- [ ] 支持 YAML 配置文件
- [ ] 添加对话历史持久化
- [ ] 实现多会话管理
- [ ] 添加插件系统
- [ ] 支持自定义提示词模板

## 许可证

MIT License

