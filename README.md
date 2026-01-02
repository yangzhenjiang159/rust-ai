# Rust AI 聊天客户端

一个使用 Rust 实现的简洁大模型聊天客户端，采用模块化设计，最小化外部依赖。

## 功能特性

- 🚀 纯 Rust 实现，性能优异
- 📦 模块化设计，代码结构清晰
- 🔧 最小化依赖，易于理解原理
- 💬 交互式命令行界面
- 📝 对话历史管理
- ⚙️ 可配置参数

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

### 2. 设置环境变量

```bash
export OPENAI_API_KEY="your-api-key-here"
```

可选的环境变量：
```bash
export API_BASE_URL="https://api.openai.com/v1"  # 默认值
export MODEL="gpt-3.5-turbo"                     # 默认值
export TEMPERATURE="0.7"                          # 默认值
export MAX_TOKENS="1000"                         # 默认值
```

### 3. 运行项目

```bash
cargo run
```

### 4. 使用命令

- 直接输入消息进行对话
- `quit` 或 `exit`: 退出程序
- `clear`: 清空对话历史
- `history`: 查看对话历史

## 依赖说明

项目仅使用以下最小依赖：

- `tokio`: 异步运行时（Rust 标准库不包含异步运行时）
- `reqwest`: HTTP 客户端（标准库的 HTTP 实现较复杂，需要 TLS）
- `serde` + `serde_json`: JSON 序列化/反序列化（标准库不包含 JSON 支持）

## 模块说明

### config 模块
负责加载和管理配置信息，支持从环境变量读取配置。

### http 模块
提供 HTTP 客户端功能，包括请求构建和发送。

### api 模块
封装大模型 API 调用，处理请求和响应。

### models 模块
定义所有数据模型，包括聊天消息、请求和响应结构。

### chat 模块
实现聊天会话管理和历史记录功能。

### ui 模块
提供用户交互界面和输出格式化。

## 学习 Rust 的建议

1. **错误处理**: 学习 `Result<T, E>` 和 `?` 操作符的使用
2. **所有权系统**: 理解 Rust 的所有权、借用和生命周期
3. **异步编程**: 掌握 `async/await` 和 `tokio` 运行时
4. **模式匹配**: 熟练使用 `match`、`if let` 等
5. **模块系统**: 理解 Rust 的模块组织和可见性

## 扩展建议

- [ ] 添加流式响应支持
- [ ] 实现配置文件支持（TOML/YAML）
- [ ] 添加日志功能
- [ ] 实现 CLI 参数解析
- [ ] 添加单元测试和集成测试
- [ ] 支持多模型切换
- [ ] 实现对话导出功能

## 许可证

MIT License

