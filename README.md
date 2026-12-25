# Rust 101：从入门到实际项目

欢迎来学习 Rust！不用一次看懂所有权，也不必先学完所有语法才动手。每次挑一个小目标，运行代码、改一改、观察编译器和测试的反馈；卡住时休息一下再回来。

## 开始之前

安装 [Rust 和 Cargo](https://www.rust-lang.org/tools/install)，更新稳定版工具链并检查版本：

```bash
rustup update stable
rustc --version
cargo --version
```

课程使用 **Rust 2024 edition**（语言版本至少需要 Rust 1.85）；请使用最新稳定版，锁定的第三方依赖可能要求更高版本。生态课程的依赖由 `Cargo.lock` 固定，首次构建需要访问 crates.io。推荐安装带 rust-analyzer 的编辑器，但不是必需的。

每个 `lessons/` 下的目录都是独立的 Cargo 项目：不需要构建其他课程，也没有共享工作区。在仓库根目录可以通过 `--manifest-path` 直接运行或测试任意课程：

```bash
cargo run --manifest-path lessons/01-basics/Cargo.toml
cargo test --manifest-path lessons/01-basics/Cargo.toml
```

也可以先 `cd lessons/01-basics`，再运行 `cargo run`、`cargo test`。运行单个测试可用 `cargo test 测试名`。修改后用 `cargo fmt --check` 和 `cargo clippy --all-targets` 检查（必要时通过 `rustup component add rustfmt clippy` 安装）。

## 学习路线

推荐按顺序学习，但每个项目都能单独运行。以下只有前三课已经实现；后续是路线图，不是现成课程。

| 阶段 | 主题与实践 | 状态 |
| --- | --- | --- |
| 1 | 变量、类型、函数、分支和测试：成绩分类 | 已实现 |
| 2 | 所有权、借用、集合和 `Option`：统计单词 | 已实现 |
| 3 | 异步与 Web 入门：Tokio、Axum、Serde 和 HTTP 测试 | 已实现 |
| 4 | 结构体、枚举、模式匹配、`Result`、错误传播；实现命令行工具（clap） | 计划 |
| 5 | trait、泛型、生命周期、迭代器、模块和文档测试；重构工具为库 | 计划 |
| 6 | 智能指针、并发、async/await、任务取消；用 Tokio 实现并发任务 | 计划 |
| 7 | 数据库与持久化（SQLx）、配置、日志与追踪（tracing）；扩展 Web 服务 | 计划 |
| 8 | 性能分析、unsafe 边界、安全、部署与维护；完成有测试的综合项目 | 计划 |

第三课可先体验框架，遇到 `Result`、模块或 async 不熟悉时，可以先把它们看作工具，之后再回到路线中的相关主题深入学习。成为高级工程师还需要反复练习设计、调试、代码审查和取舍，而不只是记住语法。

## 第一课：基础语法与测试

```bash
cargo run --manifest-path lessons/01-basics/Cargo.toml
cargo test --manifest-path lessons/01-basics/Cargo.toml
```

阅读 `lessons/01-basics/src/main.rs`：`u8` 是无符号整数，函数用 `->` 标注返回类型，`if` 可以作为表达式。`classify` 返回 `Option<&'static str>`：有效分数得到 `Some`，超过 100 则得到 `None`。`for` 循环逐个处理样例；`#[test]` 标记自动测试。

动手试试：

1. 在 `main` 中增加 59、60 和 101，预测结果后运行。
2. 增加测试验证 89 和 90；尝试改变分级边界，观察哪些测试失败，再修复它们。
3. 把分类扩展为 `优秀`、`良好`、`及格`、`不及格`，先写边界测试，再修改实现。

完成标志：能解释 `Some`、`None` 和边界测试为何有用，且测试通过。

## 第二课：所有权与借用

```bash
cargo run --manifest-path lessons/02-ownership/Cargo.toml
cargo test --manifest-path lessons/02-ownership/Cargo.toml
```

`word_counts` 借用 `&str`，不拿走调用方的 `String`；返回的 `HashMap` 拥有自己的 `String` 键。`entry(...).or_insert(0)` 提供可修改的计数，`get` 返回 `Option`。空白分词按 Rust 的 Unicode 空白规则进行，大小写和标点目前不做归一化。

动手试试：

1. 在调用后再次打印原始文本，解释为什么仍能使用它。
2. 添加空字符串和多个空格的测试，预测结果后运行。
3. 修改实现，使英文单词忽略大小写；先添加测试，注意不要假设所有语言的大小写转换都一样。

完成标志：能说明借用输入与返回自有数据的区别，并用测试验证修改。

## 第三课：一个可测试的 Web API

```bash
cargo test --manifest-path lessons/03-web-api/Cargo.toml
cargo run --manifest-path lessons/03-web-api/Cargo.toml
```

服务只监听本机 `127.0.0.1:3000`。保持服务运行，另开终端：

```bash
curl -i http://127.0.0.1:3000/health
curl -i -H 'content-type: application/json' \
  -d '{"name":"Rust"}' http://127.0.0.1:3000/greet
curl -i -H 'content-type: application/json' \
  -d '{"name":"  "}' http://127.0.0.1:3000/greet
```

健康检查返回 `200`；问候返回 JSON，例如 `{"message":"Hello, Rust!"}`；空白或超过 100 个字符的名字返回 `400`。按 `Ctrl+C` 停止服务。若端口已被占用，请先停止占用它的进程。

阅读 `lessons/03-web-api/src/main.rs`：Tokio 运行异步服务，Axum 将请求路由到处理函数，Serde 在 JSON 和结构体之间转换。测试使用 Tower 直接调用路由，不需要启动网络服务。实际项目还需要考虑认证、超时、请求体限制、监控和部署，本示例不是生产模板。

动手试试：

1. 跑测试，再发送上面的三个请求，对照状态码和响应体。
2. 为缺少 `name` 字段和非字符串名字添加测试；观察 Axum 如何拒绝无效请求。
3. 增加一个返回课程名称的 `GET` 路由，先写路由测试，再用 curl 验证。

完成标志：能独立启动服务、解释请求经过的路径，并通过测试验证新路由。

## 继续学习

- [The Rust Programming Language](https://doc.rust-lang.org/book/)：系统学习语言与示例。
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) 和 [Rustlings](https://github.com/rust-lang/rustlings)：更多动手练习。
- [Rust 2024 Edition Guide](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)：了解 edition 的变化。
- [Tokio 教程](https://tokio.rs/tokio/tutorial)、[Axum 文档](https://docs.rs/axum/latest/axum/)、[Serde 指南](https://serde.rs/)：学习生态库时以当前官方文档为准。

建议每次只学习 25 分钟：先运行，再修改，最后用自己的话记下一个收获和一个疑问。编译错误是反馈，不是失败；允许自己慢一点。
