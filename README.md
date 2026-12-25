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

## A · 从数据到判断

**问题：59 分不及格，101 分也“不及格”吗？** 如果把两者都打印成“不及格”，录入错误就被悄悄当成了真实成绩。先解决这个小问题，再认识 Rust 的写法。

零基础可从这里开始。打开 [成绩分类的源码](lessons/01-basics/src/main.rs)，先读 `main`，不要从第一行硬啃类型。以下命令在仓库根目录执行：

```bash
cargo run --manifest-path lessons/01-basics/Cargo.toml
cargo test --manifest-path lessons/01-basics/Cargo.toml classifies_boundary_scores
```

### A1 · 读懂第一轮循环

```rust
let scores: [u8; 3] = [42, 73, 100];
for score in scores {
    let label = classify(score);
    println!("{score}: {label:?}");
}
```

1. `let` 给值起名字。冒号后是类型，`[u8; 3]` 是**恰好三个**无符号 8 位整数的数组。给数组加第四项却不改 `3`，编译器就能发现长度不符。
2. `for` 每轮取出一个值。第一轮 `score` 是 `42`，调用函数得到 `label`，最后打印 `42: Some("不及格")`。`println!` 是宏；`:?` 让它显示便于调试的结构，所以你能看见 `Some`。
3. `let` 默认不可变。试在循环前插入 `scores[0] = 59;`，读报错中关于 `mut` 的建议。要**修改同一个值**用 `let mut scores`；如果只想替换示例，直接改初始数组即可，不必开放修改权限。

### A2 · 一个函数能承诺什么

把 `fn classify(score: u8) -> Option<&'static str>` 从左到右读：接收一个 `u8`，返回“可能有，也可能没有的文字标签”。`&str` 是一段字符串的视图；这里的 `"及格"` 是字面量，内容在整个程序运行期间都有效，故可写 `&'static str`。这不要求所有字符串都活这么久。

| 输入 | `score > 100` | `score >= 60` | 返回值 |
| --- | --- | --- | --- |
| 59 | 否 | 否 | `Some("不及格")` |
| 60 | 否 | 是 | `Some("及格")` |
| 101 | 是 | 不再判断 | `None` |

`u8` 能表示 0 到 255，**类型能容纳不代表业务接受**。如果先判断 `>= 60`，101 就会误判为及格。`Option` 的两种情况让“没有有效标签”和“有标签但不及格”不再混淆。

Rust 的 `if` 可以产生值。这里整个 `if / else if / else` 是函数最后的表达式，三个分支都产生相同类型的值。试给最后一个 `Some("不及格")` 加上分号：分支现在得到空元组 `()`，不再是 `Option`。看完类型不匹配的提示，再去掉分号。

### A3 · 第一次让测试变红

`#[cfg(test)]` 里的模块只在测试构建时编译，`use super::*` 引入上层的函数。测试用 `assert_eq!(实际值, 期望值)` 比较结果，不需要解析屏幕上的文字。

1. 把 `scores` 换成 `[59, 60, 101]`，先写下预测再运行。改样例不会改判分规则。
2. 故意把 `>= 60` 改成 `> 60`，重新执行上面的测试。找到失败的断言：左边是 `Some("不及格")`，右边是 `Some("及格")`。为什么 59 和 61 都查不出这个错误？
3. 恢复 `>=`，在原测试中补一行 `assert_eq!(classify(255), None);`。确认测试通过后，再挑战下面的需求。

**挑战：改成四档。** 90–100 优秀，80–89 良好，60–79 及格，0–59 不及格。先为 79、80、89、90 写断言；原来 100 的期望也要随需求改成“优秀”。保留无效输入的测试。

<details>
<summary>写完再对照：为什么这样排分支？</summary>

```rust
match score {
    0..=59 => Some("不及格"),
    60..=79 => Some("及格"),
    80..=89 => Some("良好"),
    90..=100 => Some("优秀"),
    _ => None,
}
```

用它替换 `classify` 内的 `if` 表达式。`match` 从上往下找第一个匹配项，`..=` 包含两个端点，`_` 接住其余值。编译器要求覆盖所有可能，但它不知道学校的规则；把 89 划给优秀仍能编译，这就是边界测试的价值。

</details>

**过关自测**：不看代码说出 `59`、`101` 和 `-1` 的差别。前两个能传给函数；`-1` 根本不是 `u8`。那用户在终端键入 `-1` 时该怎么办？

## B · 从输入到错误模型

**目标：让用户知道该改数字格式，还是改分数范围。** 认识函数和分支即可；无需修改 A 的代码。[独立命令行实验](lessons/01-basics/examples/parse_score.rs) 与成绩分类共用 Cargo 包，但没有互相调用。

```bash
cargo run --manifest-path lessons/01-basics/Cargo.toml --example parse_score -- " 73 "
cargo run --manifest-path lessons/01-basics/Cargo.toml --example parse_score -- -1
cargo test --manifest-path lessons/01-basics/Cargo.toml --example parse_score
```

### B1 · 分开处理缺失和错误

`--` 之后的参数交给程序。`args().nth(1)` 跳过位置 0 的程序名，取第一个用户参数。它的类型是 `Option<String>`：有参数时 `let Some(raw) = ... else { ... };` 取出字符串，没有时走 `else`，打印用法并提前退出。**没传参数**和**传了空字符串 `""`**不是一回事。

### B2 · 用结构体和枚举表达规则

`struct Score { points: i32 }` 用命名字段描述成功结果；`enum ScoreError` 描述互斥的失败原因。`Result<Score, ScoreError>` 要么是 `Ok(分数)`，要么是 `Err(原因)`。对比 A 的 `None`，调用方现在能按原因给出建议。先用有符号整数，才能保留负数供错误提示使用。

| 参数文本 | 去空白并解析为 `i32` | 范围判断后的结果 |
| --- | --- | --- |
| `" 73 "` | `73` | `Ok(Score { points: 73 })` |
| `"-1"` | `-1` | `Err(OutOfRange(-1))` |
| `"59.5"` 或 `"2147483648"` | 不是整数写法或超出 `i32` 范围 | `Err(InvalidInteger)`，未进入范围判断 |

### B3 · 追踪一次提前返回

```rust
let points = raw.trim().parse::<i32>().map_err(|_| ScoreError::InvalidInteger)?;
```

- `trim` 取去掉首尾空白的视图；`parse::<i32>()` 指定目标类型，返回的还不是整数，而是一个 `Result`。
- `map_err` 只转换失败一侧。`|_| ...` 是一个忽略传入参数的匿名函数（闭包）。这里丢弃了标准库的具体解析错误，换来统一提示；若要区分溢出与格式错误，就要保留更多信息。
- 在这个返回 `Result` 的函数里，`?` 遇到 `Ok(n)` 取出 `n`，遇到 `Err` 就把错误向调用方返回。它不打印、不重试，也不同于出错时会 panic 的 `unwrap()`。

`main` 再用 `match` 分别处理成功和两类错误。正常结果走标准输出，错误走标准错误并返回失败退出码；因此上面第二条命令**应该失败**。解析函数不决定如何展示结果，未来 Web 接口也可以选择把同一类错误映射成 HTTP 状态码。

**动手：为空白输入增加单独提示。** 在 `tests` 模块添加一个测试，里面写 `assert_eq!(parse_score("  "), Err(ScoreError::Empty));`。先看编译器报错，再依次补齐类型和行为。

<details>
<summary>提示与验收</summary>

增加 `Empty` 变体后，编译器会指出 `main` 中的 `match` 漏了一种情况。补上分支后，测试仍会失败：要在解析前判断 `raw.trim().is_empty()`。原测试把 `""` 放在了 `InvalidInteger` 那一组；把它移到新测试里，保留对 `"abc"`、小数和溢出的检查。最后分别试不传参数、传 `""`、传 `-1`，应该得到三种不同提示。

</details>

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
